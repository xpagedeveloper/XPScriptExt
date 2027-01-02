mod flow;
mod constant;
use crate::ast::*;
use std::collections::HashMap;
use std::fmt::Write;

#[derive(Clone,Default)]
struct Scope {
    classes:std::rc::Rc<Vec<ClassDecl>>,
    objects:HashMap<String,usize>,
    method_class:Option<usize>,
    persistent:HashMap<String,String>,
    nested_objects:HashMap<String,usize>,
    records:std::rc::Rc<Vec<RecordDecl>>,
    types:HashMap<String,Ty>,
    constants:HashMap<String,constant::Value>,
    arrays:std::collections::HashSet<String>,
    lists:std::collections::HashSet<String>,
    list_aliases:std::collections::HashSet<String>,
    module_names:std::collections::HashSet<String>,
}
#[derive(Clone, Copy)]
enum ClassPropertyKind { Get, Let, Set }
fn class_property_fn(owner:usize, method:&ClassMethod, accessor:ClassPropertyKind)->String{
    let name=&method.procedure.name;
    if method.dispatch==ClassDispatch::Static{return format!("class_{owner}_{}_{}",match accessor{ClassPropertyKind::Get=>"get",ClassPropertyKind::Let|ClassPropertyKind::Set=>"set"},name);}
    format!("dispatch_{owner}_{}_{}",match accessor{ClassPropertyKind::Get=>"get",ClassPropertyKind::Let=>"let",ClassPropertyKind::Set=>"set"},name)
}
impl Scope {
    fn new()->Self{Self::default()}
    fn get(&self,n:&str)->Option<&Ty>{self.types.get(n)}
    fn contains_key(&self,n:&str)->bool{self.types.contains_key(n)||self.constants.contains_key(n)}
    fn procedure_scope(&self)->Self{
        let mut scope=self.clone();
        scope.module_names=self.types.keys().chain(self.constants.keys()).chain(self.objects.keys()).cloned().collect();
        scope
    }
    fn has_local(&self,n:&str)->bool{(self.objects.contains_key(n)||self.contains_key(n))&&!self.module_names.contains(n)}
    fn hide_module(&mut self,n:&str){
        if self.module_names.remove(n){
            self.objects.remove(n);
            self.persistent.remove(n);
            self.types.remove(n);
            self.constants.remove(n);
            self.arrays.remove(n);
            self.lists.remove(n);
        }
    }
    fn insert(&mut self,n:String,ty:Ty)->Option<Ty>{
        if self.has_local(&n){return Some(ty);}
        self.hide_module(&n);
        self.types.insert(n,ty)
    }
    fn insert_array(&mut self,n:&str,ty:Ty)->Result<(),String>{
        if self.insert(n.to_owned(),ty).is_some(){return Err(crate::debug::diagnostic(format!("duplicate variable {n}")));}
        self.arrays.insert(n.to_owned());Ok(())
    }
    fn insert_list(&mut self,n:&str,ty:Ty)->Result<(),String>{
        if self.insert(n.to_owned(),ty).is_some(){return Err(crate::debug::diagnostic(format!("duplicate variable {n}")));}
        self.lists.insert(n.to_owned());Ok(())
    }
    fn persistent_object(&mut self,name:&str,id:usize,prefix:&str,out:&mut String){
        self.hide_module(name);
        let key=format!("{prefix}_obj_{name}");
        writeln!(out,"std::thread_local! {{ static {key}: RefCell<Option<Rc<Vec<Slot>>>> = const {{ RefCell::new(None) }}; }}").unwrap();
        self.objects.insert(name.into(),id);
        self.persistent.insert(name.into(),key);
    }
    fn object_place(&self,name:&str)->String{
        if let Some(index)=self.nested_objects.get(name){format!("__nested_objects[{index}]")}else{format!("obj_{name}")}
    }
    fn object_read(&self,name:&str)->String{
        if let Some(key)=self.persistent.get(name){format!("{key}.with_borrow(Clone::clone)")}
        else{format!("{}.clone()",self.object_place(name))}
    }
    // Base fields occupy the same prefix of every derived object layout.
    fn class_assignable(&self, expected:usize, actual:usize)->bool {
        let mut current=Some(actual);
        while let Some(id)=current {
            if id==expected{return true;}
            current=self.classes[id].base;
        }
        false
    }
    fn class_layout(&self, id:usize)->Vec<&ClassField>{
        let mut ancestry=Vec::new();
        let mut current=Some(id);
        while let Some(owner)=current {
            ancestry.push(owner);
            current=self.classes[owner].base;
        }
        let mut fields=Vec::with_capacity(self.class_field_count(id));
        for owner in ancestry.into_iter().rev(){
            fields.extend(self.classes[owner].fields.iter());
        }
        fields
    }
    fn class_member_accessible(&self, owner:usize, public:bool, protected:bool)->bool {
        public || self.method_class.is_some_and(|caller|caller==owner || (protected && self.class_assignable(owner,caller)))
    }
    fn class_method_owner(&self, mut id:usize, name:&str)->Option<usize>{
        loop {
            let class=&self.classes[id];
            if class.methods.iter().any(|method|method.procedure.name==name){return Some(id);}
            id=class.base?;
        }
    }
    fn class_method(&self, mut id:usize, name:&str)->Result<(usize,&ClassMethod),String>{
        loop {
            let class=&self.classes[id];
            if let Some(method)=class.methods.iter().find(|method|method.procedure.name==name){
                if !self.class_member_accessible(id,method.public,method.protected){
                    return Err(crate::debug::diagnostic(format!("{} Class method {name}",if method.protected{"protected"}else{"private"})));
                }
                return Ok((id,method));
            }
            match class.base {
                Some(base)=>id=base,
                None=>return Err(crate::debug::diagnostic(format!("unknown Class method {name}"))),
            }
        }
    }
    fn class_property(&self, mut id:usize, name:&str, accessor:ClassPropertyKind)->Result<(usize,&ClassMethod),String>{
        loop {
            let class=&self.classes[id];
            if let Some(method)=class.methods.iter().find(|method|method.procedure.name==name&&match accessor{ClassPropertyKind::Get=>method.property_get,ClassPropertyKind::Let=>method.property_let,ClassPropertyKind::Set=>method.property_set}){
                if !self.class_member_accessible(id,method.public,method.protected){
                    return Err(crate::debug::diagnostic(format!("{} Class method {name}",if method.protected{"protected"}else{"private"})));
                }
                return Ok((id,method));
            }
            match class.base {
                Some(base)=>id=base,
                None=>return Err(crate::debug::diagnostic(format!("unknown Class property {name}"))),
            }
        }
    }
    fn class_property_owner(&self, mut id:usize, name:&str, accessor:ClassPropertyKind)->Option<usize>{
        loop {
            let class=&self.classes[id];
            if class.methods.iter().any(|method|method.procedure.name==name&&match accessor{ClassPropertyKind::Get=>method.property_get,ClassPropertyKind::Let=>method.property_let,ClassPropertyKind::Set=>method.property_set}){return Some(id);}
            id=class.base?;
        }
    }
    fn class_field_count(&self, mut id:usize)->usize {
        let mut count=0;
        loop {
            let class=&self.classes[id];
            count+=class.fields.len();
            match class.base {Some(base)=>id=base,None=>return count}
        }
    }
    fn class_field(&self,id:usize,name:&str)->Result<(usize,&ClassFieldType),String>{
        let mut owner=id;
        loop {
            let class=&self.classes[owner];
            if let Some((index,field))=class.fields.iter().enumerate().find(|(_,f)|f.name==name){
                if !self.class_member_accessible(owner,field.public,field.protected){return Err(crate::debug::diagnostic(format!("{} Class field {name}",if field.protected{"protected"}else{"private"})));}
                let offset=class.base.map_or(0,|base|self.class_field_count(base));
                return Ok((offset+index,&field.ty));
            }
            match class.base {
                Some(base)=>owner=base,
                None=>return Err(crate::debug::diagnostic(format!("unknown Class field {name}"))),
            }
        }
    }
    fn class_byval_argument(&self, expected: usize, arg: &Expr) -> Result<String, String> {
        let path = match arg {
            Expr::Var(name) => name.clone(),
            Expr::Member(root, fields) => format!("{}.{}", root, fields.join(".")),
            _ => return Err(crate::debug::diagnostic("ByVal Class parameter requires a Class reference")),
        };
        let (actual, value) = self.reference_path(&path)?;
        if !self.class_assignable(expected, actual) {
            return Err(crate::debug::diagnostic("incompatible Class parameter type"));
        }
        Ok(format!("object_copy({value})"))
    }
    fn reference_path(&self,path:&str)->Result<(usize,String),String>{
        let mut parts=path.split('.');
        let root=parts.next().unwrap();
        let mut id=*self.objects.get(root).ok_or_else(||crate::debug::diagnostic(format!("Set requires a Class variable {root}")))?;
        let mut value=self.object_read(root);
        for field in parts{
            let (index,ty)=self.class_field(id,field)?;
            let ClassFieldType::Reference(next)=ty else{return Err(crate::debug::diagnostic("Set requires a Class reference field"));};
            id=*next;
            value=format!("object_child({value},{index})");
        }
        Ok((id,value))
    }
    fn field_slot(&self,name:&str,indices:&[usize])->String{
        if self.objects.contains_key(name){
            let (field,parents)=indices.split_last().unwrap();
            let mut object=self.object_read(name);
            for index in parents{object=format!("object_child({object},{index})");}
            format!("object_required({object})[{field}].clone()")
        }else{format!("record_field(&v_{name},&{indices:?})")}
    }
    fn member(&self,name:&str,path:&[String])->Result<(Vec<usize>,Ty,bool),String>{
        if let Some(&id)=self.objects.get(name){
            let mut class=id;
            let mut indices=Vec::new();
            for (position,field) in path.iter().enumerate(){
                let (index,ty)=self.class_field(class,field)?;
                indices.push(index);
                match ty{
                    ClassFieldType::Reference(next)=>class=*next,
                    ClassFieldType::Value(ty) if position+1==path.len()=>return Ok((indices,*ty,false)),
                    _=>return Err(crate::debug::diagnostic("scalar Class field has no members")),
                }
            }
            return Err(crate::debug::diagnostic("Class reference field requires Set"));
        }
        if self.list_type(name).is_some()||self.array_type(name).is_some(){
            return Err(crate::debug::diagnostic("collection Type members require an element value or ByRef alias"));
        }
        let ty=self.get(name).copied().ok_or_else(||crate::debug::diagnostic(format!("undeclared variable {name}")))?;
        self.member_from(name,ty,path)
    }
    fn indexed_member(&self,name:&str,path:&[String],terminal:bool)->Result<(Vec<usize>,Ty,bool),String>{
        let ty=self.list_type(name).or_else(||self.array_type(name)).ok_or_else(||crate::debug::diagnostic("indexed Type members require a declared Type collection"))?;
        if !matches!(ty,Ty::Record(_)){return Err(crate::debug::diagnostic("indexed Type members require a declared Type collection"));}
        let (indices,field_ty,array)=self.member_from(name,ty,path)?;
        if terminal&&!array{return Err(crate::debug::diagnostic("expected array Type field"));}
        Ok((indices,field_ty,array&&!terminal))
    }
    fn member_from(&self,name:&str,mut ty:Ty,path:&[String])->Result<(Vec<usize>,Ty,bool),String>{
        let mut indices=Vec::new();
        let mut array=false;
        for field in path{
            if array{return Err(crate::debug::diagnostic("array Type field requires subscripts"));}
            let Ty::Record(id)=ty else{return Err(crate::debug::diagnostic(format!("non-Type member in {name}.{}",path.join("."))));};
            let (index,(_,field_ty,bounds))=self.records[id].fields.iter().enumerate().find(|(_, (n,_,_))|n==field)
                .ok_or_else(||crate::debug::diagnostic(format!("unknown Type field {name}.{}",path.join("."))))?;
            indices.push(index);
            ty=*field_ty;
            array=bounds.is_some();
        }
        Ok((indices,ty,array))
    }
    fn array_member(&self,name:&str,path:&[String])->Result<(Vec<usize>,Ty),String>{
        let (indices,ty,array)=self.member(name,path)?;
        if !array{return Err(crate::debug::diagnostic("expected array Type field"));}
        Ok((indices,ty))
    }
    fn list_type(&self,n:&str)->Option<Ty>{
        if self.lists.contains(n){self.get(n).copied()}else{None}
    }
    fn list_collection<'a>(&self,e:&'a Expr)->Option<(&'a str,Ty)>{
        if let Expr::Var(name)=e{self.list_type(name).map(|ty|(name.as_str(),ty))}else{None}
    }
    fn array_type(&self,n:&str)->Option<Ty>{
        if self.arrays.contains(n){self.get(n).copied()}else{None}
    }
    fn record_array_type(&self,e:&Expr)->Option<Ty>{
        if let Expr::Var(name)=e{self.array_type(name).filter(|ty|matches!(ty,Ty::Record(_)))}else{None}
    }
    fn is_indexable(&self,n:&str)->bool{self.array_type(n).is_some()||(self.list_type(n).is_none()&&self.get(n)==Some(&Ty::Variant))}
}
type Procs<'a> = HashMap<&'a str, &'a Procedure>;

