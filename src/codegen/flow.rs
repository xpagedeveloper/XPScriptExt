//! Native CFG lowering for procedures containing labels or arbitrary jumps.
//! Edges are resolved at compile time. The generated Rust dispatches native blocks,
//! not source strings or bytecode instructions.
use super::{bounds_code,case_test,condition,contains_comparison,expr,statement,Procs,Scope};
use crate::ast::*;
use std::collections::{BTreeMap,HashMap};
use std::fmt::Write;

pub(super) fn required(body:&Block)->bool {
    body.iter().any(|(_,s)|match s {
        Stmt::Label(_)|Stmt::GoTo(_)|Stmt::GoSub(_)|Stmt::Return|Stmt::OnError{..}|Stmt::OnErrorResumeNext|Stmt::Resume(_)=>true,
        Stmt::If{branches,otherwise}=>branches.iter().any(|(_,_,b)|required(b))||required(otherwise),
        Stmt::Select{cases,otherwise,..}=>cases.iter().any(|arm|required(&arm.body))||required(otherwise),
        Stmt::ForAll{body,..}|Stmt::For{body,..}|Stmt::While{body,..}|Stmt::Do{body,..}=>required(body),
        _=>false,
    })
}

#[derive(Clone)]
struct Bindings {
    types:Scope,
    locals:BTreeMap<String,usize>,
    list_aliases:BTreeMap<String,(usize,usize)>,
    nested:Vec<usize>,
}
impl Bindings {
    fn aliases(&self)->String {
        let mut code:String=self.locals.iter().map(|(n,i)|format!("let v_{n}=__locals[{i}].clone();\n")).collect();
        for (name,(list,tag)) in &self.list_aliases{
            writeln!(code,"let v_{name}=Slot::ListElement(get(&__locals[{list}]),text(&get(&__locals[{tag}])));").unwrap();
        }
        code
    }
}
#[derive(Clone,Copy)]
struct LoopTarget {kind:LoopKind,exit:usize}

