//! Native CFG lowering for procedures containing labels or arbitrary jumps.
//! Edges are resolved at compile time. The generated Rust dispatches native blocks,
//! not source strings or bytecode instructions.
use super::{condition,contains_comparison,expr,statement,Procs,Scope};
use crate::ast::*;
use std::collections::{BTreeMap,HashMap};
use std::fmt::Write;

pub(super) fn required(body:&Block)->bool {
    body.iter().any(|(_,s)|match s {
        Stmt::Label(_)|Stmt::GoTo(_)|Stmt::GoSub(_)|Stmt::Return|Stmt::OnError{..}=>true,
        Stmt::If{branches,otherwise}=>branches.iter().any(|(_,_,b)|required(b))||required(otherwise),
        Stmt::For{body,..}|Stmt::While{body,..}|Stmt::Do{body,..}=>required(body),
        _=>false,
    })
}

#[derive(Clone)]
struct Bindings {
    types:Scope,
    locals:BTreeMap<String,usize>,
    nested:Vec<usize>,
}
impl Bindings {
    fn aliases(&self)->String {
        self.locals.iter().map(|(n,i)|format!("let v_{n}=__locals[{i}].clone();\n")).collect()
    }
}
#[derive(Clone,Copy)]
struct LoopTarget {kind:LoopKind,exit:usize}