fn parent_lifecycle_calls(body:&Block,name:&str,calls:&mut Vec<(usize,usize,bool)>,nested:bool){
    for (index,(_,stmt)) in body.iter().enumerate(){
        if let Stmt::ParentCall(method,args)=stmt {
            if method==name{calls.push((index,args.len(),nested));}
        }
        let nested_body=match stmt {
            Stmt::If{branches,otherwise}=>{
                for (_,_,body) in branches{parent_lifecycle_calls(body,name,calls,true);}
                parent_lifecycle_calls(otherwise,name,calls,true);None
            }
            Stmt::Select{cases,otherwise,..}=>{
                for arm in cases{parent_lifecycle_calls(&arm.body,name,calls,true);}
                parent_lifecycle_calls(otherwise,name,calls,true);None
            }
            Stmt::ForAll{body,..}|Stmt::For{body,..}|Stmt::While{body,..}|Stmt::Do{body,..}=>Some(body),
            _=>None,
        };
        if let Some(body)=nested_body{parent_lifecycle_calls(body,name,calls,true);}
    }
}

pub fn generate(program: &Program) -> Result<String, String> {
    generate_with_sources(program,&[])
}
pub(crate) fn generate_with_sources(program:&Program,files:&[crate::source::SourceFile])->Result<String,String> {
    let mut procs = Procs::new();
    for p in &program.procedures {
        if procs.insert(&p.name, p).is_some() { return Err(crate::debug::diagnostic(format!("duplicate procedure {}", p.name))); }
    }
    let main = procs.get("main").or_else(||procs.get("initialize"))
        .ok_or_else(||crate::debug::diagnostic("missing Sub Main() or Sub Initialize()"))?;
    if main.returns.is_some() || !main.params.is_empty() { return Err(crate::debug::diagnostic(format!("entry point must be Sub {}()",main.spelling))); }
    let mut out = String::from("#![allow(dead_code, unused_variables, unreachable_code)]\n");
    out.push_str(include_str!("runtime_source.rs"));
    out.push_str(include_str!("object_runtime.rs"));
    out.push_str(include_str!("array_runtime.rs"));
    out.push_str(include_str!("list_runtime.rs"));
    out.push_str(include_str!("error_runtime.rs"));
    out.push_str("const SOURCE_FILES:&[(&str,usize,usize)]=&[\n");
    for f in files {
        let name=f.path.file_name().unwrap_or_default().to_string_lossy();
        writeln!(out,"({name:?},{},{}),",f.first,f.lines).unwrap();
    }
    out.push_str("];\n");
    out.push_str(include_str!("currency_runtime.rs"));
    out.push_str(include_str!("date_runtime.rs"));
    out.push_str(include_str!("local_clock_runtime.rs"));
    out.push_str(include_str!("operator_runtime.rs"));
    out.push_str(include_str!("random_runtime.rs"));
    out.push_str(include_str!("charset.rs"));
    writeln!(out, "const PROGRAM_CHARSET: Charset = Charset::{:?};", program.charset).unwrap();
    writeln!(out, "const PROGRAM_COMPARE_NO_CASE: bool = {};", program.compare_no_case).unwrap();
    out.push_str(include_str!("encoding_runtime.rs"));
    out.push_str(include_str!("builtin_runtime.rs"));
    let mut module_scope=Scope::new();
    module_scope.classes=std::rc::Rc::new(program.classes.clone());
    module_scope.records=std::rc::Rc::new(program.records.clone());
    for record in &program.records{
        if procs.contains_key(record.name.as_str()){
            return Err(crate::debug::diagnostic(format!("Type conflicts with procedure {}",record.name)));
        }
    }
    for (line,name,ty,value) in &program.constants {
        if procs.contains_key(name.as_str()){return Err(crate::debug::diagnostic(format!("line {line}: constant conflicts with procedure {name}")));}
        declare_constant(&mut module_scope,name,*ty,value).map_err(|e|format!("line {line}: {e}"))?;
    }
    emit_record_defaults(&mut out,&module_scope)?;
    // Each generated program owns one slot per module declaration.
    let mut initialize_modules=String::new();
    for (line,name,id) in &program.module_objects{
        if procs.contains_key(name.as_str())||module_scope.has_local(name){
            return Err(crate::debug::diagnostic(format!("line {line}: duplicate module declaration {name}")));
        }
        module_scope.persistent_object(name,*id,"module",&mut out);
    }
    for (line,name,ty,bounds,list) in &program.module_variables {
        if procs.contains_key(name.as_str()) || module_scope.has_local(name){
            return Err(crate::debug::diagnostic(format!("line {line}: duplicate module declaration {name}")));
        }
        let initial=if *list{
            module_scope.insert_list(name,*ty)?;
            format!("list_new(T::{ty:?})")
        }else if let Some(bounds)=bounds {
            let code=constant::array_bounds(bounds,&module_scope.constants).map_err(|e|format!("line {line}: {e}"))?;
            module_scope.insert_array(name,*ty)?;
            format!("array_new(T::{ty:?},{},{code})",bounds.is_empty())
        }else{
            module_scope.insert(name.clone(),*ty);
            format!("default_value(T::{ty:?})")
        };
        writeln!(out,"std::thread_local! {{ static m_{name}: Slot = slot({initial}); }}").unwrap();
        writeln!(initialize_modules,"set_source_line({line}); m_{name}.with(|_|());").unwrap();
    }
    if !program.module_variables.is_empty(){
        writeln!(out,"fn initialize_modules() {{ {initialize_modules} }}").unwrap();
    }
    for p in &program.procedures {
        let mut scope = module_scope.procedure_scope();
        let mut params = Vec::new();
        for arg in &p.params {
            if arg.list {scope.insert_list(&arg.name,arg.ty)?;}
            else if arg.array {scope.insert_array(&arg.name,arg.ty)?;}
            else if scope.insert(arg.name.clone(), arg.ty).is_some() { return Err(crate::debug::diagnostic(format!("duplicate parameter {}", arg.name))); }
            params.push(format!("v_{}: Slot", arg.name));
        }
        let ret = if p.returns.is_some() {"V"} else {"()"};
        writeln!(out, "\nfn p_{}({}) -> {ret} {{", p.name, params.join(", ")).unwrap();
        writeln!(out,"let __source_frame=SourceFrame::enter({:?});",p.spelling).unwrap();
        for (_,name,_,_,_) in &program.module_variables {
            if scope.module_names.contains(name){
                writeln!(out,"let v_{name}=m_{name}.with(Clone::clone);").unwrap();
            }
        }
        if let Some(ty) = p.returns {
            if scope.insert(p.name.clone(), ty).is_some() { return Err(crate::debug::diagnostic("parameter conflicts with function result")); }
            writeln!(out, "let v_{} = slot(default_value(T::{ty:?}));", p.name).unwrap();
        }
        let mut static_names=std::collections::HashSet::new();
        discover_static_names(&p.body,p.static_locals,&mut static_names);
        if !static_names.is_empty(){
            let mut bound_scope=scope.clone();
            for name in &static_names{bound_scope.hide_module(name);}
            collect_static_slots(&p.body,p.static_locals,&mut scope,&mut bound_scope,&mut out)?;
        }
        let uses_cfg=flow::required(&p.body);
        crate::debug::trace(format_args!("procedure {}: {} lowering",p.spelling,if uses_cfg{"CFG"}else{"direct"}));
        if uses_cfg {
            out.push_str(&flow::generate(p,scope,&procs)?);
        } else {
            out.push_str(&emit_block(&p.body,p,&mut scope,&procs,&[])?);
        }
        if p.returns.is_some() { writeln!(out, "get(&v_{})", p.name).unwrap(); }
        out.push_str("}\n");
    }
    for (class_id,class) in program.classes.iter().enumerate() {
        // Resolve inherited names during rewriting; visibility is checked by member lookup.
        let mut visible_names=class.clone();
        let mut ancestor=class.base;
        while let Some(id)=ancestor {
            let base=&program.classes[id];
            visible_names.fields.extend(base.fields.iter().cloned());
            visible_names.methods.extend(base.methods.iter().cloned());
            ancestor=base.base;
        }
        for method in &class.methods {
            if method.dispatch==ClassDispatch::Abstract {continue;}
            let p=&method.procedure;
            let rust_name=if method.property_get{format!("get_{}",p.name)}else if method.property_let||method.property_set{format!("set_{}",p.name)}else{p.name.clone()};
            let mut parent_delete=Vec::new();
            parent_lifecycle_calls(&p.body,"delete",&mut parent_delete,false);
            if !parent_delete.is_empty(){return Err(crate::debug::diagnostic("Parent.Delete is invoked automatically"));}
            let mut scope=module_scope.procedure_scope();
            scope.objects.insert("__self".into(),class_id);
            scope.method_class=Some(class_id);
            for param in &p.params {
                let conflict = if let Some(id) = param.class_id {
                    scope.objects.insert(param.name.clone(), id).is_some()
                } else {
                    scope.objects.contains_key(&param.name) || scope.insert(param.name.clone(),param.ty).is_some()
                };
                if conflict || visible_names.fields.iter().any(|f|f.name==param.name) {
                    return Err(crate::debug::diagnostic(format!("Class method parameter conflicts with field or variable {}",param.name)));
                }
            }
            let rewritten=class_method_body(&p.body,&visible_names)?;
            let method_p=Procedure { body:rewritten, ..p.clone() };
            let params=p.params.iter().map(|param| {
                if param.class_id.is_some() {
                    format!(", mut obj_{}: Option<ClassObject>",param.name)
                } else {
                    format!(", v_{}: Slot",param.name)
                }
            }).collect::<String>();
            let ret=if p.returns.is_some() {" -> V"} else {""};
            writeln!(out,"fn class_{class_id}_{rust_name}(obj___self:Option<Rc<Vec<Slot>>>{params}){ret} {{").unwrap();
            writeln!(out,"let __source_frame=SourceFrame::enter({:?});",p.spelling).unwrap();
            for (_,name,_,_,_) in &program.module_variables {
                if scope.module_names.contains(name) {
                    writeln!(out,"let v_{name}=m_{name}.with(Clone::clone);").unwrap();
                }
            }
            if let Some(ty)=p.returns {
                if scope.insert(p.name.clone(),ty).is_some() {
                    return Err(crate::debug::diagnostic("Class Function result conflicts with parameter"));
                }
                writeln!(out,"let v_{}=slot(default_value(T::{ty:?}));",p.name).unwrap();
            }
            if flow::required(&method_p.body) {
                return Err(crate::debug::diagnostic("Class methods with control flow are not supported yet"));
            }
            out.push_str(&emit_block(&method_p.body,&method_p,&mut scope,&procs,&[])?);
            if p.returns.is_some() { writeln!(out,"get(&v_{})",p.name).unwrap(); }
            out.push_str("}\n");
        }
    }
    for (class_id,class) in program.classes.iter().enumerate(){
        let constructor=class.methods.iter().find(|method|method.procedure.name=="new");
        writeln!(out,"fn construct_class_{class_id}(object:Option<ClassObject>) {{").unwrap();
        if let Some(base)=class.base{writeln!(out,"construct_class_{base}(object.clone());").unwrap();}
        if constructor.is_some(){writeln!(out,"class_{class_id}_new(object);").unwrap();}
        out.push_str("}\n");

        let destructor=class.methods.iter().any(|method|method.procedure.name=="delete");
        writeln!(out,"fn delete_class_{class_id}(receiver:Option<ClassObject>) {{ let object=object_required(receiver); if !object_mark_deleted(&object,{class_id}) {{ return; }}").unwrap();
        if destructor{writeln!(out,"let own_result=catch_script(|| class_{class_id}_delete(Some(object.clone())));").unwrap();}
        else{out.push_str("let own_result:Result<(),ScriptError>=Ok(());\n");}
        let offset=class.base.map_or(0,|base|module_scope.class_field_count(base));
        for (index,field) in class.fields.iter().enumerate(){
            let ty=match &field.ty{ClassFieldType::Value(ty)=>format!("Some(T::{ty:?})"),ClassFieldType::Reference(_)=>"None".into()};
            writeln!(out,"object_clear_field(&object,{},{});",offset+index,ty).unwrap();
        }
        if let Some(base)=class.base{writeln!(out,"let base_result=catch_script(|| delete_class_{base}(Some(object.clone()))); if let Err(error)=base_result {{ std::panic::resume_unwind(Box::new(error)); }}").unwrap();}
        out.push_str("if let Err(error)=own_result { std::panic::resume_unwind(Box::new(error)); } }\n");
    }
    // Emit one dispatch wrapper per virtual declaration or override.
    for (owner,class) in program.classes.iter().enumerate() {
        for method in &class.methods {
            if method.dispatch==ClassDispatch::Static {continue;}
            let p=&method.procedure;
            let name=&p.name;
            let accessor=if method.property_get{Some((ClassPropertyKind::Get,"get"))}else if method.property_let{Some((ClassPropertyKind::Let,"let"))}else if method.property_set{Some((ClassPropertyKind::Set,"set"))}else{None};
            if let Some((kind,tag))=accessor {
                let params=p.params.iter().enumerate().map(|(i,param)|format!(", arg_{i}: {}",if param.class_id.is_some(){"Option<ClassObject>"}else{"Slot"})).collect::<String>();
                let args=(0..p.params.len()).map(|i|format!(", arg_{i}")).collect::<String>();
                let ret=if p.returns.is_some(){" -> V"}else{""};
                writeln!(out,"fn dispatch_{owner}_{tag}_{name}(receiver:Option<ClassObject>{params}){ret} {{ let object=object_required(receiver); match object_class(&object) {{").unwrap();
                for (actual,actual_class) in program.classes.iter().enumerate(){
                    if actual_class.abstract_class||!module_scope.class_assignable(owner,actual){continue;}
                    let target=module_scope.class_property_owner(actual,name,kind).expect("validated virtual property ancestry");
                    let target_method=program.classes[target].methods.iter().find(|candidate|candidate.procedure.name==*name&&match kind{ClassPropertyKind::Get=>candidate.property_get,ClassPropertyKind::Let=>candidate.property_let,ClassPropertyKind::Set=>candidate.property_set}).expect("resolved virtual accessor");
                    writeln!(out,"{actual} => class_{target}_{}_{}(Some(object){args}),",if target_method.property_get{"get"}else{"set"},name).unwrap();
                }
                writeln!(out,"_ => unreachable!(\"invalid virtual Class receiver\"), }} }}").unwrap();
                continue;
            }
            let params=p.params.iter().enumerate().map(|(i,param)|
                format!(", arg_{i}: {}",if param.class_id.is_some(){"Option<ClassObject>"}else{"Slot"})
            ).collect::<String>();
            let args=(0..p.params.len()).map(|i|format!(", arg_{i}")).collect::<String>();
            let ret=if p.returns.is_some(){" -> V"}else{""};
            writeln!(out,"fn dispatch_{owner}_{name}(receiver:Option<ClassObject>{params}){ret} {{").unwrap();
            writeln!(out,"let object=object_required(receiver); match object_class(&object) {{").unwrap();
            for actual in 0..program.classes.len() {
                if program.classes[actual].abstract_class || !module_scope.class_assignable(owner,actual){continue;}
                let target=module_scope.class_method_owner(actual,name).expect("validated virtual method ancestry");
                writeln!(out,"{actual} => class_{target}_{name}(Some(object){args}),").unwrap();
            }
            writeln!(out,"_ => unreachable!(\"invalid virtual Class receiver\"), }} }}").unwrap();
        }
    }
    let entry=if program.module_variables.is_empty(){format!("p_{}",main.name)}else{format!("|| {{ initialize_modules(); p_{}(); }}",main.name)};
    if crate::debug::enabled(){
        out.push_str(include_str!("native_debug_runtime.rs"));
        writeln!(out,"fn main() {{ install_native_debug_hook(); run_program({entry}); }}").unwrap();
    }else{
        writeln!(out,"fn main() {{ run_program({entry}); }}").unwrap();
    }
    Ok(out)
}