enum Edge {
    Next(usize),
    Branch {test:String,yes:usize,no:usize},
    Jump(String),
    Handler {number:String,target:Option<String>,next:usize},
    ResumeMode(usize), Resume(ResumeTarget),
    GoSub {label:String,next:usize,saved:Vec<usize>},
    Return,
    ForNext {range:usize,name:String,ty:Ty,yes:usize,no:usize},
    Stop,
}
struct Node {line:usize,aliases:String,code:String,edge:Edge,after:usize,nested:Vec<usize>}
#[derive(Default)]
struct Graph {
    nodes:Vec<Node>,
    labels:HashMap<String,usize>,
    locals:Vec<Ty>,
    object_declarations:String,
    object_count:usize,
    ranges:usize,
    handlers:bool,
}
impl Graph {
    fn alloc(&mut self)->usize {
        let id=self.nodes.len();
        self.nodes.push(Node{line:0,aliases:String::new(),code:String::new(),edge:Edge::Stop,after:id,nested:Vec::new()});
        id
    }
    fn set(&mut self,id:usize,line:usize,scope:&Bindings,code:String,edge:Edge) {
        self.nodes[id]=Node{line,aliases:scope.aliases(),code,edge,after:id,nested:scope.nested.clone()};
    }
    fn connect(&mut self,id:usize,line:usize,scope:&Bindings,next:usize) {
        self.set(id,line,scope,String::new(),Edge::Next(next));self.nodes[id].after=next;
    }
    fn test(&mut self,id:usize,line:usize,scope:&Bindings,test:String,yes:usize,no:usize) {
        self.set(id,line,scope,String::new(),Edge::Branch{test,yes,no});
    }
    fn lower_block(&mut self,body:&Block,mut scope:Bindings,loops:&[LoopTarget],
        entry:usize,end:usize,top:bool,p:&Procedure,procs:&Procs<'_>)->Result<(),String> {
        let mut current=entry;
        if body.is_empty(){self.connect(entry,0,&scope,end);return Ok(());}
        for (i,(line,s)) in body.iter().enumerate(){
            let next=if i+1==body.len(){end}else{self.alloc()};
            self.lower(s,*line,&mut scope,loops,current,next,top,p,procs)
                .map_err(|e|format!("line {line}: {e}"))?;
            current=next;
        }
        Ok(())
    }
    fn lower(&mut self,s:&Stmt,line:usize,scope:&mut Bindings,loops:&[LoopTarget],
        id:usize,next:usize,top:bool,p:&Procedure,procs:&Procs<'_>)->Result<(),String> {
        let eval=|e:&Expr|condition(e,&scope.types,procs,contains_comparison(e));
        match s {
            Stmt::Label(name)=>{
                // Jumping into a lexical block would bypass its initialization.
                if !top{return Err(crate::debug::diagnostic("labels inside structured blocks are not supported"));}
                if self.labels.insert(name.clone(),id).is_some(){return Err(crate::debug::diagnostic(format!("duplicate label {name}")));}
                self.connect(id,line,scope,next);
            }
            Stmt::OnErrorResumeNext=>{
                self.handlers=true;
                self.set(id,line,scope,String::new(),Edge::ResumeMode(next));
            }
            Stmt::Resume(target)=>{
                self.handlers=true;
                self.set(id,line,scope,String::new(),Edge::Resume(target.clone()));
            }
            Stmt::OnError{number,target}=>{
                self.handlers=true;
                let number=match number {Some(e)=>format!("error_number(&{})",expr(e,&scope.types,procs)?),None=>"0".into()};
                self.set(id,line,scope,String::new(),Edge::Handler{number,target:target.clone(),next});
            }
            Stmt::GoTo(label)=>self.set(id,line,scope,String::new(),Edge::Jump(label.clone())),
            Stmt::GoSub(label)=>self.set(id,line,scope,String::new(),Edge::GoSub{label:label.clone(),next,saved:scope.nested.clone()}),
            Stmt::Return=>self.set(id,line,scope,String::new(),Edge::Return),
            Stmt::Exit=>self.set(id,line,scope,String::new(),Edge::Stop),
            Stmt::ExitLoop(kind)=>{
                let target=loops.iter().rev().find(|l|l.kind==*kind)
                    .ok_or_else(||crate::debug::diagnostic(format!("Exit {kind:?} requires an enclosing matching loop")))?;
                self.connect(id,line,scope,target.exit);
            }
            Stmt::DimList(name,ty)=>{
                if p.static_locals{self.connect(id,line,scope,next);return Ok(());}
                scope.types.insert_list(name,*ty)?;
                let index=self.locals.len();self.locals.push(Ty::Variant);
                scope.locals.insert(name.clone(),index);
                if !top{scope.nested.push(index);}
                self.set(id,line,scope,format!("put(&__locals[{index}],T::Variant,list_new(T::{ty:?}));"),Edge::Next(next));
            }
            Stmt::DimArray{name,ty,bounds}=>{
                if p.static_locals{self.connect(id,line,scope,next);return Ok(());}
                let code=bounds_code(bounds,&scope.types,procs)?;
                scope.types.insert_array(name,*ty)?;
                let index=self.locals.len();self.locals.push(Ty::Variant);
                scope.locals.insert(name.clone(),index);
                if !top{scope.nested.push(index);}
                self.set(id,line,scope,format!("put(&__locals[{index}],T::Variant,array_new(T::{ty:?},{},{code}));",bounds.is_empty()),Edge::Next(next));
            }
            Stmt::DimObject(name,_)=>{
                if p.static_locals{self.connect(id,line,scope,next);return Ok(());}
                // Keep the handle across dispatches, but reset it on every visit to Dim.
                let declaration=statement(s,line,p,&mut scope.types,procs,&[])?;
                if top{
                    writeln!(self.object_declarations,"{declaration}").unwrap();
                }else{
                    scope.types.nested_objects.insert(name.clone(),self.object_count);
                    self.object_count+=1;
                }
                self.set(id,line,scope,format!("{}=None;",scope.types.object_place(name)),Edge::Next(next));
            }
            Stmt::Dim(name,ty)=>{
                if p.static_locals{self.connect(id,line,scope,next);return Ok(());}
                if scope.types.insert(name.clone(),*ty).is_some(){return Err(crate::debug::diagnostic(format!("duplicate variable {name}")));}
                let index=self.locals.len();self.locals.push(*ty);
                scope.locals.insert(name.clone(),index);
                if !top{scope.nested.push(index);}
                self.set(id,line,scope,format!("put(&__locals[{index}],T::{ty:?},default_value(T::{ty:?}));"),Edge::Next(next));
            }
            Stmt::If{branches,otherwise}=>{
                let mut current=id;
                for (i,(cond_line,e,b)) in branches.iter().enumerate(){
                    let yes=self.alloc();
                    let no=if i+1==branches.len()&&otherwise.is_empty(){next}else{self.alloc()};
                    self.test(current,*cond_line,scope,eval(e)?,yes,no);self.nodes[current].after=next;
                    self.lower_block(b,scope.clone(),loops,yes,next,false,p,procs)?;
                    current=no;
                }
                if !otherwise.is_empty(){self.lower_block(otherwise,scope.clone(),loops,current,next,false,p,procs)?;}
            }
            Stmt::Select{selector,cases,otherwise}=>{
                let value=expr(selector,&scope.types,procs)?;
                let index=self.locals.len();self.locals.push(Ty::Variant);
                let mut selected=scope.clone();selected.nested.push(index);
                let mut current=self.alloc();
                self.set(id,line,scope,format!("put(&__locals[{index}],T::Variant,{value});"),Edge::Next(current));
                for (i,arm) in cases.iter().enumerate(){
                    let yes=self.alloc();
                    let no=if i+1==cases.len()&&otherwise.is_empty(){next}else{self.alloc()};
                    let test=case_test(arm,&format!("get(&__locals[{index}])"),&scope.types,procs)
                        .map_err(|e|format!("case at line {}: {e}",arm.line))?;
                    self.test(current,arm.line,&selected,test,yes,no);
                    self.nodes[current].after=next;
                    self.lower_block(&arm.body,selected.clone(),loops,yes,next,false,p,procs)?;
                    current=no;
                }
                if !otherwise.is_empty()||cases.is_empty(){
                    self.lower_block(otherwise,selected,loops,current,next,false,p,procs)?;
                }
            }
            Stmt::While{condition:e,body}=>{
                let yes=self.alloc();
                self.test(id,line,scope,eval(e)?,yes,next);
                let mut inner=loops.to_vec();inner.push(LoopTarget{kind:LoopKind::While,exit:next});
                self.lower_block(body,scope.clone(),&inner,yes,id,false,p,procs)?;
            }
            Stmt::Do{before,after,after_line,body}=>{
                let entry=self.alloc();
                let bottom=if after.is_some(){self.alloc()}else{id};
                if let Some((until,e))=before{
                    let (yes,no)=if *until{(next,entry)}else{(entry,next)};
                    self.test(id,line,scope,eval(e)?,yes,no);
                }else{self.connect(id,line,scope,entry);}
                if let Some((until,e))=after{
                    let (yes,no)=if *until{(next,entry)}else{(entry,next)};
                    self.test(bottom,*after_line,scope,eval(e)?,yes,no);self.nodes[bottom].after=next;
                }
                let mut inner=loops.to_vec();inner.push(LoopTarget{kind:LoopKind::Do,exit:next});
                self.lower_block(body,scope.clone(),&inner,entry,bottom,false,p,procs)?;
            }
            Stmt::ForAll{variable,collection,body}=>{
                if let Some((name,ty))=scope.types.list_collection(collection){
                    let mut inner=scope.clone();
                    if inner.types.insert(variable.clone(),ty).is_some(){return Err(crate::debug::diagnostic(format!("duplicate ForAll alias {variable}")));}
                    inner.types.list_aliases.insert(variable.clone());
                    let list=self.locals.len();self.locals.push(Ty::Variant);
                    let snapshot=self.locals.len();self.locals.push(Ty::Variant);
                    let cursor=self.locals.len();self.locals.push(Ty::Long);
                    let tag=self.locals.len();self.locals.push(Ty::String);
                    inner.list_aliases.insert(variable.clone(),(list,tag));
                    inner.nested.extend([list,snapshot,cursor,tag]);
                    let test=self.alloc();let entry=self.alloc();
                    self.set(id,line,scope,format!("put(&__locals[{list}],T::Variant,get(&v_{name})); put(&__locals[{snapshot}],T::Variant,list_tag_snapshot(&get(&__locals[{list}]))); put(&__locals[{cursor}],T::Long,V::Long(0));"),Edge::Next(test));
                    self.test(test,line,scope,format!("list_forall_advance(&__locals[{list}],&__locals[{snapshot}],&__locals[{cursor}],&__locals[{tag}])"),entry,next);
                    self.nodes[test].nested=inner.nested.clone();
                    self.nodes[test].after=next;
                    let mut loops=loops.to_vec();loops.push(LoopTarget{kind:LoopKind::ForAll,exit:next});
                    self.lower_block(body,inner,&loops,entry,test,false,p,procs)?;
                    return Ok(());
                }
                let value=expr(collection,&scope.types,procs)?;
                let mut inner=scope.clone();
                let ty=scope.types.record_array_type(collection).unwrap_or(Ty::Variant);
                if inner.types.insert(variable.clone(),ty).is_some(){return Err(crate::debug::diagnostic(format!("duplicate ForAll alias {variable}")));}
                let snapshot=self.locals.len();self.locals.push(Ty::Variant);
                let cursor=self.locals.len();self.locals.push(Ty::Long);
                let alias=self.locals.len();self.locals.push(Ty::Variant);
                inner.locals.insert(variable.clone(),alias);
                inner.nested.extend([snapshot,cursor,alias]);
                let test=self.alloc();let entry=self.alloc();
                let snapshot_value=if matches!(ty,Ty::Record(_)){format!("record_forall_snapshot({value},T::{ty:?})")}else{format!("forall_snapshot({value})")};
                self.set(id,line,scope,format!("put(&__locals[{snapshot}],T::Variant,{snapshot_value}); put(&__locals[{cursor}],T::Long,V::Long(0));"),Edge::Next(test));
                self.test(test,line,&inner,format!("forall_advance(&__locals[{snapshot}],&__locals[{cursor}],&__locals[{alias}])"),entry,next);
                self.nodes[test].after=next;
                let mut loops=loops.to_vec();loops.push(LoopTarget{kind:LoopKind::ForAll,exit:next});
                self.lower_block(body,inner,&loops,entry,test,false,p,procs)?;
            }
            Stmt::For{variable,start,end,step,body}=>{
                if scope.types.array_type(variable).is_some()||scope.types.list_type(variable).is_some(){return Err(crate::debug::diagnostic("For requires a scalar variable"));}
                let ty=*scope.types.get(variable).ok_or_else(||crate::debug::diagnostic(format!("undeclared For variable {variable}")))?;
                if !matches!(ty,Ty::Byte|Ty::Integer|Ty::Long|Ty::Single|Ty::Double|Ty::Currency|Ty::Variant){
                    return Err(crate::debug::diagnostic("For requires a numeric or Variant variable"));
                }
                let (start,end,step)=(expr(start,&scope.types,procs)?,expr(end,&scope.types,procs)?,expr(step,&scope.types,procs)?);
                let range=self.ranges;self.ranges+=1;
                let test=self.alloc();let entry=self.alloc();
                self.set(id,line,scope,format!("__ranges[{range}]=Some(for_range({start},{end},{step}));"),Edge::Next(test));
                self.set(test,line,scope,String::new(),Edge::ForNext{range,name:variable.clone(),ty,yes:entry,no:next});self.nodes[test].after=next;
                let mut inner=loops.to_vec();inner.push(LoopTarget{kind:LoopKind::For,exit:next});
                self.lower_block(body,scope.clone(),&inner,entry,test,false,p,procs)?;
            }
            _=>{
                let code=statement(s,line,p,&mut scope.types,procs,&[])?;
                self.set(id,line,scope,code,Edge::Next(next));
            }
        }
        self.nodes[id].after=next;
        Ok(())
    }
    fn emit(&self)->Result<String,String> {
        let mut out=self.object_declarations.clone();
        writeln!(out,"let mut __nested_objects:NestedObjects=vec![None;{}];",self.object_count).unwrap();
        let initial=self.locals.iter().map(|t|format!("slot(default_value(T::{t:?}))")).collect::<Vec<_>>().join(",");
        writeln!(out,"let __locals: Vec<Slot> = vec![{initial}];").unwrap();
        writeln!(out,"let mut __ranges: Vec<Option<ForRange>> = vec![None;{}];",self.ranges).unwrap();
        if self.handlers {out.push_str("let mut __handler=ErrorContext::default();\nlet mut __resume:Option<ResumeFrame>=None;\n");}
        out.push_str("let mut __gosub: Vec<GoSubFrame> = Vec::new();\nlet mut __pc:usize=0;\n'flow: loop {match __pc {\n");
        for (id,node) in self.nodes.iter().enumerate(){
            writeln!(out,"{id} => {{ // source line {}",node.line).unwrap();
            let guarded=self.handlers&&!matches!(&node.edge,Edge::Stop);
            if guarded {out.push_str("let __result:Result<(),ScriptError>=catch_script(|| {\n");}
            writeln!(out,"set_source_line({});\n{}{}",node.line,node.aliases,node.code).unwrap();
            let target=|label:&str|self.labels.get(label).copied()
                .ok_or_else(||crate::debug::diagnostic(format!("line {}: unknown label {label}",node.line)));
            match &node.edge {
                Edge::Next(n)=>writeln!(out,"__pc={n};").unwrap(),
                Edge::Branch{test,yes,no}=>writeln!(out,"__pc=if {test} {{{yes}}} else {{{no}}};").unwrap(),
                Edge::Handler{number,target:label,next}=>{
                    let handler=match label {Some(label)=>format!("Some({})",target(label)?),None=>"None".into()};
                    writeln!(out,"let number={number}; __handler.set(number,{handler});").unwrap();
                    if label.is_none(){out.push_str("if number==0 {__resume=None;}\n");}
                    writeln!(out,"__pc={next};").unwrap();
                }
                Edge::ResumeMode(next)=>writeln!(out,"__handler.resume_mode(); __resume=None; __pc={next};").unwrap(),
                Edge::Resume(mode)=>{
                    let destination=match mode {ResumeTarget::Current=>"frame.current".into(),ResumeTarget::Next=>"frame.after".into(),ResumeTarget::Label(label)=>target(label)?.to_string()};
                    writeln!(out,"let frame=__resume.take().unwrap_or_else(||script_error(20,\"Resume without error\")); __pc={destination}; __ranges=frame.ranges; __gosub=frame.gosub; __nested_objects=frame.objects; for (id,value) in frame.locals {{restore_local(&__locals[id],value);}} __handler.active=false; clear_error();").unwrap();
                }
                Edge::Jump(label)=>writeln!(out,"__pc={};",target(label)?).unwrap(),
                Edge::GoSub{label,next,saved}=>{
                    let saved=saved.iter().map(|i|format!("({i},get(&__locals[{i}]))")).collect::<Vec<_>>().join(",");
                    writeln!(out,"__gosub.push(({next},__ranges.clone(),vec![{saved}],__nested_objects.clone())); __pc={};",target(label)?).unwrap();
                }
                Edge::Return=>out.push_str("let (resume,ranges,locals,objects)=__gosub.pop().unwrap_or_else(||script_error(5,\"Return without GoSub\"));\n__ranges=ranges; __nested_objects=objects; for (id,value) in locals {restore_local(&__locals[id],value);} __pc=resume;\n"),
                Edge::ForNext{range,name,ty,yes,no}=>writeln!(out,"let mut range=__ranges[{range}].expect(\"uninitialized For range\"); if let Some(value)=range.next() {{put(&v_{name},T::{ty:?},V::Long(value)); __ranges[{range}]=Some(range); __pc={yes};}} else {{__ranges[{range}]=Some(range); __pc={no};}}").unwrap(),
                Edge::Stop=>out.push_str("break 'flow;\n"),
            }
            if guarded {
                let locals=node.nested.iter().map(|i|format!("({i},get(&__locals[{i}]))")).collect::<Vec<_>>().join(",");
                writeln!(out,"}});\nif let Err(error)=__result {{match __handler.capture(&error) {{ HandlerAction::Jump(target)=>{{__resume=Some(ResumeFrame{{current:{id},after:{},ranges:__ranges.clone(),locals:vec![{locals}],objects:__nested_objects.clone(),gosub:__gosub.clone()}}); __pc=target;}}, HandlerAction::Next=>__pc={}, HandlerAction::Propagate=>std::panic::resume_unwind(Box::new(error)),}}}}",node.after,node.after).unwrap();
            }
            out.push_str("}\n");
        }
        out.push_str("_=>unreachable!(\"invalid control-flow target\"),\n}}\n");
        Ok(out)
    }
}

pub(super) fn generate(p:&Procedure,scope:Scope,procs:&Procs<'_>)->Result<String,String> {
    let mut graph=Graph::default();
    let entry=graph.alloc();let end=graph.alloc();
    graph.lower_block(&p.body,Bindings{types:scope,locals:BTreeMap::new(),list_aliases:BTreeMap::new(),nested:Vec::new()},&[],entry,end,true,p,procs)?;
    graph.emit()
}