enum Edge {
    Next(usize),
    Branch {test:String,yes:usize,no:usize},
    Jump(String),
    Handler {number:String,target:Option<String>,next:usize},
    GoSub {label:String,next:usize,saved:Vec<usize>},
    Return,
    ForNext {range:usize,name:String,ty:Ty,yes:usize,no:usize},
    Stop,
}
struct Node {line:usize,aliases:String,code:String,edge:Edge}
#[derive(Default)]
struct Graph {
    nodes:Vec<Node>,
    labels:HashMap<String,usize>,
    locals:Vec<Ty>,
    ranges:usize,
    handlers:bool,
}
impl Graph {
    fn alloc(&mut self)->usize {
        let id=self.nodes.len();
        self.nodes.push(Node{line:0,aliases:String::new(),code:String::new(),edge:Edge::Stop});
        id
    }
    fn set(&mut self,id:usize,line:usize,scope:&Bindings,code:String,edge:Edge) {
        self.nodes[id]=Node{line,aliases:scope.aliases(),code,edge};
    }
    fn connect(&mut self,id:usize,line:usize,scope:&Bindings,next:usize) {
        self.set(id,line,scope,String::new(),Edge::Next(next));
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
                if !top{return Err("labels inside structured blocks are not supported".into());}
                if self.labels.insert(name.clone(),id).is_some(){return Err(format!("duplicate label {name}"));}
                self.connect(id,line,scope,next);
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
                    .ok_or_else(||format!("Exit {kind:?} requires an enclosing matching loop"))?;
                self.connect(id,line,scope,target.exit);
            }
            Stmt::Dim(name,ty)=>{
                if scope.types.insert(name.clone(),*ty).is_some(){return Err(format!("duplicate variable {name}"));}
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
                    self.test(current,*cond_line,scope,eval(e)?,yes,no);
                    self.lower_block(b,scope.clone(),loops,yes,next,false,p,procs)?;
                    current=no;
                }
                if !otherwise.is_empty(){self.lower_block(otherwise,scope.clone(),loops,current,next,false,p,procs)?;}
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
                    self.test(bottom,*after_line,scope,eval(e)?,yes,no);
                }
                let mut inner=loops.to_vec();inner.push(LoopTarget{kind:LoopKind::Do,exit:next});
                self.lower_block(body,scope.clone(),&inner,entry,bottom,false,p,procs)?;
            }
            Stmt::For{variable,start,end,step,body}=>{
                let ty=*scope.types.get(variable).ok_or_else(||format!("undeclared For variable {variable}"))?;
                if !matches!(ty,Ty::Byte|Ty::Integer|Ty::Long|Ty::Single|Ty::Double|Ty::Currency|Ty::Variant){
                    return Err("For requires a numeric or Variant variable".into());
                }
                let (start,end,step)=(expr(start,&scope.types,procs)?,expr(end,&scope.types,procs)?,expr(step,&scope.types,procs)?);
                let range=self.ranges;self.ranges+=1;
                let test=self.alloc();let entry=self.alloc();
                self.set(id,line,scope,format!("__ranges[{range}]=Some(for_range({start},{end},{step}));"),Edge::Next(test));
                self.set(test,line,scope,String::new(),Edge::ForNext{range,name:variable.clone(),ty,yes:entry,no:next});
                let mut inner=loops.to_vec();inner.push(LoopTarget{kind:LoopKind::For,exit:next});
                self.lower_block(body,scope.clone(),&inner,entry,test,false,p,procs)?;
            }
            _=>{
                let code=statement(s,line,p,&mut scope.types,procs,&[])?;
                self.set(id,line,scope,code,Edge::Next(next));
            }
        }
        Ok(())
    }
    fn emit(&self)->Result<String,String> {
        let mut out=String::new();
        let initial=self.locals.iter().map(|t|format!("slot(default_value(T::{t:?}))")).collect::<Vec<_>>().join(",");
        writeln!(out,"let __locals: Vec<Slot> = vec![{initial}];").unwrap();
        writeln!(out,"let mut __ranges: Vec<Option<ForRange>> = vec![None;{}];",self.ranges).unwrap();
        if self.handlers {out.push_str("let mut __handler=ErrorContext::default();\n");}
        out.push_str("let mut __gosub: Vec<(usize,Vec<Option<ForRange>>,Vec<(usize,V)>)> = Vec::new();\nlet mut __pc:usize=0;\n'flow: loop {match __pc {\n");
        for (id,node) in self.nodes.iter().enumerate(){
            writeln!(out,"{id} => {{ // source line {}",node.line).unwrap();
            let guarded=self.handlers&&!matches!(&node.edge,Edge::Stop);
            if guarded {out.push_str("let __result=catch_script(|| {\n");}
            writeln!(out,"set_source_line({});\n{}{}",node.line,node.aliases,node.code).unwrap();
            let target=|label:&str|self.labels.get(label).copied()
                .ok_or_else(||format!("line {}: unknown label {label}",node.line));
            match &node.edge {
                Edge::Next(n)=>writeln!(out,"__pc={n};").unwrap(),
                Edge::Branch{test,yes,no}=>writeln!(out,"__pc=if {test} {{{yes}}} else {{{no}}};").unwrap(),
                Edge::Handler{number,target:label,next}=>{
                    let handler=match label {Some(label)=>format!("Some({})",target(label)?),None=>"None".into()};
                    writeln!(out,"__handler.set({number},{handler}); __pc={next};").unwrap();
                }
                Edge::Jump(label)=>writeln!(out,"__pc={};",target(label)?).unwrap(),
                Edge::GoSub{label,next,saved}=>{
                    let saved=saved.iter().map(|i|format!("({i},get(&__locals[{i}]))")).collect::<Vec<_>>().join(",");
                    writeln!(out,"__gosub.push(({next},__ranges.clone(),vec![{saved}])); __pc={};",target(label)?).unwrap();
                }
                Edge::Return=>out.push_str("let (resume,ranges,locals)=__gosub.pop().unwrap_or_else(||script_error(5,\"Return without GoSub\"));\n__ranges=ranges; for (id,value) in locals {*__locals[id].borrow_mut()=value;} __pc=resume;\n"),
                Edge::ForNext{range,name,ty,yes,no}=>writeln!(out,"if let Some(value)=__ranges[{range}].as_mut().expect(\"uninitialized For range\").next() {{put(&v_{name},T::{ty:?},V::Long(value)); __pc={yes};}} else {{__pc={no};}}").unwrap(),
                Edge::Stop=>out.push_str("break 'flow;\n"),
            }
            if guarded {
                out.push_str("});\nif let Err(error)=__result { if let Some(target)=__handler.capture(&error) { __pc=target; } else { std::panic::resume_unwind(Box::new(error)); } }\n");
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
    graph.lower_block(&p.body,Bindings{types:scope,locals:BTreeMap::new(),nested:Vec::new()},&[],entry,end,true,p,procs)?;
    graph.emit()
}