fn class_method_expr(expr:&Expr,class:&ClassDecl)->Expr {
    match expr {
        Expr::Var(name) if class.fields.iter().any(|f|f.name==*name) =>
            Expr::Member("__self".into(),vec![name.clone()]),
        Expr::Member(name,path) if class.fields.iter().any(|f|f.name==*name) => {
            let mut fields=vec![name.clone()];
            fields.extend(path.iter().cloned());
            Expr::Member("__self".into(),fields)
        },
        Expr::Binary(op,a,b)=>Expr::Binary(op.clone(),Box::new(class_method_expr(a,class)),Box::new(class_method_expr(b,class))),
        Expr::Unary(op,a)=>Expr::Unary(op.clone(),Box::new(class_method_expr(a,class))),
        Expr::Call(name,args)=>Expr::Call(name.clone(),args.iter().map(|arg|class_method_expr(arg,class)).collect()),
        _=>expr.clone(),
    }
}
fn class_method_body(body:&Block,class:&ClassDecl)->Result<Block,String> {
    let mut rewritten=Vec::new();
    for (line,stmt) in body {
        let stmt=match stmt {
            Stmt::Assign(name,value) if class.fields.iter().any(|f|f.name==*name) =>
                Stmt::MemberAssign("__self".into(),vec![name.clone()],class_method_expr(value,class)),
            Stmt::Assign(name,value)=>Stmt::Assign(name.clone(),class_method_expr(value,class)),
            Stmt::DeleteObject(name) if class.fields.iter().any(|field|field.name==*name) =>
                Stmt::DeleteObject(format!("__self.{name}")),
            Stmt::SetObject(target,source)=>{
                let target=if class.fields.iter().any(|f|f.name==*target) {
                    format!("__self.{target}")
                } else if let Some((root,path))=target.split_once('.') {
                    if class.fields.iter().any(|f|f.name==root) {
                        format!("__self.{root}.{path}")
                    } else {target.clone()}
                } else {target.clone()};
                let source=match source {
                    ObjectSource::Variable(name) if class.fields.iter().any(|f|f.name==*name) =>
                        ObjectSource::Variable(format!("__self.{name}")),
                    ObjectSource::Variable(name) if name.split_once('.').is_some_and(|(root,_)|class.fields.iter().any(|f|f.name==root)) =>
                        ObjectSource::Variable(format!("__self.{name}")),
                    _=>source.clone(),
                };
                Stmt::SetObject(target,source)
            },
            Stmt::MemberAssign(root,path,value) if class.fields.iter().any(|f|f.name==*root) => {
                let mut fields=vec![root.clone()];
                fields.extend(path.iter().cloned());
                Stmt::MemberAssign("__self".into(),fields,class_method_expr(value,class))
            },
            Stmt::MemberAssign(root,path,value) =>
                Stmt::MemberAssign(root.clone(),path.clone(),class_method_expr(value,class)),
            Stmt::CallMethod(root,path,args) if class.fields.iter().any(|f|f.name==*root) => {
                let mut fields=vec![root.clone()];
                fields.extend(path.iter().cloned());
                Stmt::CallMethod("__self".into(),fields,args.iter().map(|arg|class_method_expr(arg,class)).collect())
            },
            Stmt::CallMethod(root,path,args) =>
                Stmt::CallMethod(root.clone(),path.clone(),args.iter().map(|arg|class_method_expr(arg,class)).collect()),
            Stmt::ParentCall(name,args)=>Stmt::ParentCall(name.clone(),args.iter().map(|arg|class_method_expr(arg,class)).collect()),
            Stmt::Print(value)=>Stmt::Print(class_method_expr(value,class)),
            Stmt::Raise{number,description}=>Stmt::Raise{
                number:class_method_expr(number,class),
                description:description.as_ref().map(|value|class_method_expr(value,class)),
            },
            Stmt::Call(name,args) if class.methods.iter().any(|method|method.procedure.name==*name) =>
                Stmt::CallMethod("__self".into(),vec![name.clone()],args.iter().map(|arg|class_method_expr(arg,class)).collect()),
            Stmt::Call(name,args)=>Stmt::Call(name.clone(),args.iter().map(|arg|class_method_expr(arg,class)).collect()),
            Stmt::If{branches,otherwise}=>Stmt::If{
                branches:branches.iter().map(|(line,condition,body)|
                    Ok((*line,class_method_expr(condition,class),class_method_body(body,class)?))
                ).collect::<Result<Vec<_>,String>>()?,
                otherwise:class_method_body(otherwise,class)?,
            },
            Stmt::While{condition,body}=>Stmt::While{
                condition:class_method_expr(condition,class),
                body:class_method_body(body,class)?,
            },
            Stmt::Do{before,after,after_line,body}=>Stmt::Do{
                before:before.as_ref().map(|(until,e)|(*until,class_method_expr(e,class))),
                after:after.as_ref().map(|(until,e)|(*until,class_method_expr(e,class))),
                after_line:*after_line,
                body:class_method_body(body,class)?,
            },
            Stmt::For{variable,start,end,step,body}=>Stmt::For{
                variable:variable.clone(),
                start:class_method_expr(start,class),
                end:class_method_expr(end,class),
                step:class_method_expr(step,class),
                body:class_method_body(body,class)?,
            },
            Stmt::Select{selector,cases,otherwise}=>Stmt::Select{
                selector:class_method_expr(selector,class),
                cases:cases.iter().map(|arm|Ok(CaseArm{
                    line:arm.line,
                    conditions:arm.conditions.iter().map(|condition|match condition{
                        CaseCondition::Equal(e)=>CaseCondition::Equal(class_method_expr(e,class)),
                        CaseCondition::Range(a,b)=>CaseCondition::Range(class_method_expr(a,class),class_method_expr(b,class)),
                        CaseCondition::Rel(op,e)=>CaseCondition::Rel(op.clone(),class_method_expr(e,class)),
                    }).collect(),
                    body:class_method_body(&arm.body,class)?,
                })).collect::<Result<Vec<_>,String>>()?,
                otherwise:class_method_body(otherwise,class)?,
            },
            Stmt::ExitLoop(kind)=>Stmt::ExitLoop(*kind),
            Stmt::Dim(..)|Stmt::DimObject(..)|Stmt::Exit=>stmt.clone(),
            _=>return Err(crate::debug::diagnostic("unsupported statement in Class method")),
        };
        rewritten.push((*line,stmt));
    }
    Ok(rewritten)
}

fn discover_static_names(body:&Block,static_locals:bool,names:&mut std::collections::HashSet<String>){
    for (_,stmt) in body{
        match stmt{
            Stmt::StaticObject(name,_)|Stmt::Static(name,..)|Stmt::StaticList(name,..)=>{names.insert(name.clone());}
            Stmt::DimObject(name,_)|Stmt::Dim(name,_)|Stmt::DimArray{name,..}|Stmt::DimList(name,_) if static_locals=>{names.insert(name.clone());}
            Stmt::If{branches,otherwise}=>{
                for (_,_,block) in branches{discover_static_names(block,static_locals,names);}
                discover_static_names(otherwise,static_locals,names);
            }
            Stmt::Select{cases,otherwise,..}=>{
                for arm in cases{discover_static_names(&arm.body,static_locals,names);}
                discover_static_names(otherwise,static_locals,names);
            }
            Stmt::ForAll{body,..}|Stmt::For{body,..}|Stmt::While{body,..}|Stmt::Do{body,..}=>discover_static_names(body,static_locals,names),
            _=>{}
        }
    }
}

// Persistent declarations have procedure scope even inside structured blocks.
// The reference transpiler discovers them across the entire procedure body.
fn collect_static_slots(body:&Block,static_locals:bool,scope:&mut Scope,bound_scope:&mut Scope,out:&mut String)->Result<(),String>{
    for (line,stmt) in body {
        if let Stmt::StaticObject(name,id)|Stmt::DimObject(name,id)=stmt{
            if scope.has_local(name)||bound_scope.has_local(name){
                return Err(crate::debug::diagnostic(format!("line {line}: duplicate variable {name}")));
            }
            if static_locals||matches!(stmt,Stmt::StaticObject(..)){
                scope.persistent_object(name,*id,"static",out);
            }else{
                bound_scope.hide_module(name);
                bound_scope.objects.insert(name.clone(),*id);
            }
            continue;
        }
        let declaration=match stmt {
            Stmt::Static(name,ty,bounds)=>Some((name,*ty,bounds.as_deref(),false)),
            Stmt::StaticList(name,ty)=>Some((name,*ty,None,true)),
            Stmt::Dim(name,ty) if static_locals=>Some((name,*ty,None,false)),
            Stmt::DimList(name,ty) if static_locals=>Some((name,*ty,None,true)),
            Stmt::DimArray{name,ty,bounds} if static_locals=>Some((name,*ty,Some(bounds.as_slice()),false)),
            _=>None,
        };
        if let Some((name,ty,bounds,list))=declaration{
            if scope.has_local(name)||bound_scope.has_local(name){
                return Err(crate::debug::diagnostic(format!("line {line}: duplicate static declaration {name}")));
            }
            let initial=if list{
                scope.insert_list(name,ty)?;
                format!("list_new(T::{ty:?})")
            }else if let Some(bounds)=bounds {
                let code=constant::array_bounds(bounds,&bound_scope.constants).map_err(|e|format!("line {line}: {e}"))?;
                scope.insert_array(name,ty)?;
                format!("array_new(T::{ty:?},{},{code})",bounds.is_empty())
            }else{
                scope.insert(name.clone(),ty);
                format!("default_value(T::{ty:?})")
            };
            writeln!(out,"std::thread_local! {{ static s_{name}: Slot = slot({initial}); }}").unwrap();
            writeln!(out,"set_source_line({line}); let v_{name}=s_{name}.with(Clone::clone);").unwrap();
            continue;
        }
        match stmt {
            Stmt::Const(name,ty,value)=>{
                declare_constant(bound_scope,name,*ty,value).map_err(|e|format!("line {line}: {e}"))?;
            }
            Stmt::Dim(name,ty)|Stmt::DimArray{name,ty,..}|Stmt::DimList(name,ty)=>{
                if bound_scope.insert(name.clone(),*ty).is_some(){
                    return Err(crate::debug::diagnostic(format!("line {line}: duplicate variable {name}")));
                }
            }
            Stmt::If{branches,otherwise}=>{
                for (_,_,block) in branches{collect_static_slots(block,static_locals,scope,&mut bound_scope.clone(),out)?;}
                collect_static_slots(otherwise,static_locals,scope,&mut bound_scope.clone(),out)?;
            }
            Stmt::Select{cases,otherwise,..}=>{
                for arm in cases{collect_static_slots(&arm.body,static_locals,scope,&mut bound_scope.clone(),out)?;}
                collect_static_slots(otherwise,static_locals,scope,&mut bound_scope.clone(),out)?;
            }
            Stmt::ForAll{variable,body,..}=>{
                let mut inner=bound_scope.clone();
                if inner.insert(variable.clone(),Ty::Variant).is_some(){
                    return Err(crate::debug::diagnostic(format!("line {line}: duplicate ForAll alias {variable}")));
                }
                collect_static_slots(body,static_locals,scope,&mut inner,out)?;
            }
            Stmt::For{body,..}|Stmt::While{body,..}|Stmt::Do{body,..}=>{
                collect_static_slots(body,static_locals,scope,&mut bound_scope.clone(),out)?;
            }
            _=>{}
        }
    }
    Ok(())
}

fn emit_block(body:&Block,p:&Procedure,scope:&mut Scope,procs:&Procs<'_>,loops:&[LoopKind])->Result<String,String> {
    let mut out=String::new();
    for (line,stmt) in body {
        let code=statement(stmt,*line,p,scope,procs,loops).map_err(|e|format!("line {line}: {e}"))?;
        writeln!(out,"set_source_line({line});\n{code}").unwrap();
    }
    Ok(out)
}
fn contains_comparison(e:&Expr)->bool {
    match e {
        Expr::Binary(op,a,b)=>matches!(op.as_str(),"="|"<>"|"<"|"<="|">"|">=")||contains_comparison(a)||contains_comparison(b),
        Expr::Unary(_,a)=>contains_comparison(a),
        _=>false,
    }
}
fn condition(e:&Expr,scope:&Scope,procs:&Procs<'_>,short:bool)->Result<String,String> {
    if short {
        if let Expr::Binary(op,a,b)=e {
            if matches!(op.as_str(),"and"|"or") {
                let symbol=if op=="and" {"&&"}else{"||"};
                return Ok(format!("({} {symbol} {})",condition(a,scope,procs,true)?,condition(b,scope,procs,true)?));
            }
        }
    }
    Ok(format!("condition_value(&{})",expr(e,scope,procs)?))
}
fn condition_at(e:&Expr,line:usize,scope:&Scope,procs:&Procs<'_>)->Result<String,String> {
    Ok(format!("{{set_source_line({line}); {}}}",condition(e,scope,procs,contains_comparison(e))?))
}
fn case_test(arm:&CaseArm,selector:&str,scope:&Scope,procs:&Procs<'_>)->Result<String,String>{
    let mut tests=Vec::new();
    for c in &arm.conditions{
        let test=match c{
            CaseCondition::Equal(e)=>format!("select_compare(&{selector},\"=\",{})",expr(e,scope,procs)?),
            CaseCondition::Range(a,b)=>format!("select_between(&{selector},{},{})",expr(a,scope,procs)?,expr(b,scope,procs)?),
            CaseCondition::Rel(op,e)=>format!("select_compare(&{selector},{op:?},{})",expr(e,scope,procs)?),
        };
        tests.push(test);
    }
    // Case conditions are considered in order; a match selects the arm once.
    Ok(tests.join(" || "))
}
fn emit_record_defaults(out:&mut String,scope:&Scope)->Result<(),String>{
    let mut initial_sizes=Vec::new();
    writeln!(out,"fn record_default(id:usize)->V{{match id{{").unwrap();
    for (id,record) in scope.records.iter().enumerate(){
        let mut fields=Vec::new();
        let mut size=0usize;
        for (name,ty,bounds) in &record.fields{
            if let Some(bounds)=bounds{
                let (code,total)=constant::array_bounds_with_size(bounds,&scope.constants)
                    .map_err(|e|format!("Type {}.{name}: {e}",record.name))?;
                size=size.checked_add(total).ok_or_else(||crate::debug::diagnostic("Type array allocation limit exceeded"))?;
                fields.push(format!("array_new(T::{ty:?},{},{code})",bounds.is_empty()));
            }else{
                fields.push(format!("default_value(T::{ty:?})"));
            }
        }
        initial_sizes.push(size);
        writeln!(out,"{id}=>V::Record({id},vec![{}]),",fields.join(",")).unwrap();
    }
    out.push_str("_=>script_error(13,\"unknown Type\"),}}\n");
    writeln!(out,"const RECORD_NAMES:&[&str]=&{:?};",scope.records.iter().map(|r|r.name.to_ascii_uppercase()).collect::<Vec<_>>()).unwrap();
    // Include fixed array elements in the eager-allocation budget across nested fields.
    fn total(id:usize,records:&[RecordDecl],own:&[usize],memo:&mut [Option<(usize,usize)>])->Result<(usize,usize),String>{
        if let Some(n)=memo[id]{return Ok(n);}
        let mut n=own[id];
        let mut slots=1usize;
        for (_,ty,bounds) in &records[id].fields{
            if let (Ty::Record(child),None)=(ty,bounds){
                let (child_arrays,child_slots)=total(*child,records,own,memo)?;
                n=n.checked_add(child_arrays).ok_or_else(||crate::debug::diagnostic("Type array allocation limit exceeded"))?;
                slots=slots.checked_add(child_slots).ok_or_else(||crate::debug::diagnostic("Type value size overflow"))?;
            }else{slots+=1;}
        }
        if n>1_048_576{return Err(crate::debug::diagnostic("Type array allocation limit exceeded"));}
        memo[id]=Some((n,slots));
        Ok((n,slots))
    }
    let mut memo=vec![None;scope.records.len()];
    let mut weights=Vec::new();
    for id in 0..scope.records.len(){
        let (arrays,slots)=total(id,&scope.records,&initial_sizes,&mut memo)?;
        weights.push(arrays+slots);
    }
    writeln!(out,"const RECORD_DEFAULT_WEIGHTS:&[usize]=&{weights:?};").unwrap();
    Ok(())
}
fn bounds_code(bounds:&[(Expr,Expr)],scope:&Scope,procs:&Procs<'_>)->Result<String,String>{
    let values=bounds.iter().map(|(a,b)|Ok(format!("({},{})",expr(a,scope,procs)?,expr(b,scope,procs)?))).collect::<Result<Vec<_>,String>>()?;
    Ok(format!("vec![{}]",values.join(",")))
}
fn list_key_code(indices:&[Expr],scope:&Scope,procs:&Procs<'_>)->Result<String,String>{
    if indices.len()!=1{return Err(crate::debug::diagnostic("list indexing requires exactly one tag"));}
    expr(&indices[0],scope,procs)
}
fn indices_code(indices:&[Expr],scope:&Scope,procs:&Procs<'_>)->Result<String,String>{
    if indices.is_empty()||indices.len()>8{return Err(crate::debug::diagnostic("arrays require one to eight subscripts"));}
    let values=indices.iter().map(|e|expr(e,scope,procs)).collect::<Result<Vec<_>,_>>()?;
    Ok(format!("vec![{}]",values.join(",")))
}
fn declare_constant(scope:&mut Scope,name:&str,ty:Option<Ty>,value:&Expr)->Result<(),String>{
    if scope.has_local(name){return Err(crate::debug::diagnostic(format!("duplicate declaration {name}")));}
    scope.hide_module(name);
    let value=constant::evaluate(value,ty,&scope.constants)?;
    scope.constants.insert(name.to_owned(),value);
    Ok(())
}
fn statement(stmt: &Stmt, line: usize, p: &Procedure, scope: &mut Scope, procs: &Procs<'_>, loops: &[LoopKind]) -> Result<String, String> {
    Ok(match stmt {
        Stmt::StaticObject(..)|Stmt::Static(..)|Stmt::StaticList(..)=>String::new(),
        Stmt::Const(n,ty,value)=>{declare_constant(scope,n,*ty,value)?;String::new()}
        Stmt::DimList(name,ty)=>{
            if p.static_locals{return Ok(String::new());}
            scope.insert_list(name,*ty)?;
            format!("let v_{name}=slot(list_new(T::{ty:?}));")
        }
        Stmt::DimObject(n,id)=>{
            if p.static_locals{return Ok(String::new());}
            if scope.has_local(n){return Err(crate::debug::diagnostic(format!("duplicate variable {n}")));}
            scope.hide_module(n);
            scope.objects.insert(n.clone(),*id);
            format!("let mut obj_{n}:Option<Rc<Vec<Slot>>>=None;")
        }
        Stmt::SetObject(n,source)=>{
            if let Some((root,path))=n.split_once('.') {
                let mut parts=path.split('.').map(str::to_owned).collect::<Vec<_>>();
                if let Some(property)=parts.pop(){
                    let receiver_path=if parts.is_empty(){root.to_owned()}else{format!("{root}.{}",parts.join("."))};
                    if scope.objects.contains_key(root){
                        let (class,receiver)=scope.reference_path(&receiver_path)?;
                        match scope.class_property(class,&property,ClassPropertyKind::Set){
                            Ok((owner,method))=>{
                                let param=method.procedure.params.first().ok_or_else(||crate::debug::diagnostic("Property Set requires a Class reference parameter"))?;
                                let Some(expected)=param.class_id else{return Err(crate::debug::diagnostic("Property Set requires a Class reference parameter"));};
                                let value=match source{
                                    ObjectSource::Nothing=>"None".to_owned(),
                                    ObjectSource::Variable(other)=>{let (actual,value)=scope.reference_path(other)?;if !scope.class_assignable(expected,actual){return Err(crate::debug::diagnostic("incompatible Class assignment"));}value},
                                    ObjectSource::New(name)=>{let actual=scope.classes.iter().position(|class|&class.name==name).filter(|&actual|scope.class_assignable(expected,actual)).ok_or_else(||crate::debug::diagnostic("incompatible Class assignment"))?;if scope.classes[actual].abstract_class{return Err(crate::debug::diagnostic("cannot instantiate an Abstract Class"));}let fields=scope.class_layout(actual).into_iter().map(|field|match &field.ty{ClassFieldType::Value(ty)=>format!("slot(default_value(T::{ty:?}))"),ClassFieldType::Reference(_)=>"slot(V::Empty)".to_owned()}).collect::<Vec<_>>();format!("{{let object=object_new_typed({actual},vec![{}]); construct_class_{actual}(Some(object.clone())); Some(object)}}",fields.join(","))}
                                };
                                return Ok(format!("{}(Some(object_required({receiver})),{value});",class_property_fn(owner,method,ClassPropertyKind::Set)));
                            }
                            Err(error) if error.contains("private Class method")||error.contains("protected Class method")=>return Err(error),
                            Err(_)=>{}
                        }
                    }
                }
            }
            let (id,_)=scope.reference_path(n)?;
            let value=match source{
                ObjectSource::Nothing=>"None".to_owned(),
                ObjectSource::Variable(other)=>{
                    let (source_id,value)=scope.reference_path(other)?;
                    if !scope.class_assignable(id,source_id){return Err(crate::debug::diagnostic("incompatible Class assignment"));}
                    value
                }
                ObjectSource::New(name)=>{
                    let actual=scope.classes.iter().position(|class|&class.name==name).filter(|&actual|scope.class_assignable(id,actual)).ok_or_else(||crate::debug::diagnostic("incompatible Class assignment"))?;
                    if scope.classes[actual].abstract_class{return Err(crate::debug::diagnostic("cannot instantiate an Abstract Class"));}
                    let fields=scope.class_layout(actual).into_iter().map(|field|match &field.ty{
                        ClassFieldType::Value(ty)=>format!("slot(default_value(T::{ty:?}))"),
                        ClassFieldType::Reference(_)=>"slot(V::Empty)".to_owned(),
                    }).collect::<Vec<_>>();
                    format!("{{let object=object_new_typed({actual},vec![{}]); construct_class_{actual}(Some(object.clone())); Some(object)}}",fields.join(","))
                }
            };
            if let Some((parent,field))=n.rsplit_once('.'){
                let (class,parent)=scope.reference_path(parent)?;
                let (index,_)=scope.class_field(class,field)?;
                format!("object_set_child({parent},{index},{value});")
            }else if let Some(key)=scope.persistent.get(n){format!("{key}.set({value});")}else{format!("{}={value};",scope.object_place(n))}
        }
        Stmt::DeleteObject(name)=>{
            let (declared,object)=scope.reference_path(name)?;
            let mut generated=format!("let __delete_result=catch_script(|| {{ if let Some(object)={object} {{ match object_class(&object) {{");
            for actual in 0..scope.classes.len(){
                if scope.class_assignable(declared,actual){writeln!(generated,"{actual} => delete_class_{actual}(Some(object.clone())),").unwrap();}
            }
            generated.push_str("_=>unreachable!(\"invalid deleted Class receiver\"), } } });");
            if let Some((parent,field))=name.rsplit_once('.'){
                let (parent_id,parent_object)=scope.reference_path(parent)?;
                let (index,ty)=scope.class_field(parent_id,field)?;
                if !matches!(ty,ClassFieldType::Reference(_)){return Err(crate::debug::diagnostic("Delete requires a Class reference"));}
                writeln!(generated,"object_set_child({parent_object},{index},None);").unwrap();
            }else if let Some(key)=scope.persistent.get(name){writeln!(generated,"{key}.set(None);").unwrap();}
            else{writeln!(generated,"{}=None;",scope.object_place(name)).unwrap();}
            generated.push_str("if let Err(error)=__delete_result { std::panic::resume_unwind(Box::new(error)); }");
            generated
        }
        Stmt::Dim(n, ty) => {
            if p.static_locals{return Ok(String::new());}
            if scope.insert(n.clone(), *ty).is_some() { return Err(crate::debug::diagnostic(format!("duplicate variable {n}"))); }
            format!("let v_{n} = slot(default_value(T::{ty:?}));")
        }
        Stmt::DimArray{name,ty,bounds}=>{
            if p.static_locals{return Ok(String::new());}
            let code=bounds_code(bounds,scope,procs)?;
            scope.insert_array(name,*ty)?;
            format!("let v_{name}=slot(array_new(T::{ty:?},{},{code}));",bounds.is_empty())
        }
        Stmt::ReDim{name,ty,bounds,preserve}=>{
            let element=scope.array_type(name).ok_or_else(||crate::debug::diagnostic(format!("ReDim requires a declared array: {name}")))?;
            if ty.is_some_and(|t|t!=element){return Err(crate::debug::diagnostic("ReDim cannot change the element type"));}
            format!("array_resize(get(&v_{name}),{preserve},{});",bounds_code(bounds,scope,procs)?)
        }
        Stmt::ArrayAssign{name,indices,value}=>{
            if let Some(ty)=scope.list_type(name){
                let key=list_key_code(indices,scope,procs)?;
                check_record_assignment(ty,value,scope,procs)?;
                if ty!=Ty::Variant&&matches!(value,Expr::Null){return Err(crate::debug::diagnostic("Null requires a Variant target"));}
                let value=if ty==Ty::Currency{currency_expr(value,scope,procs)?}else{expr_mode(value,scope,procs,ty==Ty::Variant)?};
                return Ok(format!("list_set(get(&v_{name}),{key},{value});"));
            }
            if !scope.is_indexable(name){return Err(crate::debug::diagnostic(format!("not an array: {name}")));}
            if let Some(ty)=scope.array_type(name){check_record_assignment(ty,value,scope,procs)?;}
            let value=if scope.array_type(name)==Some(Ty::Currency){currency_expr(value,scope,procs)?}else{expr_mode(value,scope,procs,scope.get(name)==Some(&Ty::Variant))?};
            format!("array_set(get(&v_{name}),{}, {value});",indices_code(indices,scope,procs)?)
        }
        Stmt::EraseElement(name,indices)=>{
            if scope.list_type(name).is_none(){return Err(crate::debug::diagnostic("indexed Erase requires a declared list"));}
            format!("list_erase(get(&v_{name}),{});",list_key_code(indices,scope,procs)?)
        }
        Stmt::Erase(name)=>{
            if scope.list_type(name).is_some(){return Ok(format!("list_clear(get(&v_{name}));"));}
            if !scope.is_indexable(name){return Err(crate::debug::diagnostic(format!("Erase requires an array: {name}")));}
            format!("array_erase(get(&v_{name}));")
        }
        Stmt::IndexedMemberReDim{target,ty,bounds,preserve}=>{
            let (slot,element,array)=indexed_member_slot(target,scope,procs)?;
            if !array{return Err(crate::debug::diagnostic("expected array Type field"));}
            if ty.is_some_and(|t|t!=element){return Err(crate::debug::diagnostic("ReDim cannot change the element type"));}
            format!("array_resize(get(&{slot}),{preserve},{});",bounds_code(bounds,scope,procs)?)
        }
        Stmt::IndexedMemberErase(target)=>{
            let (slot,_,array)=indexed_member_slot(target,scope,procs)?;
            if !array{return Err(crate::debug::diagnostic("expected array Type field"));}
            format!("array_erase(get(&{slot}));")
        }
        Stmt::IndexedMemberAssign(target,e)=>{
            let (slot,ty,array)=indexed_member_slot(target,scope,procs)?;
            if array{return Err(crate::debug::diagnostic("whole-array field assignment is not supported"));}
            check_record_assignment(ty,e,scope,procs)?;
            if ty!=Ty::Variant&&matches!(e,Expr::Null){return Err(crate::debug::diagnostic("Null requires a Variant target"));}
            let value=if ty==Ty::Currency{currency_expr(e,scope,procs)?}else{expr_mode(e,scope,procs,ty==Ty::Variant)?};
            format!("put(&{slot},T::{ty:?},{value});")
        }
        Stmt::MemberArrayAssign(name,path,subscripts,e)=>{
            if scope.objects.contains_key(name)&&!path.is_empty(){
                let property=path.last().unwrap();
                let receiver_path=if path.len()==1{name.clone()}else{format!("{name}.{}",path[..path.len()-1].join("."))};
                let (class,receiver)=scope.reference_path(&receiver_path)?;
                match scope.class_property(class,property,ClassPropertyKind::Let){
                    Ok((owner,method))=>{
                        let index_count=method.procedure.params.len().saturating_sub(1);
                        if index_count!=subscripts.len(){return Err(crate::debug::diagnostic(format!("wrong argument count for Property Let {property}")));}
                        let mut args=format!("Some(object_required({receiver}))");
                        for (param,arg) in method.procedure.params[..index_count].iter().zip(subscripts){
                            check_record_assignment(param.ty,arg,scope,procs)?;
                            if param.ty!=Ty::Variant&&matches!(arg,Expr::Null){return Err(crate::debug::diagnostic("Null requires a Variant Property Let argument"));}
                            let code=if param.ty==Ty::Currency{currency_expr(arg,scope,procs)?}else{expr_mode(arg,scope,procs,param.ty==Ty::Variant)?};
                            args.push_str(&format!(",slot(assign_value(T::{:?},{code}))",param.ty));
                        }
                        let value_param=method.procedure.params.last().ok_or_else(||crate::debug::diagnostic("Property Let requires a value parameter"))?;
                        check_record_assignment(value_param.ty,e,scope,procs)?;
                        if value_param.ty!=Ty::Variant&&matches!(e,Expr::Null){return Err(crate::debug::diagnostic("Null requires a Variant Property Let target"));}
                        let code=if value_param.ty==Ty::Currency{currency_expr(e,scope,procs)?}else{expr_mode(e,scope,procs,value_param.ty==Ty::Variant)?};
                        args.push_str(&format!(",slot(assign_value(T::{:?},{code}))",value_param.ty));
                        return Ok(format!("{}({args});",class_property_fn(owner,method,ClassPropertyKind::Let)));
                    }
                    Err(error) if error.contains("private Class method")||error.contains("protected Class method")=>return Err(error),
                    Err(_)=>{}
                }
            }
            let (indices,ty)=scope.array_member(name,path)?;
            check_record_assignment(ty,e,scope,procs)?;
            if ty!=Ty::Variant&&matches!(e,Expr::Null){return Err(crate::debug::diagnostic("Null requires a Variant target"));}
            let value=if ty==Ty::Currency{currency_expr(e,scope,procs)?}else{expr_mode(e,scope,procs,ty==Ty::Variant)?};
            format!("array_set(get(&record_field(&v_{name},&{indices:?})),{}, {value});",indices_code(subscripts,scope,procs)?)
        }
        Stmt::MemberReDim{name,path,ty,bounds,preserve}=>{
            let (indices,element)=scope.array_member(name,path)?;
            if ty.is_some_and(|t|t!=element){return Err(crate::debug::diagnostic("ReDim cannot change the element type"));}
            format!("array_resize(get(&record_field(&v_{name},&{indices:?})),{preserve},{});",bounds_code(bounds,scope,procs)?)
        }
        Stmt::MemberErase(name,path)=>{
            let (indices,_)=scope.array_member(name,path)?;
            format!("array_erase(get(&record_field(&v_{name},&{indices:?})));")
        }
        Stmt::MemberAssign(name,field,e)=>{
            if let Some(code)=class_property_write(name,field,e,scope,procs)?{return Ok(code);}
            let (indices,ty,array)=scope.member(name,field)?;
            if array{return Err(crate::debug::diagnostic("whole-array field assignment is not supported; assign the containing Type or an indexed element"));}
            check_record_assignment(ty,e,scope,procs)?;
            if ty!=Ty::Variant&&matches!(e,Expr::Null){return Err(crate::debug::diagnostic("Null requires a Variant target"));}
            let value=if ty==Ty::Currency{currency_expr(e,scope,procs)?}else{expr_mode(e,scope,procs,ty==Ty::Variant)?};
            format!("put(&{},T::{ty:?},{value});",scope.field_slot(name,&indices))
        }
        Stmt::Assign(n, e) => {
            if let Some(ty)=scope.list_type(n){
                if let Expr::Var(source)=e{
                    if scope.list_type(source)==Some(ty){
                        return Ok(format!("put(&v_{n},T::Variant,get(&v_{source}));"));
                    }
                }
                return Err(crate::debug::diagnostic("whole-list assignment requires a declared list of the same element type"));
            }
            if let Some(ty)=scope.array_type(n){
                // Array values may come from a variable or a Variant-returning call.
                if !matches!(e,Expr::Var(_)|Expr::Call(..)|Expr::Member(..)|Expr::IndexedMember(..)){return Err(crate::debug::diagnostic("whole-array assignment requires an array value"));}
                if let Expr::IndexedMember(..)=e{
                    let (_,element,array)=indexed_member_slot(e,scope,procs)?;
                    if !array||element!=ty{return Err(crate::debug::diagnostic("array element type mismatch"));}
                }
                if let Expr::Member(name,path)=e{
                    if scope.array_member(name,path)?.1!=ty{return Err(crate::debug::diagnostic("array element type mismatch"));}
                }
                if let Expr::Var(source)=e {
                    if !scope.is_indexable(source){return Err(crate::debug::diagnostic("whole-array assignment requires an array value"));}
                    if scope.array_type(source).is_some_and(|t|t!=ty){return Err(crate::debug::diagnostic("array element type mismatch"));}
                }
                return Ok(format!("put(&v_{n},T::Variant,array_checked({},T::{ty:?}));",expr(e,scope,procs)?));
            }
            let ty = scope.get(n).ok_or_else(||crate::debug::diagnostic(format!("undeclared variable {n}")))?;
            check_record_assignment(*ty,e,scope,procs)?;
            if *ty != Ty::Variant && matches!(e,Expr::Null) { return Err(crate::debug::diagnostic("Null requires a Variant target")); }
            format!("put(&v_{n}, T::{ty:?}, {});", if *ty==Ty::Currency { currency_expr(e,scope,procs)? } else {expr_mode(e, scope, procs, *ty==Ty::Variant)?})
        }
        Stmt::Print(e) => format!("println!(\"{{}}\", text(&{}));", expr(e, scope, procs)?),
        Stmt::Call(n, args) => format!("let _ = {};", call(n, args, scope, procs, false)?),
        Stmt::ParentCall(name,args) => {
            let Some(class_id)=scope.method_class else{return Err(crate::debug::diagnostic("Parent calls are only valid inside Class methods"));};
            let Some(parent)=scope.classes[class_id].base else{return Err(crate::debug::diagnostic("Parent call requires a base Class"));};
            if name=="delete"{return Err(crate::debug::diagnostic("Parent.Delete is invoked automatically"));}
            let (owner,method)=scope.class_method(parent,name)?;
            if method.dispatch==ClassDispatch::Abstract{return Err(crate::debug::diagnostic("cannot call Abstract Parent method"));}
            if args.len()!=method.procedure.params.len(){return Err(crate::debug::diagnostic(format!("wrong argument count for Parent.{name}")));}
            let generated=method.procedure.params.iter().zip(args).map(|(param,arg)|{
                if let Some(id)=param.class_id{return Ok(format!(", {}",scope.class_byval_argument(id,arg)?));}
                check_record_assignment(param.ty,arg,scope,procs)?;
                let slot=if param.by_ref {match arg {
                    Expr::Var(var) if scope.constants.contains_key(var)=>format!("slot(assign_value(T::{:?}, {}))",param.ty,expr(arg,scope,procs)?),
                    Expr::Var(var) if scope.get(var)==Some(&param.ty)=>format!("v_{var}.clone()"),
                    Expr::Var(var)=>return Err(crate::debug::diagnostic(format!("ByRef type mismatch for {var}"))),
                    Expr::Member(root,path)=>{
                        let (indices,ty,array)=scope.member(root,path)?;
                        if array||ty!=param.ty{return Err(crate::debug::diagnostic("ByRef Class field type mismatch"));}
                        scope.field_slot(root,&indices)
                    },
                    _=>format!("slot(assign_value(T::{:?}, {}))",param.ty,expr(arg,scope,procs)?),
                }}else{format!("slot(assign_value(T::{:?},copy_value({})))",param.ty,expr(arg,scope,procs)?)};
                Ok(format!(", {slot}"))
            }).collect::<Result<String,String>>()?;
            format!("class_{owner}_{name}(obj___self.clone(){generated});")
        },
        Stmt::CallMethod(root,path,args) => {
            let (mut class,_) = scope.reference_path(root)?;
            for field in &path[..path.len()-1] {
                let (_,ty)=scope.class_field(class,field)?;
                let ClassFieldType::Reference(next)=ty else {return Err(crate::debug::diagnostic("method receiver requires a Class reference"));};
                class=*next;
            }
            let name=path.last().unwrap();
            if matches!(name.as_str(),"new"|"delete") {return Err(crate::debug::diagnostic("Class lifecycle methods cannot be called directly"));}
            let (owner,method)=scope.class_method(class,name)?;
            if method.property_get{return Err(crate::debug::diagnostic("Property Get must be read as a value"));}
            if args.len()!=method.procedure.params.len() {return Err(crate::debug::diagnostic(format!("wrong argument count for {name}")));}
            let mut method_args=Vec::new();
            for (param,arg) in method.procedure.params.iter().zip(args) {
                if let Some(id) = param.class_id {
                    method_args.push(scope.class_byval_argument(id, arg)?);
                    continue;
                }
                check_record_assignment(param.ty,arg,scope,procs)?;
                if param.by_ref {
                    let slot=match arg {
                        Expr::Var(name) if scope.constants.contains_key(name) =>
                            format!("slot(assign_value(T::{:?}, {}))",param.ty,expr(arg,scope,procs)?),
                        Expr::Var(name) => {
                            if scope.get(name)!=Some(&param.ty) || scope.array_type(name).is_some() || scope.list_type(name).is_some() {
                                return Err(crate::debug::diagnostic(format!("ByRef type mismatch for {name}")));
                            }
                            format!("v_{name}.clone()")
                        },
                        Expr::Member(root,path) => {
                            let (indices,ty,array)=scope.member(root,path)?;
                            if array || ty!=param.ty {return Err(crate::debug::diagnostic("ByRef Class field type mismatch"));}
                            scope.field_slot(root,&indices)
                        },
                        _ => format!("slot(assign_value(T::{:?}, {}))",param.ty,expr(arg,scope,procs)?),
                    };
                    method_args.push(slot);
                } else {
                    method_args.push(format!("slot(assign_value(T::{:?},copy_value({})))",param.ty,expr(arg,scope,procs)?));
                }
            }
            let receiver_path=if path.len()==1 {root.clone()} else {format!("{}.{}",root,path[..path.len()-1].join("."))};
            let (_,receiver)=scope.reference_path(&receiver_path)?;
            let prefix=if method.dispatch==ClassDispatch::Static{"class"}else{"dispatch"};
            format!("{prefix}_{owner}_{name}(Some(object_required({receiver})){});",method_args.iter().map(|arg|format!(", {arg}")).collect::<String>())
        },
        Stmt::If{branches,otherwise} => {
            let mut code=String::new();
            for (i,(line,cond,body)) in branches.iter().enumerate() {
                let test=condition_at(cond,*line,scope,procs).map_err(|e|format!("condition at line {line}: {e}"))?;
                let branch=emit_block(body,p,&mut scope.clone(),procs,loops)?;
                let prefix=if i==0 {"if"}else{"else if"};
                writeln!(code,"{prefix} {test} {{\n{branch}}}").unwrap();
            }
            if !otherwise.is_empty() {
                let branch=emit_block(otherwise,p,&mut scope.clone(),procs,loops)?;
                writeln!(code,"else {{\n{branch}}}").unwrap();
            }
            code
        }
        Stmt::Select{selector,cases,otherwise}=>{
            let value=expr(selector,scope,procs)?;
            let mut code=format!("{{let __selector={value};\n");
            for (i,arm) in cases.iter().enumerate(){
                let test=case_test(arm,"__selector",scope,procs).map_err(|e|format!("case at line {}: {e}",arm.line))?;
                let branch=emit_block(&arm.body,p,&mut scope.clone(),procs,loops)?;
                let prefix=if i==0{"if"}else{"else if"};
                writeln!(code,"{prefix} {{set_source_line({}); {test}}} {{\n{branch}}}",arm.line).unwrap();
            }
            if !otherwise.is_empty(){
                let branch=emit_block(otherwise,p,&mut scope.clone(),procs,loops)?;
                if cases.is_empty(){code.push_str(&branch);}else{writeln!(code,"else {{\n{branch}}}").unwrap();}
            }
            code.push('}');
            code
        }
        Stmt::ForAll{variable,collection,body}=>{
            if let Some((name,ty))=scope.list_collection(collection){
                let depth=loops.len();
                let mut inner=scope.clone();
                if inner.insert(variable.clone(),ty).is_some(){return Err(crate::debug::diagnostic(format!("duplicate ForAll alias {variable}")));}
                inner.list_aliases.insert(variable.clone());
                let mut nested=loops.to_vec();nested.push(LoopKind::ForAll);
                let code=emit_block(body,p,&mut inner,procs,&nested)?;
                return Ok(format!("{{let __list=get(&v_{name});\n'loop_{depth}: for __tag in list_tags(&__list) {{\nset_source_line({line});\nif !list_has_key(&__list,&__tag){{continue;}}\nlet v_{variable}=Slot::ListElement(__list.clone(),__tag);\n{code}}}}}"));
            }
            let value=expr(collection,scope,procs)?;
            let depth=loops.len();
            let mut inner=scope.clone();
            let ty=scope.record_array_type(collection).unwrap_or(Ty::Variant);
            if inner.insert(variable.clone(),ty).is_some(){return Err(crate::debug::diagnostic(format!("duplicate ForAll alias {variable}")));}
            let mut nested=loops.to_vec();nested.push(LoopKind::ForAll);
            let code=emit_block(body,p,&mut inner,procs,&nested)?;
            let snapshot=if matches!(ty,Ty::Record(_)){format!("record_array_snapshot({value},T::{ty:?})")}else{format!("array_snapshot({value})")};
            format!("'loop_{depth}: for __item in {snapshot}.into_iter() {{\nset_source_line({line});\nlet v_{variable}=slot(__item);\n{code}}}")
        }
        Stmt::For{variable,start,end,step,body} => {
            if scope.array_type(variable).is_some()||scope.list_type(variable).is_some(){return Err(crate::debug::diagnostic("For requires a scalar variable"));}
            let ty=scope.get(variable).ok_or_else(||crate::debug::diagnostic(format!("undeclared For variable {variable}")))?;
            if !matches!(ty,Ty::Byte|Ty::Integer|Ty::Long|Ty::Single|Ty::Double|Ty::Currency|Ty::Variant) {
                return Err(crate::debug::diagnostic("For requires a numeric or Variant variable"));
            }
            let start=expr(start,scope,procs)?;
            let end=expr(end,scope,procs)?;
            let step=expr(step,scope,procs)?;
            let depth=loops.len();
            let mut nested=loops.to_vec();nested.push(LoopKind::For);
            let code=emit_block(body,p,&mut scope.clone(),procs,&nested)?;
            format!("'loop_{depth}: for __value in for_range({start},{end},{step}) {{\nset_source_line({line});\nput(&v_{variable},T::{ty:?},V::Long(__value));\n{code}}}")
        }
        Stmt::While{condition:cond,body} => {
            let test=condition_at(cond,line,scope,procs)?;
            let depth=loops.len();
            let mut nested=loops.to_vec();nested.push(LoopKind::While);
            let code=emit_block(body,p,&mut scope.clone(),procs,&nested)?;
            format!("'loop_{depth}: while {test} {{\n{code}}}")
        }
        Stmt::Do{before,after,after_line,body} => {
            let depth=loops.len();
            let mut nested=loops.to_vec();nested.push(LoopKind::Do);
            let code=emit_block(body,p,&mut scope.clone(),procs,&nested)?;
            let test=|c:&Option<(bool,Expr)>,site:usize|->Result<String,String>{
                if let Some((until,e))=c {
                    let test=condition_at(e,site,scope,procs)?;
                    let stop=if *until {test}else{format!("!({test})")};
                    Ok(format!("if {stop} {{break 'loop_{depth};}}\n"))
                }else{Ok(String::new())}
            };
            format!("'loop_{depth}: loop {{\n{}{code}{}}}",test(before,line)?,test(after,*after_line)?)
        }
        Stmt::ExitLoop(kind) => {
            let depth=loops.iter().rposition(|k|k==kind).ok_or_else(||crate::debug::diagnostic(format!("Exit {kind:?} requires an enclosing matching loop")))?;
            format!("break 'loop_{depth};")
        }
        Stmt::Label(_)|Stmt::GoTo(_)|Stmt::GoSub(_)|Stmt::Return|Stmt::OnError{..}|Stmt::OnErrorResumeNext|Stmt::Resume(_) => return Err(crate::debug::diagnostic("jump requires control-flow lowering")),
        Stmt::Raise{number,description}=>{
            let number=expr(number,scope,procs)?;
            let description=match description {Some(e)=>format!("Some({})",expr(e,scope,procs)?),None=>"None".into()};
            format!("raise_error({number},{description});")
        }
        Stmt::Exit => if p.returns.is_some() { format!("return get(&v_{});", p.name) } else { "return;".into() },
    })
}
fn expr(e: &Expr, scope: &Scope, procs: &Procs<'_>) -> Result<String, String> {
    expr_mode(e,scope,procs,false)
}
// Resolve an indexed Type member to an existing live field or array-element slot.
fn indexed_member_slot(e:&Expr,scope:&Scope,procs:&Procs<'_>)->Result<(String,Ty,bool),String>{
    let Expr::IndexedMember(name,root,path,terminal)=e else{return Err(crate::debug::diagnostic("expected indexed Type member"));};
    let (indices,ty,array)=scope.indexed_member(name,path,terminal.is_some())?;
    let root_slot=if let Some(root_ty)=scope.list_type(name){
        let key=list_key_code(root,scope,procs)?;
        format!("list_element_slot(get(&v_{name}),{key},T::{root_ty:?})")
    }else if let Some(root_ty)=scope.array_type(name){
        format!("element_slot(get(&v_{name}),{},T::{root_ty:?})",indices_code(root,scope,procs)?)
    }else{return Err(crate::debug::diagnostic("indexed Type members require a declared Type collection"));};
    let field=format!("record_field(&{root_slot},&{indices:?})");
    let slot=if let Some(subscripts)=terminal{
        format!("element_slot(get(&{field}),{},T::{ty:?})",indices_code(subscripts,scope,procs)?)
    }else{field};
    Ok((slot,ty,array))
}
fn check_record_assignment(target:Ty,e:&Expr,scope:&Scope,procs:&Procs<'_>)->Result<(),String>{
    let source=match e{
        Expr::Var(name) if scope.list_type(name).is_some()||scope.array_type(name).is_some()=>None,
        Expr::Var(name)=>scope.get(name).copied(),
        Expr::Member(name,field)=>if let Some((_,ty))=class_property_read(name,field,scope)?{Some(ty)}else{let (_,ty,array)=scope.member(name,field)?;if array{None}else{Some(ty)}},
        Expr::MemberIndex(name,field,args)=>if let Some((_,ty))=class_property_call(name,field,args,scope,procs)?{Some(ty)}else{Some(scope.array_member(name,field)?.1)},
        Expr::IndexedMember(name,_,path,terminal)=>{
            let (_,ty,array)=scope.indexed_member(name,path,terminal.is_some())?;
            if array{None}else{Some(ty)}
        },
        Expr::Call(name,_) if scope.list_type(name).is_some()=>scope.list_type(name),
        Expr::Call(name,_) if scope.array_type(name).is_some()=>scope.array_type(name),
        Expr::Call(name,_)=>procs.get(name.as_str()).and_then(|p|p.returns),
        _=>None,
    };
    if matches!((target,source),(Ty::Variant,Some(Ty::Record(_)))|(Ty::Record(_),Some(Ty::Variant))){
        return Err(crate::debug::diagnostic("Type assignment requires matching declared types: direct conversion between Type and Variant is unsupported"));
    }
    if (matches!(target,Ty::Record(_))||matches!(source,Some(Ty::Record(_))))&&source!=Some(target){
        return Err(crate::debug::diagnostic("Type assignment requires matching declared types"));
    }
    Ok(())
}
fn class_property_read(name:&str,path:&[String],scope:&Scope)->Result<Option<(String,Ty)>,String>{
    if !scope.objects.contains_key(name)||path.is_empty(){return Ok(None);}
    let property=path.last().unwrap();
    let receiver_path=if path.len()==1{name.to_owned()}else{format!("{name}.{}",path[..path.len()-1].join("."))};
    let (class,receiver)=scope.reference_path(&receiver_path)?;
    let (owner,method)=match scope.class_property(class,property,ClassPropertyKind::Get){
        Ok(member)=>(member.0,member.1),
        Err(error) if error.contains("private Class method")||error.contains("protected Class method")=>return Err(error),
        Err(_)=>return Ok(None),
    };
    if !method.procedure.params.is_empty(){return Err(crate::debug::diagnostic("Property Get requires arguments"));}
    let ty=method.procedure.returns.ok_or_else(||crate::debug::diagnostic("Property Get requires a return type"))?;
    Ok(Some((format!("{}(Some(object_required({receiver})))",class_property_fn(owner,method,ClassPropertyKind::Get)),ty)))
}
fn class_property_call(name:&str,path:&[String],args:&[Expr],scope:&Scope,procs:&Procs<'_>)->Result<Option<(String,Ty)>,String>{
    if !scope.objects.contains_key(name)||path.is_empty(){return Ok(None);}
    let property=path.last().unwrap();
    let receiver_path=if path.len()==1{name.to_owned()}else{format!("{name}.{}",path[..path.len()-1].join("."))};
    let (class,receiver)=scope.reference_path(&receiver_path)?;
    let (owner,method)=match scope.class_property(class,property,ClassPropertyKind::Get){
        Ok(member)=>(member.0,member.1),
        Err(error) if error.contains("private Class method")||error.contains("protected Class method")=>return Err(error),
        Err(_)=>return Ok(None),
    };
    if method.procedure.params.len()!=args.len(){return Err(crate::debug::diagnostic(format!("wrong argument count for Property Get {property}")));}
    let mut generated=format!("{}(Some(object_required({receiver}))",class_property_fn(owner,method,ClassPropertyKind::Get));
    for (param,arg) in method.procedure.params.iter().zip(args){
        check_record_assignment(param.ty,arg,scope,procs)?;
        if param.ty!=Ty::Variant&&matches!(arg,Expr::Null){return Err(crate::debug::diagnostic("Null requires a Variant Property Get argument"));}
        let value=if param.ty==Ty::Currency{currency_expr(arg,scope,procs)?}else{expr_mode(arg,scope,procs,param.ty==Ty::Variant)?};
        generated.push_str(&format!(",slot(assign_value(T::{:?},{value}))",param.ty));
    }
    generated.push(')');
    let ty=method.procedure.returns.ok_or_else(||crate::debug::diagnostic("Property Get requires a return type"))?;
    Ok(Some((generated,ty)))
}
fn class_property_write(name:&str,path:&[String],value:&Expr,scope:&Scope,procs:&Procs<'_>)->Result<Option<String>,String>{
    if !scope.objects.contains_key(name)||path.is_empty(){return Ok(None);}
    let property=path.last().unwrap();
    let receiver_path=if path.len()==1{name.to_owned()}else{format!("{name}.{}",path[..path.len()-1].join("."))};
    let (class,receiver)=scope.reference_path(&receiver_path)?;
    let (owner,method)=match scope.class_property(class,property,ClassPropertyKind::Let){
        Ok(member)=>(member.0,member.1),
        Err(error) if error.contains("private Class method")||error.contains("protected Class method")=>return Err(error),
        Err(_)=>return if scope.class_property(class,property,ClassPropertyKind::Get).is_ok(){Err(crate::debug::diagnostic("Property Get is read-only"))}else{Ok(None)},
    };
    let param=method.procedure.params.first().ok_or_else(||crate::debug::diagnostic("Property Let requires a value parameter"))?;
    check_record_assignment(param.ty,value,scope,procs)?;
    if param.ty!=Ty::Variant&&matches!(value,Expr::Null){return Err(crate::debug::diagnostic("Null requires a Variant Property Let target"));}
    let code=if param.ty==Ty::Currency{currency_expr(value,scope,procs)?}else{expr_mode(value,scope,procs,param.ty==Ty::Variant)?};
    Ok(Some(format!("{}(Some(object_required({receiver})),slot(assign_value(T::{:?},{code})));",class_property_fn(owner,method,ClassPropertyKind::Let),param.ty)))
}
fn dynamic(e: &Expr, scope: &Scope, procs: &Procs<'_>) -> bool {
    match e {
        Expr::Null | Expr::Empty => true,
        Expr::Var(n) => scope.get(n)==Some(&Ty::Variant),
        Expr::Member(name,field)=>class_property_read(name,field,scope).ok().flatten().is_some_and(|(_,ty)|ty==Ty::Variant)||scope.member(name,field).is_ok_and(|(_,ty,array)|!array&&ty==Ty::Variant),
        Expr::MemberIndex(name,field,args)=>class_property_call(name,field,args,scope,procs).ok().flatten().is_some_and(|(_,ty)|ty==Ty::Variant)||scope.array_member(name,field).is_ok_and(|(_,ty)|ty==Ty::Variant),
        Expr::IndexedMember(name,_,path,terminal)=>scope.indexed_member(name,path,terminal.is_some()).is_ok_and(|(_,ty,array)|!array&&ty==Ty::Variant),
        Expr::Call(n,_) if scope.list_type(n).is_some()=>scope.list_type(n)==Some(Ty::Variant),
        Expr::Call(n,_) if scope.array_type(n).is_some()=>scope.array_type(n)==Some(Ty::Variant),
        Expr::Call(n,_) if scope.get(n)==Some(&Ty::Variant)&&!procs.contains_key(n.as_str())&&crate::builtins::find(n).is_none()=>true,
        Expr::Call(n,_) => procs.get(n.as_str()).map(|p|p.returns==Some(Ty::Variant)).unwrap_or_else(||crate::builtins::find(n).is_some_and(|b|b.returns=="Variant")),
        Expr::Unary(_,a) => dynamic(a,scope,procs),
        Expr::Binary(_,a,b) => dynamic(a,scope,procs)||dynamic(b,scope,procs),
        _=>false,
    }
}
fn expr_mode(e: &Expr, scope: &Scope, procs: &Procs<'_>, variant: bool) -> Result<String, String> {
    let variant=variant||dynamic(e,scope,procs);
    Ok(match e {
        Expr::Int(n) => format!("int_literal({n}i64)"),
        Expr::Float(n, _) => format!("V::Double({n:?}f64)"),
        Expr::Text(s) => format!("V::Str({s:?}.to_owned())"),
        Expr::Bool(b) => format!("V::Bool({b})"),
        Expr::Null => "V::Null".into(), Expr::Empty => "V::Empty".into(),
        Expr::Var(n) => {
            if scope.list_type(n).is_some(){return Err(crate::debug::diagnostic("whole-list values are not supported yet"));}
            if let Some(code)=scope.constants.get(n){return Ok(code.emit());}
            if !scope.contains_key(n) {
                if matches!(n.as_str(),"rnd"|"now"|"today"|"date"|"time"|"timer"|"err"|"erl"|"error"|"error$"|"errfunc"|"errfile") { return call(n, &[], scope, procs, true); }
                return Err(crate::debug::diagnostic(format!("undeclared variable {n}")));
            }
            format!("get(&v_{n})")
        }
        Expr::IndexedMember(..)=>{let (slot,_,_)=indexed_member_slot(e,scope,procs)?;format!("get(&{slot})")},
        Expr::Member(name,field)=>if let Some((value,_))=class_property_read(name,field,scope)?{value}else{let (indices,_,_)=scope.member(name,field)?;format!("get(&{})",scope.field_slot(name,&indices))},
        Expr::MemberIndex(name,path,subscripts)=>{
            if let Some((value,_))=class_property_call(name,path,subscripts,scope,procs)?{value}else{
                let (indices,_)=scope.array_member(name,path)?;
                format!("array_get(get(&record_field(&v_{name},&{indices:?})),{})",indices_code(subscripts,scope,procs)?)
            }
        },
        Expr::Call(n, args) => {
            if let Some(class_id)=scope.method_class {
                if let Some(owner)=scope.class_method_owner(class_id,n) {
                    let (_,method)=scope.class_method(owner,n)?;
                    if method.property_get{return Err(crate::debug::diagnostic("Property Get must be read as a value"));}
                    if method.procedure.returns.is_none() {
                        return Err(crate::debug::diagnostic(format!("Sub {n} cannot return a value")));
                    }
                    if args.len()!=method.procedure.params.len() {
                        return Err(crate::debug::diagnostic(format!("wrong argument count for {n}")));
                    }
                    let mut generated=String::new();
                    for (param,arg) in method.procedure.params.iter().zip(args) {
                        if let Some(id) = param.class_id {
                            generated.push_str(&format!(", {}", scope.class_byval_argument(id, arg)?));
                            continue;
                        }
                        check_record_assignment(param.ty,arg,scope,procs)?;
                        let slot=if param.by_ref {
                            match arg {
                                Expr::Var(name) if scope.constants.contains_key(name) =>
                                    format!("slot(assign_value(T::{:?}, {}))",param.ty,expr(arg,scope,procs)?),
                                Expr::Var(name) => {
                                    if scope.get(name)!=Some(&param.ty) || scope.array_type(name).is_some() || scope.list_type(name).is_some() {
                                        return Err(crate::debug::diagnostic(format!("ByRef type mismatch for {name}")));
                                    }
                                    format!("v_{name}.clone()")
                                },
                                Expr::Member(root,path) => {
                                    let (indices,ty,array)=scope.member(root,path)?;
                                    if array || ty!=param.ty {
                                        return Err(crate::debug::diagnostic("ByRef Class field type mismatch"));
                                    }
                                    scope.field_slot(root,&indices)
                                },
                                _ => format!("slot(assign_value(T::{:?}, {}))",param.ty,expr(arg,scope,procs)?),
                            }
                        } else {
                            format!("slot(assign_value(T::{:?},copy_value({})))",param.ty,expr(arg,scope,procs)?)
                        };
                        generated.push_str(&format!(", {slot}"));
                    }
                    let prefix=if method.dispatch==ClassDispatch::Static{"class"}else{"dispatch"};
                    format!("{prefix}_{owner}_{n}(obj___self.clone(){generated})")
                } else {call(n,args,scope,procs,true)?}
            } else {call(n,args,scope,procs,true)?}
        },
        Expr::ParentCall(n,args) => {
            let Some(class_id)=scope.method_class else{return Err(crate::debug::diagnostic("Parent calls are only valid inside Class methods"));};
            let Some(parent)=scope.classes[class_id].base else{return Err(crate::debug::diagnostic("Parent call requires a base Class"));};
            let (owner,method)=scope.class_method(parent,n)?;
            if method.dispatch==ClassDispatch::Abstract{return Err(crate::debug::diagnostic("cannot call Abstract Parent method"));}
            if method.procedure.returns.is_none(){return Err(crate::debug::diagnostic(format!("Sub {n} cannot return a value")));}
            if args.len()!=method.procedure.params.len(){return Err(crate::debug::diagnostic(format!("wrong argument count for Parent.{n}")));}
            let generated=method.procedure.params.iter().zip(args).map(|(param,arg)|{
                if let Some(id)=param.class_id{return Ok(format!(", {}",scope.class_byval_argument(id,arg)?));}
                check_record_assignment(param.ty,arg,scope,procs)?;
                let slot=if param.by_ref {match arg {
                    Expr::Var(var) if scope.constants.contains_key(var)=>format!("slot(assign_value(T::{:?}, {}))",param.ty,expr(arg,scope,procs)?),
                    Expr::Var(var) if scope.get(var)==Some(&param.ty)=>format!("v_{var}.clone()"),
                    Expr::Var(var)=>return Err(crate::debug::diagnostic(format!("ByRef type mismatch for {var}"))),
                    Expr::Member(root,path)=>{
                        let (indices,ty,array)=scope.member(root,path)?;
                        if array||ty!=param.ty{return Err(crate::debug::diagnostic("ByRef Class field type mismatch"));}
                        scope.field_slot(root,&indices)
                    },
                    _=>format!("slot(assign_value(T::{:?}, {}))",param.ty,expr(arg,scope,procs)?),
                }}else{format!("slot(assign_value(T::{:?},copy_value({})))",param.ty,expr(arg,scope,procs)?)};
                Ok(format!(", {slot}"))
            }).collect::<Result<String,String>>()?;
            format!("class_{owner}_{n}(obj___self.clone(){generated})")
        },
        Expr::Unary(op, e) => format!("{}({op:?}, {})", if variant {"variant_unary"} else {"unary"}, expr_mode(e, scope, procs,variant)?),
        Expr::Binary(op, a, b) => format!("{}({op:?}, {}, {})", if variant {"variant_binary"} else {"binary"}, expr_mode(a, scope, procs,variant)?, expr_mode(b, scope, procs,variant)?),
    })
}
// Currency targets preserve decimal literal spelling and evaluate arithmetic
// in the decimal domain instead of converting a binary result afterwards.
fn currency_expr(e: &Expr, scope: &Scope, procs: &Procs<'_>) -> Result<String,String> {
    Ok(match e {
        Expr::Float(_,raw)=>format!("V::Currency(Decimal::parse({raw:?}))"),
        Expr::Unary(op,a) if matches!(op.as_str(),"+"|"-")=>format!("currency_unary({op:?}, {})",currency_expr(a,scope,procs)?),
        Expr::Binary(op,a,b) if matches!(op.as_str(),"+"|"-"|"*"|"/") =>
            format!("currency_binary({op:?}, {}, {})",currency_expr(a,scope,procs)?,currency_expr(b,scope,procs)?),
        _=>expr(e,scope,procs)?,
    })
}
fn call(n: &str, args: &[Expr], scope: &Scope, procs: &Procs<'_>, value: bool) -> Result<String, String> {
    if n=="byval"{return Err(crate::debug::diagnostic("ByVal(expression) is only supported as a procedure argument"));}
    if scope.list_type(n).is_some(){
        if !value{return Err(crate::debug::diagnostic("list indexing is not a procedure call"));}
        return Ok(format!("list_get(get(&v_{n}),{})",list_key_code(args,scope,procs)?));
    }
    if scope.array_type(n).is_some()||(scope.get(n)==Some(&Ty::Variant)&&!procs.contains_key(n)&&crate::builtins::find(n).is_none()){
        if !value{return Err(crate::debug::diagnostic("array indexing is not a procedure call"));}
        return Ok(format!("array_get(get(&v_{n}),{})",indices_code(args,scope,procs)?));
    }
    if let Some(p) = procs.get(n) {
        if value && p.returns.is_none() { return Err(crate::debug::diagnostic(format!("Sub {n} cannot return a value"))); }
        if p.params.len() != args.len() { return Err(crate::debug::diagnostic(format!("wrong argument count for {n}"))); }
        let mut result = Vec::new();
        for (param, arg) in p.params.iter().zip(args) {
            // Collapse call-site ByVal wrappers before choosing a single copy path.
            let mut arg=arg;
            let mut copy=!param.by_ref;
            while let Expr::Call(name,inner)=arg{
                if name!="byval"{break;}
                if inner.len()!=1{return Err(crate::debug::diagnostic("ByVal expects exactly one expression"));}
                copy=true;arg=&inner[0];
            }
            if param.list{
                let Expr::Var(name)=arg else{return Err(crate::debug::diagnostic("list parameter requires a declared list"));};
                if scope.list_type(name)!=Some(param.ty){return Err(crate::debug::diagnostic("list parameter requires a list of the same element type"));}
                let value=format!("get(&v_{name})");
                let value=if copy{format!("copy_value({value})")}else{value};
                result.push(format!("slot({value})"));
                continue;
            }
            if param.array {
                if let Expr::IndexedMember(..)=arg{
                    let (_,ty,array)=indexed_member_slot(arg,scope,procs)?;
                    if !array||ty!=param.ty{return Err(crate::debug::diagnostic("array parameter element type mismatch"));}
                }
                if let Expr::Member(name,path)=arg{
                    if scope.array_member(name,path)?.1!=param.ty{return Err(crate::debug::diagnostic("array parameter element type mismatch"));}
                }
                if let Expr::Var(name)=arg {
                    if !scope.is_indexable(name){return Err(crate::debug::diagnostic("array parameter requires an array value"));}
                    if scope.array_type(name).is_some_and(|t|t!=param.ty){return Err(crate::debug::diagnostic("array parameter element type mismatch"));}
                }
                let value=format!("array_checked({},T::{:?})",expr(arg,scope,procs)?,param.ty);
                let value=if copy{format!("copy_value({value})")}else{value};
                result.push(format!("slot({value})"));
                continue;
            }
            check_record_assignment(param.ty,arg,scope,procs)?;
            if !copy {
                if let Expr::IndexedMember(..)=arg{
                    let (slot,ty,array)=indexed_member_slot(arg,scope,procs)?;
                    if array||ty!=param.ty{return Err(crate::debug::diagnostic("ByRef indexed Type field type mismatch"));}
                    result.push(slot);
                    continue;
                }
                if let Expr::MemberIndex(name,path,subscripts)=arg{
                    let (indices,ty)=scope.array_member(name,path)?;
                    if ty!=param.ty{return Err(crate::debug::diagnostic("ByRef array field element type mismatch"));}
                    result.push(format!("element_slot(get(&record_field(&v_{name},&{indices:?})),{},T::{ty:?})",indices_code(subscripts,scope,procs)?));
                    continue;
                }
                if let Expr::Member(name,field)=arg{
                    let (indices,ty,array)=scope.member(name,field)?;
                    if array||ty!=param.ty{return Err(crate::debug::diagnostic("ByRef Type field type mismatch"));}
                    result.push(scope.field_slot(name,&indices));
                    continue;
                }
                if let Expr::Call(name,indices)=arg {
                    if let Some(ty)=scope.list_type(name){
                        if ty!=param.ty{return Err(crate::debug::diagnostic("ByRef list element type mismatch"));}
                        result.push(format!("list_element_slot(get(&v_{name}),{},T::{:?})",list_key_code(indices,scope,procs)?,param.ty));
                        continue;
                    }
                    if scope.array_type(name).is_some()||(scope.get(name)==Some(&Ty::Variant)&&!procs.contains_key(name.as_str())&&crate::builtins::find(name).is_none()){
                        if scope.array_type(name).is_some_and(|t|t!=param.ty){return Err(crate::debug::diagnostic("ByRef array element type mismatch"));}
                        result.push(format!("element_slot(get(&v_{name}),{},T::{:?})",indices_code(indices,scope,procs)?,param.ty));
                        continue;
                    }
                }
                if let Expr::Var(name) = arg {
                    if scope.constants.contains_key(name){
                        result.push(format!("slot(assign_value(T::{:?}, {}))",param.ty,expr(arg,scope,procs)?));
                        continue;
                    }
                    let ty = scope.get(name).ok_or_else(||crate::debug::diagnostic(format!("undeclared variable {name}")))?;
                    if scope.list_type(name).is_some()||scope.array_type(name).is_some()||*ty != param.ty { return Err(crate::debug::diagnostic(format!("ByRef type mismatch for {name}"))); }
                    result.push(format!("v_{name}.clone()"));
                    continue;
                }
            }
            if param.ty!=Ty::Variant && matches!(arg,Expr::Null) { return Err(crate::debug::diagnostic("Null requires a Variant parameter")); }
            let value=if param.ty==Ty::Currency {currency_expr(arg,scope,procs)?}else{expr(arg, scope, procs)?};
            let value=if copy{format!("copy_value({value})")}else{value};
            result.push(format!("slot(assign_value(T::{:?}, {value}))",param.ty));
        }
        return Ok(format!("p_{n}({})", result.join(", ")));
    }
    if let Some(b) = crate::builtins::find(n) {
        if args.len() < b.min || args.len() > b.max {
            return Err(crate::debug::diagnostic(format!("{} expects {}..={} arguments, got {}", b.name, b.min, b.max, args.len())));
        }
        if b.returns == "Void" {
            if value { return Err(crate::debug::diagnostic(format!("{} is a statement and cannot return a value", b.name))); }
            let values = args.iter().map(|a| expr(a, scope, procs)).collect::<Result<Vec<_>, _>>()?;
            return Ok(format!("randomize(vec![{}])", values.join(", ")));
        }
        if let [Expr::Var(name)]=args{
            if scope.objects.contains_key(name){
                // Class references are separate from scalar V values. Inspect without dereferencing.
                return match n{
                    "isobject"=>Ok("V::Bool(true)".into()),
                    "isscalar"|"isarray"|"islist"|"isnull"|"isempty"|"isunknown"|"isnumeric"|"isdate"=>Ok("V::Bool(false)".into()),
                    "typename"=>Ok(format!("V::Str({}.as_ref().map(|object|[{}][object_class(object)]).unwrap_or(\"OBJECT\").to_owned())",
                        scope.object_read(name),scope.classes.iter().map(|class|format!("{:?}",class.name.to_ascii_uppercase())).collect::<Vec<_>>().join(","))),
                    "datatype"=>Ok(format!("V::Integer(if {}.is_some(){{34}}else{{9}})",scope.object_read(name))),
                    _=>Err(crate::debug::diagnostic(format!("{} does not accept a Class reference",b.name))),
                };
            }
        }
        if matches!(n,"islist"|"isarray"|"isscalar"|"isnull"|"isempty"|"isunknown"|"isnumeric"|"isdate"|"isobject"|"typename") {
          if let [Expr::Var(name)]=args {
            if let Some(element)=scope.list_type(name) {
                // Whole lists are not scalar values; inspection builtins answer from the declaration.
                let element_name=match element {
                    Ty::Record(id)=>scope.records[id].name.to_ascii_uppercase(),
                    ty=>format!("{ty:?}").to_ascii_uppercase(),
                };
                return match n {
                    "islist"=>Ok("V::Bool(true)".into()),
                    "isarray"|"isscalar"|"isnull"|"isempty"|"isunknown"|"isnumeric"|"isdate"|"isobject"=>Ok("V::Bool(false)".into()),
                    "typename"=>Ok(format!("V::Str({:?}.to_owned())",format!("{element_name} LIST"))),
                    _=>unreachable!(),
                };
            }
          }
        }
        if n=="listcount" {
            if let Expr::Var(name)=&args[0]{
                if scope.list_type(name).is_some(){return Ok(format!("list_count(&get(&v_{name}))"));}
            }
            return Err(crate::debug::diagnostic("ListCount requires a declared list"));
        }
        if n=="listtag" {
            if let Expr::Var(name)=&args[0]{
                if scope.list_aliases.contains(name){return Ok(format!("list_tag(&v_{name})"));}
            }
            return Err(crate::debug::diagnostic("ListTag requires an active list ForAll alias"));
        }
        if n=="iselement" {
            if let Expr::Call(name,indices)=&args[0]{
                if scope.list_type(name).is_some(){
                    return Ok(format!("V::Bool(list_contains(get(&v_{name}),{}))",list_key_code(indices,scope,procs)?));
                }
            }
            return Err(crate::debug::diagnostic("IsElement requires an indexed list element"));
        }
        if let Some(ty) = b.conversion {
            return Ok(format!("coerce(T::{ty:?}, {})", if ty==Ty::Currency {currency_expr(&args[0],scope,procs)?}else{expr(&args[0], scope, procs)?}));
        }
        let values = args.iter().map(|a| expr(a, scope, procs)).collect::<Result<Vec<_>, _>>()?;
        if n == "lenbp" {
            return Ok(format!("lenbp(&({}), {})", values[0], dynamic(&args[0], scope, procs)));
        }
        return Ok(format!("builtin({n:?}, vec![{}])", values.join(", ")));
    }
    Err(crate::debug::diagnostic(format!("unknown procedure or builtin {n}")))
}

#[cfg(test)]
mod tests {
    #[test] fn rejects_missing_entry() { assert!(crate::compile("Sub F()\nEnd Sub").is_err()); }
    #[test] fn rejects_unknown_variable() { assert!(crate::compile("Sub Main()\nPrint x\nEnd Sub").is_err()); }
    #[test] fn rejects_wrong_arity() { assert!(crate::compile("Sub Main()\nCall F()\nEnd Sub\nSub F(x As Long)\nEnd Sub").is_err()); }
}
