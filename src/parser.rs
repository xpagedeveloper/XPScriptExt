use crate::{ast::*, lexer::{Kind, Token}};
type Res<T> = Result<T, String>;

pub fn parse(tokens: Vec<Token>) -> Res<Program> {
    // Collect module type names before resolving field and variable declarations.
    let mut record_names=Vec::new();
    let mut class_names=Vec::new();
    for line in tokens.split(|t|t.kind==Kind::Newline){
        let mut start=if matches!(line.first().map(|t|&t.kind),Some(Kind::Word(s)) if s=="public"||s=="private"){1}else{0};
        if matches!(line.get(start).map(|t|&t.kind),Some(Kind::Word(s)) if s=="abstract"){start+=1;}
        if let [Token{kind:Kind::Word(keyword),..},Token{kind:Kind::Word(name),line:source_line,..},..]=&line[start.min(line.len())..]{
            if keyword=="class" && name!="as" && (matches!(&line[start+2..], [] | [Token{kind:Kind::Eof,..}]) || matches!(&line[start+2..], [Token{kind:Kind::Word(extend),..},Token{kind:Kind::Word(_),..},..] if extend=="extend")) {
                if Ty::parse(name).is_some() || class_names.contains(name) || record_names.contains(name) || name=="class" {
                    return Err(crate::debug::diagnostic(format!("line {source_line}: duplicate or reserved Class name {name}")));
                }
                class_names.push(name.clone());
            } else if keyword=="type"{
                if Ty::parse(name).is_some()||record_names.contains(name)||class_names.contains(name){
                    return Err(crate::debug::diagnostic(format!("line {source_line}: duplicate or reserved Type name {name}")));
                }
                record_names.push(name.clone());
            }
        }
    }
    Parser { tokens, pos: 0, array_base:0, class_names, record_names }.program()
}

fn validate_records(records:&[RecordDecl])->Res<()>{
    // Reject cycles and bound the recursive size of an eagerly initialized value.
    fn visit(id:usize,records:&[RecordDecl],active:&mut [bool],sizes:&mut [Option<(usize,usize)>],path_depth:usize)->Res<(usize,usize)>{
        if active[id]{return Err(crate::debug::diagnostic(format!("cyclic Type definition: {}",records[id].name)));}
        if path_depth>128{return Err(crate::debug::diagnostic("Type nesting exceeds 128 levels"));}
        if let Some(size)=sizes[id]{return Ok(size);}
        active[id]=true;
        let mut size=1usize;
        let mut depth=1usize;
        for (_,ty,_) in &records[id].fields{
            let (field_size,field_depth)=match ty{
                Ty::Record(child)=>visit(*child,records,active,sizes,path_depth+1)?,
                _=>(1,0),
            };
            size=size.checked_add(field_size).filter(|n|*n<=1_000_000)
                .ok_or_else(||crate::debug::diagnostic("Type value exceeds 1000000 field slots"))?;
            depth=depth.max(field_depth+1);
            if depth>128{return Err(crate::debug::diagnostic("Type nesting exceeds 128 levels"));}
        }
        active[id]=false;
        sizes[id]=Some((size,depth));
        Ok((size,depth))
    }
    let mut active=vec![false;records.len()];
    let mut sizes=vec![None;records.len()];
    for id in 0..records.len(){visit(id,records,&mut active,&mut sizes,1)?;}
    Ok(())
}
struct Parser { tokens: Vec<Token>, pos: usize, array_base:i64, class_names:Vec<String>, record_names:Vec<String> }
impl Parser {
    fn peek(&self) -> &Kind { &self.tokens[self.pos].kind }
    fn line(&self) -> usize { self.tokens[self.pos].line }
    #[track_caller]
    fn err<T>(&self, msg: &str) -> Res<T> { Err(crate::debug::diagnostic(format!("line {}: {msg}", self.line()))) }
    fn take(&mut self) -> Kind {
        let k = self.peek().clone();
        if k != Kind::Eof { self.pos += 1; }
        k
    }
    fn word(&mut self, w: &str) -> bool {
        if matches!(self.peek(), Kind::Word(s) if s == w) { self.take(); true } else { false }
    }
    fn need_word(&mut self, w: &str) -> Res<()> {
        if self.word(w) { Ok(()) } else { self.err(&format!("expected {w}")) }
    }
    fn sym(&mut self, c: char) -> bool {
        if self.peek() == &Kind::Sym(c) { self.take(); true } else { false }
    }
    fn need_sym(&mut self, c: char) -> Res<()> {
        if self.sym(c) { Ok(()) } else { self.err(&format!("expected {c}")) }
    }
    fn name(&mut self) -> Res<String> {
        match self.take() {
            Kind::Word(s) if !s.starts_with("__") && !matches!(s.as_str(),
                "const"|"static"|"type"|"list"|"public"|"private"|"dim"|"redim"|"preserve"|"erase"|"as"|"sub"|"function"|"end"|"print"|"call"|"exit"|"option"|"declare"|"include"|
                "byval"|"byref"|"parent"|"true"|"false"|"null"|"empty"|"nothing"|"if"|"then"|"elseif"|"else"|"select"|"case"|"is"|"forall"|"in"|"for"|"next"|"to"|"step"|"while"|"wend"|"do"|"loop"|"until"|"goto"|"gosub"|"return"|"error"|"error$"|"on"|"resume"|"mod"|"and"|"or"|"not"|"xor"|"eqv"|"imp"|"application") => Ok(s),
            _ => self.err("expected non-reserved identifier"),
        }
    }
    fn parent_method(&mut self)->Res<String>{
        let method=self.name()?;
        if method=="new"{return self.err("Parent.New is invoked automatically");}
        Ok(method)
    }
    fn member_path(&mut self)->Res<Vec<String>>{
        let mut fields=vec![self.name()?];
        while self.sym('.'){fields.push(self.name()?);}
        Ok(fields)
    }
    // The opening dot has already been consumed. The root indices are
    // retained as expressions and evaluated once when constructing the alias.
    fn indexed_root_ahead(&self)->bool{
        if self.peek()!=&Kind::Sym('('){return false;}
        let mut depth=0usize;
        for (i,t) in self.tokens.iter().enumerate().skip(self.pos){
            match t.kind{
                Kind::Sym('(')=>depth+=1,
                Kind::Sym(')')=>{
                    depth-=1;
                    if depth==0{return self.tokens.get(i+1).is_some_and(|t|t.kind==Kind::Sym('.'));}
                }
                Kind::Newline|Kind::Eof=>return false,
                _=>{}
            }
        }
        false
    }
    fn indexed_member(&mut self,name:String,indices:Vec<Expr>)->Res<Expr>{
        let path=self.member_path()?;
        let terminal=if self.peek()==&Kind::Sym('('){Some(self.args()?)}else{None};
        Ok(Expr::IndexedMember(name,indices,path,terminal))
    }
    fn class_type(&mut self)->Option<usize>{
        if !matches!(self.peek(),Kind::Word(s) if s=="as"){return None;}
        let Kind::Word(name)=&self.tokens.get(self.pos+1)?.kind else{return None;};
        let id=self.class_names.iter().position(|s|s==name)?;
        self.pos+=2;
        Some(id)
    }
    fn ty(&mut self) -> Res<Ty> {
        self.need_word("as")?;
        match self.take() {
            Kind::Word(s) => Ty::parse(&s).or_else(||self.record_names.iter().position(|name|name==&s).map(Ty::Record)).ok_or_else(|| crate::debug::diagnostic(format!("line {}: unsupported type {s}", self.line()))),
            _ => self.err("expected scalar type"),
        }
    }
    fn blanks(&mut self) { while self.peek() == &Kind::Newline { self.take(); } }
    fn eol(&mut self) -> Res<()> {
        if matches!(self.peek(), Kind::Newline | Kind::Eof) { self.blanks(); Ok(()) } else { self.err("expected end of line") }
    }
    fn class_decl(&mut self, index:usize) -> Res<ClassDecl> {
        let public=if self.word("public"){Some(true)}else if self.word("private"){Some(false)}else{None};
        let abstract_class=self.word("abstract");
        self.need_word("class")?;
        let name=self.name()?;
        if self.class_names.get(index)!=Some(&name){return self.err("invalid Class declaration");}
        let base=if self.word("extend"){
            let parent=self.name()?;
            Some(self.class_names.iter().position(|n|n==&parent).ok_or_else(||crate::debug::diagnostic(format!("unknown base Class {parent}")))?)
        }else{None};
        self.eol()?;
        let mut fields=Vec::new();
        let mut methods=Vec::new();
        let mut names=std::collections::HashSet::new();
        while !self.word("end"){
            if self.peek()==&Kind::Eof{return self.err("expected End Class");}
            let public=self.word("public");
            let protected=!public && self.word("protected");
            if !public && !protected && !self.word("private"){return self.err("expected Public, Protected or Private Class field");}
            let dispatch=if self.word("virtual"){ClassDispatch::Virtual}else if self.word("override"){ClassDispatch::Override}else if self.word("final"){ClassDispatch::Final}else if self.word("abstract"){ClassDispatch::Abstract}else{ClassDispatch::Static};
            if dispatch!=ClassDispatch::Static {
                if !public && !protected{return self.err("Virtual, Override, Final and Abstract members require Public or Protected visibility");}
                if !matches!(self.peek(),Kind::Word(s) if matches!(s.as_str(),"sub"|"function"|"property")){
                    return self.err("Virtual, Override, Final and Abstract require a Class method or property");
                }
            }
            if matches!(self.peek(),Kind::Word(s) if matches!(s.as_str(),"sub"|"function")) {
                if dispatch==ClassDispatch::Abstract && !abstract_class{return self.err("Abstract methods require an Abstract Class");}
                let procedure=self.proc(true,dispatch==ClassDispatch::Abstract)?;
                if procedure.static_locals || procedure.params.iter().any(|p|p.array || p.list) {
                    return self.err("Class methods currently support scalar parameters only");
                }
                if matches!(procedure.name.as_str(),"new"|"delete") &&
                    (dispatch!=ClassDispatch::Static) {
                    return self.err("Class New and Delete methods must be parameterless Subs without dispatch modifiers");
                }
                if !names.insert(procedure.name.clone()) {return self.err("duplicate Class member");}
                methods.push(ClassMethod{public,protected,dispatch,property_get:false,property_let:false,property_set:false,procedure});
                continue;
            }
            if matches!(self.peek(),Kind::Word(s) if s=="property") {
                self.take();
                let accessor=if self.word("get"){0}else if self.word("let"){1}else if self.word("set"){2}else{return self.err("expected Property Get, Property Let or Property Set");};
                let property_get=accessor==0;
                let property_set=accessor==2;
                if dispatch==ClassDispatch::Abstract{return self.err("Abstract Property accessors are not supported yet");}
                let name=self.name()?;
                if matches!(name.as_str(),"new"|"delete"){return self.err("Class lifecycle methods cannot be properties");}
                if let Some(existing)=methods.iter().find(|method: &&ClassMethod| method.procedure.name==name){
                    if (!existing.property_get&&!existing.property_let&&!existing.property_set)
                        || (property_get&&existing.property_get)
                        || (!property_get&&!property_set&&existing.property_let)
                        || (property_set&&(existing.property_set||existing.property_let))
                        || (!property_get&&!property_set&&existing.property_set){return self.err("duplicate Class member");}
                }else if !names.insert(name.clone()){return self.err("duplicate Class member");}
                self.need_sym('(')?;
                let (params,returns)=if property_get {
                    let mut params=Vec::new();
                    if !self.sym(')'){
                        loop{
                            if !self.word("byval"){return self.err("Property Get parameters must be ByVal scalar values");}
                            let param_name=self.name()?;
                            let param_ty=self.ty()?;
                            if matches!(param_ty,Ty::Record(_)){return self.err("Property Get parameters must be scalar values");}
                            params.push(Param{name:param_name,ty:param_ty,class_id:None,by_ref:false,array:false,list:false});
                            if self.sym(')'){break;}
                            self.need_sym(',')?;
                        }
                    }
                    let returns=Some(self.ty()?);
                    if matches!(returns,Some(Ty::Record(_))){return self.err("Property Get currently returns scalar values only");}
                    (params,returns)
                }else{
                    if property_set {
                        if !self.word("byval"){return self.err("Property Set requires a ByVal Class reference parameter");}
                        let value_name=self.name()?;
                        let class_id=self.class_type();
                        let Some(class_id)=class_id else{return self.err("Property Set parameter must be a Class reference");};
                        self.need_sym(')')?;
                        (vec![Param{name:value_name,ty:Ty::Variant,class_id:Some(class_id),by_ref:false,array:false,list:false}],None)
                    } else {
                        let mut params=Vec::new();
                        loop {
                            if !self.word("byval"){return self.err(if params.is_empty(){"Property Let requires a ByVal value parameter"}else{"Property Let parameters must be ByVal scalar values"});}
                            let param_name=self.name()?;
                            let param_ty=self.ty()?;
                            if matches!(param_ty,Ty::Record(_)){return self.err("Property Let parameters must be scalar values");}
                            params.push(Param{name:param_name,ty:param_ty,class_id:None,by_ref:false,array:false,list:false});
                            if self.sym(')'){break;}
                            self.need_sym(',')?;
                        }
                        let Some(value_param)=params.pop() else{return self.err("Property Let requires a ByVal value parameter");};
                        let value_ty=value_param.ty;
                        if matches!(value_ty,Ty::Record(_)){return self.err("Property Let currently supports scalar values only");}
                        params.push(value_param);
                        (params,None)
                    }
                };
                self.eol()?;
                let body=self.block(property_get)?;
                self.need_word("end")?;
                self.need_word("property")?;
                self.eol()?;
                methods.push(ClassMethod{public,protected,dispatch,property_get,property_let:!property_get&&!property_set,property_set,procedure:Procedure{
                    name:name.clone(),spelling:name,params,returns,body,static_locals:false,
                }});
                continue;
            }
            let field=self.name()?;
            if !names.insert(field.clone()){return self.err(if methods.iter().any(|method: &ClassMethod| method.procedure.name==field) {"duplicate Class member"} else {"duplicate Class field"});}
            self.need_word("as")?;
            let ty=match self.take(){
                Kind::Word(s)=>{
                    if let Some(value)=Ty::parse(&s){ClassFieldType::Value(value)}
                    else if let Some(id)=self.class_names.iter().position(|n|n==&s){ClassFieldType::Reference(id)}
                    else{return self.err(&format!("unsupported Class field type {s}"));}
                }
                _=>return self.err("expected Class field type"),
            };
            fields.push(ClassField{name:field,public,protected,ty});
            self.eol()?;
        }
        for setter in methods.iter().filter(|method|method.property_let){
            let Some(getter)=methods.iter().find(|method|method.property_get&&method.procedure.name==setter.procedure.name)else{return self.err("Property Let requires a matching Property Get");};
            if getter.procedure.params.iter().map(|param|param.ty).collect::<Vec<_>>()!=setter.procedure.params.iter().take(setter.procedure.params.len().saturating_sub(1)).map(|param|param.ty).collect::<Vec<_>>(){return self.err("Property accessor index signature mismatch");}
            if setter.public!=getter.public||setter.protected!=getter.protected{return self.err("Property accessor visibility mismatch");}
            if setter.dispatch!=getter.dispatch{return self.err("Property accessor dispatch mismatch");}
            if getter.procedure.returns!=setter.procedure.params.last().map(|param|param.ty){return self.err("Property accessor type mismatch");}
        }
        self.need_word("class")?;
        self.eol()?;
        Ok(ClassDecl{abstract_class,base,name,public,fields,methods})
    }
    fn program(&mut self) -> Res<Program> {
        self.blanks();
        let mut charset = None;
        let mut declare = false;
        let mut base_seen=false;
        let mut compare=None;
        while self.word("option") {
            if self.word("declare") {
                if declare { return self.err("duplicate Option Declare"); }
                declare = true;
            } else if self.word("base") {
                if base_seen{return self.err("duplicate Option Base");}
                self.array_base=match self.take(){Kind::Int(n @ (0|1))=>n,_=>return self.err("Option Base must be 0 or 1")};
                base_seen=true;
            } else if self.word("compare") {
                if compare.is_some(){return self.err("duplicate Option Compare");}
                compare=Some(if self.word("nocase"){true}else if self.word("case"){false}else{return self.err("Option Compare must be Case or NoCase");});
            } else if self.word("charset") {
                if charset.is_some() { return self.err("duplicate Option Charset"); }
                let line = self.line();
                let Kind::Text(name) = self.take() else { return self.err("Option Charset requires a quoted charset name"); };
                charset = Some(crate::charset::Charset::parse(&name)
                    .ok_or_else(|| crate::debug::diagnostic(format!("line {line}: unsupported charset {name:?}")))?);
            } else {
                return self.err("expected Option Declare, Option Base, Option Compare or Option Charset");
            }
            self.eol()?;
        }
        let mut classes=Vec::new();
        let mut records=Vec::new();
        let mut module_objects=Vec::new();
        let mut module_variables = Vec::new();
        let mut constants = Vec::new();
        let mut procedures = Vec::new();
        while self.peek() != &Kind::Eof {
            let mut offset=usize::from(matches!(self.peek(),Kind::Word(s) if s=="public"||s=="private"));
            if matches!(self.tokens.get(self.pos+offset).map(|t|&t.kind),Some(Kind::Word(s)) if s=="abstract"){offset+=1;}
            if matches!(&self.tokens[self.pos+offset].kind,Kind::Word(s) if s=="class")
                && !matches!(self.tokens.get(self.pos+offset+1).map(|t|&t.kind),Some(Kind::Word(s)) if s=="as"){
                classes.push(self.class_decl(classes.len())?);
                continue;
            }
            if matches!(self.peek(),Kind::Word(s) if s=="type")
                || (matches!(self.peek(),Kind::Word(s) if s=="public"||s=="private")
                    && self.tokens.get(self.pos+1).is_some_and(|t|t.kind==Kind::Word("type".into()))) {
                self.word("public");self.word("private");self.need_word("type")?;
                let name=self.name()?;
                if self.record_names.get(records.len())!=Some(&name){
                    return self.err("invalid Type declaration");
                }
                self.eol()?;
                let mut fields=Vec::new();
                while !self.word("end"){
                    let field=self.name()?;
                    if fields.iter().any(|(old,_,_)|old==&field){return self.err("duplicate Type field");}
                    let bounds=if self.peek()==&Kind::Sym('('){Some(self.array_bounds()?)}else{None};
                    let ty=self.ty()?;
                    if bounds.is_some()&&matches!(ty,Ty::Record(_)){return self.err("arrays of Type values are not supported yet");}
                    fields.push((field,ty,bounds));
                    self.eol()?;
                }
                self.need_word("type")?;self.eol()?;
                if fields.is_empty(){return self.err("Type requires at least one field");}
                records.push(RecordDecl{name,fields});
            }else if self.word("const") {
                let line=self.line();
                let (name,ty,value)=self.constant()?;
                constants.push((line,name,ty,value));
                self.eol()?;
            }else if self.word("dim") || self.word("public") || self.word("private") {
                let line=self.line();
                let name=self.name()?;
                if let Some(id)=self.class_type(){module_objects.push((line,name,id));self.eol()?;continue;}
                let list=self.word("list");
                let bounds=if !list&&self.peek()==&Kind::Sym('('){Some(self.array_bounds()?)}else{None};
                let ty=self.ty()?;
                module_variables.push((line,name,ty,bounds,list));
                self.eol()?;
            }else{procedures.push(self.proc(false,false)?);}
        }
        if records.len()!=self.record_names.len(){return self.err("Type declarations require module scope");}
        validate_records(&records)?;
        for start in 0..classes.len(){
            let mut seen=std::collections::HashSet::new();
            let mut current=Some(start);
            while let Some(id)=current{
                if !seen.insert(id){return self.err("circular Class inheritance");}
                current=classes[id].base;
            }
        }
        for class in &classes {
            for field in &class.fields {
                let mut current=class.base;
                while let Some(id)=current {
                    let ancestor=&classes[id];
                    if ancestor.fields.iter().any(|f|f.name==field.name)
                        || ancestor.methods.iter().any(|m|m.procedure.name==field.name){
                        return self.err("duplicate inherited Class member");
                    }
                    current=ancestor.base;
                }
            }
            for method in &class.methods {
                let name=&method.procedure.name;
                let mut current=class.base;
                let mut inherited=None;
                while let Some(id)=current {
                    let ancestor=&classes[id];
                    if ancestor.fields.iter().any(|f|&f.name==name){
                        return self.err("duplicate inherited Class member");
                    }
                    if let Some(parent)=ancestor.methods.iter().find(|m|&m.procedure.name==name && (m.property_get==method.property_get && m.property_let==method.property_let && m.property_set==method.property_set)){
                        inherited=Some(parent);
                        break;
                    }
                    if ancestor.methods.iter().any(|m|&m.procedure.name==name){return self.err("duplicate inherited Class member");}
                    current=ancestor.base;
                }
                if matches!(method.dispatch,ClassDispatch::Override|ClassDispatch::Final) {
                    let Some(parent)=inherited else{return self.err("Override requires an inherited method");};
                    if parent.dispatch==ClassDispatch::Final{return self.err("cannot Override a Final Class method");}
                    if parent.dispatch==ClassDispatch::Static{return self.err("cannot Override a non-virtual Class method");}
                    if method.public!=parent.public || method.protected!=parent.protected {
                        return self.err("Override visibility mismatch");
                    }
                    let a=&method.procedure;
                    let b=&parent.procedure;
                    if a.returns!=b.returns || a.params.len()!=b.params.len()
                        || a.params.iter().zip(&b.params).any(|(x,y)|x.ty!=y.ty || x.class_id!=y.class_id || x.by_ref!=y.by_ref || x.array!=y.array || x.list!=y.list){
                        return self.err("Override signature mismatch");
                    }
                } else if inherited.is_some() && !matches!(name.as_str(),"new"|"delete"){
                    return self.err("duplicate inherited Class member");
                }
            }
        }
        for class in &classes {
            if class.abstract_class{continue;}
            let mut seen=std::collections::HashSet::new();
            let mut current=Some(class);
            while let Some(owner)=current {
                for method in &owner.methods {
                    if seen.insert(&method.procedure.name) && method.dispatch==ClassDispatch::Abstract {
                        return self.err("concrete Class must implement inherited Abstract method");
                    }
                }
                current=owner.base.map(|id|&classes[id]);
            }
        }
        Ok(Program { module_objects,classes,records,module_variables, constants, procedures, charset: charset.unwrap_or(crate::charset::Charset::Utf8), compare_no_case: compare.unwrap_or(false) })
    }
    fn constant(&mut self)->Res<(String,Option<Ty>,Expr)>{
        let name=self.name()?;
        let ty=if matches!(self.peek(),Kind::Word(s) if s=="as"){Some(self.ty()?)}else{None};
        self.need_sym('=')?;
        Ok((name,ty,self.expr(0)?))
    }
    fn proc(&mut self, class_method: bool, abstract_method: bool) -> Res<Procedure> {
        let static_locals=self.word("static");
        let function = if self.word("function") { true } else { self.need_word("sub")?; false };
        let spelling=self.tokens[self.pos].spelling.clone().unwrap_or_default();
        let name = self.name()?;
        self.need_sym('(')?;
        let mut params = Vec::new();
        if !self.sym(')') {
            loop {
                let by_ref = if self.word("byval") { false } else { self.word("byref"); true };
                let name = self.name()?;
                let array=if self.sym('('){self.need_sym(')')?;true}else{false};
                let list=self.word("list");
                if array&&list{return self.err("parameter cannot be both an array and a list");}
                let class_id = self.class_type();
                let ty = if class_id.is_some() {
                    if !class_method || by_ref || array || list {
                        return self.err("Class parameters are not supported yet");
                    }
                    Ty::Variant
                } else { self.ty()? };
                params.push(Param { name, ty, class_id, by_ref, array, list });
                if self.sym(')') { break; }
                self.need_sym(',')?;
            }
        }
        if class_method && matches!(name.as_str(),"new"|"delete") && (function || !params.is_empty()) {
            return self.err("Class New and Delete methods must be parameterless Subs without dispatch modifiers");
        }
        let returns = if function { Some(self.ty()?) } else { None };
        self.eol()?;
        if abstract_method{return Ok(Procedure{name,spelling,params,returns,body:Vec::new(),static_locals});}
        let body = self.block(function)?;
        self.need_word("end")?;
        self.need_word(if function {"function"} else {"sub"})?;
        self.eol()?;
        Ok(Procedure { name, spelling, params, returns, body, static_locals })
    }
    fn block(&mut self, function: bool) -> Res<Block> {
        let mut body=Vec::new();
        loop {
            if matches!(self.peek(),Kind::Word(s) if matches!(s.as_str(),"end"|"else"|"elseif"|"next"|"wend"|"loop"|"case")) {return Ok(body);}
            if self.peek()==&Kind::Eof {return self.err("missing block terminator");}
            let line=self.line();
            body.push((line,self.statement(function,false)?));
            self.eol()?;
        }
    }
    fn statement(&mut self, function: bool, inline: bool) -> Res<Stmt> {
        Ok(if matches!(self.peek(),Kind::Word(_)) && self.tokens.get(self.pos+1).is_some_and(|t|t.kind==Kind::Sym(':')) {
            if inline {return self.err("labels require a separate line");}
            let name=self.name()?;self.need_sym(':')?;Stmt::Label(name)
        } else if self.word("goto") {
            Stmt::GoTo(self.name()?)
        } else if self.word("gosub") {
            Stmt::GoSub(self.name()?)
        } else if self.word("return") {
            Stmt::Return
        } else if self.word("delete") {
            Stmt::DeleteObject(self.name()?)
        } else if self.word("on") {
            self.need_word("error")?;
            if self.word("resume"){self.need_word("next")?;return Ok(Stmt::OnErrorResumeNext);}
            let number=if matches!(self.peek(),Kind::Word(s) if s=="goto"){None}else{Some(self.expr(0)?)};
            self.need_word("goto")?;
            let target=if self.peek()==&Kind::Int(0){self.take();None}else{Some(self.name()?)};
            Stmt::OnError{number,target}
        } else if self.word("resume") {
            let target=if self.word("next"){ResumeTarget::Next}
                else if self.peek()==&Kind::Int(0){self.take();ResumeTarget::Current}
                else if matches!(self.peek(),Kind::Newline|Kind::Eof)||matches!(self.peek(),Kind::Word(s) if inline && s=="else"){ResumeTarget::Current}
                else{ResumeTarget::Label(self.name()?)};
            Stmt::Resume(target)
        } else if self.word("error") {
            let number=self.expr(0)?;
            let description=if self.sym(','){Some(self.expr(0)?)}else{None};
            Stmt::Raise{number,description}
        } else if self.word("if") {
            self.if_statement(function,inline)?
        } else if self.word("select") {
            if inline{return self.err("Select Case requires a multiline block");}
            self.select_statement(function)?
        } else if self.word("forall") {
            if inline{return self.err("ForAll requires a multiline block");}
            let variable=self.name()?;
            self.need_word("in")?;
            let collection=self.expr(0)?;
            self.eol()?;
            let body=self.block(function)?;
            self.need_word("end")?;self.need_word("forall")?;
            Stmt::ForAll{variable,collection,body}
        } else if self.word("for") {
            if inline {return self.err("For requires a multiline block");}
            let variable=self.name()?;self.need_sym('=')?;
            let start=self.expr(0)?;self.need_word("to")?;
            let end=self.expr(0)?;
            let step=if self.word("step"){self.expr(0)?}else{Expr::Int(1)};
            self.eol()?;
            let body=self.block(function)?;
            self.need_word("next")?;
            if !matches!(self.peek(),Kind::Newline|Kind::Eof) {
                let name=self.name()?;
                if name!=variable {return self.err("Next variable does not match For");}
            }
            Stmt::For{variable,start,end,step,body}
        } else if self.word("while") {
            if inline {return self.err("While requires a multiline block");}
            let condition=self.expr(0)?;self.eol()?;
            let body=self.block(function)?;self.need_word("wend")?;
            Stmt::While{condition,body}
        } else if self.word("do") {
            if inline {return self.err("Do requires a multiline block");}
            let before=self.loop_condition()?;self.eol()?;
            let body=self.block(function)?;let after_line=self.line();self.need_word("loop")?;
            let after=self.loop_condition()?;
            if before.is_some() && after.is_some(){return self.err("Do cannot have both pre-test and post-test conditions");}
            Stmt::Do{before,after,after_line,body}
        } else if self.word("const") {
            let (name,ty,value)=self.constant()?;
            Stmt::Const(name,ty,value)
        } else if self.word("static") {
            if inline{return self.err("Static requires a procedure-level declaration");}
            let name=self.name()?;
            if let Some(id)=self.class_type(){Stmt::StaticObject(name,id)}else if self.word("list"){Stmt::StaticList(name,self.ty()?)}else{
                let bounds=if self.peek()==&Kind::Sym('('){Some(self.array_bounds()?)}else{None};
                Stmt::Static(name,self.ty()?,bounds)
            }
        } else if self.word("dim") {
            let name=self.name()?;
            if self.word("list"){
                Stmt::DimList(name,self.ty()?)
            }else if self.peek()==&Kind::Sym('('){
                let bounds=self.array_bounds()?;
                Stmt::DimArray{name,ty:self.ty()?,bounds}
            }else if let Some(id)=self.class_type(){Stmt::DimObject(name,id)
            }else{Stmt::Dim(name,self.ty()?)}
        } else if matches!(self.peek(),Kind::Word(s) if s=="set") &&
            matches!(self.tokens.get(self.pos+1).map(|t|&t.kind),Some(Kind::Word(_))){
            self.take();
            let target=self.member_path()?.join(".");
            self.need_sym('=')?;
            let source=if self.word("nothing"){ObjectSource::Nothing}
                else if self.word("new"){
                    let class=self.name()?;
                    if self.sym('('){self.need_sym(')')?;}
                    ObjectSource::New(class)
                }else{ObjectSource::Variable(self.member_path()?.join("."))};
            Stmt::SetObject(target,source)
        } else if self.word("redim") {
            let preserve=self.word("preserve");
            let name=self.name()?;
            if self.indexed_root_ahead(){
                let indices=self.args()?;
                self.need_sym('.')?;
                let path=self.member_path()?;
                let bounds=self.array_bounds()?;
                if bounds.is_empty(){return self.err("ReDim requires array bounds");}
                let ty=if matches!(self.peek(),Kind::Word(s) if s=="as"){Some(self.ty()?)}else{None};
                return Ok(Stmt::IndexedMemberReDim{target:Expr::IndexedMember(name,indices,path,None),ty,bounds,preserve});
            }
            let path=if self.sym('.') {Some(self.member_path()?)}else{None};
            let bounds=self.array_bounds()?;
            if bounds.is_empty(){return self.err("ReDim requires array bounds");}
            let ty=if matches!(self.peek(),Kind::Word(s) if s=="as"){Some(self.ty()?)}else{None};
            if let Some(path)=path{Stmt::MemberReDim{name,path,ty,bounds,preserve}}else{Stmt::ReDim{name,ty,bounds,preserve}}
        } else if self.word("erase") {
            let name=self.name()?;
            if self.sym('.') {Stmt::MemberErase(name,self.member_path()?)}
            else if self.peek()==&Kind::Sym('('){
                let indices=self.args()?;
                if self.sym('.'){Stmt::IndexedMemberErase(Expr::IndexedMember(name,indices,self.member_path()?,None))}
                else{Stmt::EraseElement(name,indices)}
            }else{Stmt::Erase(name)}
        } else if self.word("print") {
            Stmt::Print(self.expr(0)?)
        } else if self.word("randomize") {
            let args=if self.peek()==&Kind::Sym('(') {self.args()?}
                else if matches!(self.peek(),Kind::Newline|Kind::Eof) || matches!(self.peek(),Kind::Word(s) if inline && s=="else") {Vec::new()}
                else {vec![self.expr(0)?]};
            Stmt::Call("randomize".into(),args)
        } else if self.word("call") {
            if self.word("parent") {
                self.need_sym('.')?;
                let method=self.parent_method()?;
                Stmt::ParentCall(method,self.args()?)
            } else {
                let n=self.name()?;
                if self.sym('.') {let path=self.member_path()?;Stmt::CallMethod(n,path,self.args()?)}
                else {Stmt::Call(n,self.args()?)}
            }
        } else if self.word("exit") {
            if self.word("forall"){Stmt::ExitLoop(LoopKind::ForAll)}
            else if self.word("for"){Stmt::ExitLoop(LoopKind::For)}
            else if self.word("while"){Stmt::ExitLoop(LoopKind::While)}
            else if self.word("do"){Stmt::ExitLoop(LoopKind::Do)}
            else {self.need_word(if function {"function"} else {"sub"})?;Stmt::Exit}
        } else {
            if self.word("parent") {
                self.need_sym('.')?;
                let method=self.parent_method()?;
                Stmt::ParentCall(method,self.args()?)
            } else {
                let n=self.name()?;
                if self.sym('.'){
                let fields=self.member_path()?;
                if self.peek()==&Kind::Sym('('){
                    let indices=self.args()?;
                    if self.sym('=') {Stmt::MemberArrayAssign(n,fields,indices,self.expr(0)?)}
                    else {Stmt::CallMethod(n,fields,indices)}
                }else{self.need_sym('=')?;Stmt::MemberAssign(n,fields,self.expr(0)?)}
                }else if self.peek()==&Kind::Sym('('){
                    let indices=self.args()?;
                    if indices.is_empty(){return self.err("array assignment requires subscripts");}
                    if self.sym('.'){
                        let target=self.indexed_member(n,indices)?;
                        self.need_sym('=')?;
                        Stmt::IndexedMemberAssign(target,self.expr(0)?)
                    }else{
                        self.need_sym('=')?;
                        Stmt::ArrayAssign{name:n,indices,value:self.expr(0)?}
                    }
                }else{self.need_sym('=')?;Stmt::Assign(n,self.expr(0)?)}
                }
        })
    }
    fn select_statement(&mut self,function:bool)->Res<Stmt>{
        self.need_word("case")?;
        let selector=self.expr(0)?;self.eol()?;
        let mut cases=Vec::new();
        let mut otherwise=Vec::new();
        while matches!(self.peek(),Kind::Word(s) if s=="case"){
            let line=self.line();self.take();
            if self.word("else"){
                self.eol()?;otherwise=self.block(function)?;
                if matches!(self.peek(),Kind::Word(s) if s=="case"){return self.err("Case Else must be the final Case");}
                break;
            }
            let mut conditions=Vec::new();
            loop{
                let c=if self.word("is"){
                    let op=match self.take(){Kind::Sym('=')=>"=".to_owned(),Kind::Rel(op)=>op,_=>return self.err("expected Case Is comparison operator")};
                    CaseCondition::Rel(op,self.expr(0)?)
                }else{
                    let start=self.expr(0)?;
                    if self.word("to"){CaseCondition::Range(start,self.expr(0)?)}else{CaseCondition::Equal(start)}
                };
                conditions.push(c);
                if !self.sym(','){break;}
            }
            self.eol()?;
            cases.push(CaseArm{line,conditions,body:self.block(function)?});
        }
        self.need_word("end")?;self.need_word("select")?;
        Ok(Stmt::Select{selector,cases,otherwise})
    }
    fn loop_condition(&mut self)->Res<Option<(bool,Expr)>> {
        if self.word("while"){Ok(Some((false,self.expr(0)?)))}
        else if self.word("until"){Ok(Some((true,self.expr(0)?)))}
        else{Ok(None)}
    }
    fn if_statement(&mut self,function:bool,inline:bool)->Res<Stmt> {
        let line=self.line();
        let condition=self.expr(0)?;
        self.need_word("then")?;
        if !matches!(self.peek(),Kind::Newline|Kind::Eof) {
            let body=vec![(self.line(),self.statement(function,true)?)];
            let otherwise=if self.word("else"){vec![(self.line(),self.statement(function,true)?)]}else{Vec::new()};
            return Ok(Stmt::If{branches:vec![(line,condition,body)],otherwise});
        }
        if inline {return self.err("single-line If requires a statement after Then");}
        self.eol()?;
        let mut branches=vec![(line,condition,self.block(function)?)];
        while matches!(self.peek(),Kind::Word(s) if s=="elseif") {
            let line=self.line();self.take();
            let condition=self.expr(0)?;self.need_word("then")?;
            let mut body=Vec::new();
            if !matches!(self.peek(),Kind::Newline|Kind::Eof) {
                body.push((self.line(),self.statement(function,true)?));
            }
            self.eol()?;
            body.extend(self.block(function)?);
            branches.push((line,condition,body));
        }
        let otherwise=if self.word("else"){self.eol()?;self.block(function)?}else{Vec::new()};
        self.need_word("end")?;self.need_word("if")?;
        Ok(Stmt::If{branches,otherwise})
    }
    fn array_bounds(&mut self)->Res<Vec<(Expr,Expr)>>{
        self.need_sym('(')?;
        let mut bounds=Vec::new();
        if self.sym(')'){return Ok(bounds);}
        loop{
            if bounds.len()==8{return self.err("arrays support at most eight dimensions");}
            let first=self.expr(0)?;
            let bound=if self.word("to"){(first,self.expr(0)?)}else{(Expr::Int(self.array_base),first)};
            bounds.push(bound);
            if self.sym(')'){return Ok(bounds);}
            self.need_sym(',')?;
        }
    }
    fn args(&mut self) -> Res<Vec<Expr>> {
        self.need_sym('(')?;
        let mut args = Vec::new();
        if self.sym(')') { return Ok(args); }
        loop {
            args.push(self.expr(0)?);
            if self.sym(')') { return Ok(args); }
            self.need_sym(',')?;
        }
    }
    fn expr(&mut self, min: u8) -> Res<Expr> {
        let mut left = match self.take() {
            Kind::Int(n) => Expr::Int(n),
            Kind::Float(n, raw) => Expr::Float(n, raw),
            Kind::Text(s) => Expr::Text(s),
            Kind::Word(s) if s == "true" || s == "false" => Expr::Bool(s == "true"),
            Kind::Word(s) if s == "null" => Expr::Null,
            Kind::Word(s) if s == "empty" => Expr::Empty,
            Kind::Word(s) if s == "nothing" => return self.err("Nothing requires an object reference"),
            Kind::Word(s) if s == "not" => Expr::Unary(s,Box::new(self.expr(6)?)),
            Kind::Word(s) => {
                if s=="parent" {
                    self.need_sym('.')?;
                    let method=self.parent_method()?;
                    Expr::ParentCall(method,self.args()?)
                } else if self.sym('.') {
                    let path=self.member_path()?;
                    if self.peek()==&Kind::Sym('('){Expr::MemberIndex(s,path,self.args()?)}else{Expr::Member(s,path)}
                }
                else if self.peek() == &Kind::Sym('(') {
                    let args=self.args()?;
                    if self.sym('.') {self.indexed_member(s,args)?}else{Expr::Call(s,args)}
                }else{Expr::Var(s)}
            }
            Kind::Sym(c @ ('+' | '-')) => Expr::Unary(c.to_string(), Box::new(self.expr(13)?)),
            Kind::Sym('(') => { let e = self.expr(0)?; self.need_sym(')')?; e }
            _ => return self.err("expected expression"),
        };
        loop {
            let (op, prec) = match self.peek() {
                Kind::Word(s) if s == "imp" => ("imp",1),
                Kind::Word(s) if s == "eqv" => ("eqv",2),
                Kind::Word(s) if s == "xor" => ("xor",3),
                Kind::Word(s) if s == "or" => ("or",4),
                Kind::Word(s) if s == "and" => ("and",5),
                Kind::Sym('=') => ("=",7),
                Kind::Rel(s) => (match s.as_str() {"<"=>"<",">"=>">","<="=>"<=",">="=>">=","<>"=>"<>",_=>unreachable!()},7),
                Kind::Sym('&') => ("&", 8),
                Kind::Sym('+') => ("+", 9), Kind::Sym('-') => ("-", 9),
                Kind::Word(s) if s == "mod" => ("mod",10),
                Kind::Sym('\\') => ("\\", 11),
                Kind::Sym('*') => ("*", 12), Kind::Sym('/') => ("/", 12),
                _ => break,
            };
            if prec < min { break; }
            self.take();
            left = Expr::Binary(op.into(), Box::new(left), Box::new(self.expr(prec + 1)?));
        }
        Ok(left)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lex;
    #[test] fn parses_function() {
        let p = parse(lex("Function F(x As Long) As Long\nF = x + 2 * 3\nEnd Function\nSub Main()\nPrint F(1)\nEnd Sub").unwrap()).unwrap();
        assert!(p.procedures[0].params[0].by_ref);
        assert!(matches!(&p.procedures[0].body[0].1, Stmt::Assign(_, Expr::Binary(op, _, _)) if op == "+"));
    }
    #[test] fn parses_dotted_class_method_calls() {
        let source = "Sub Main()\nCall counter.Reset()\ncounter.Reset()\nEnd Sub\n";
        let program = parse(lex(source).unwrap()).unwrap();
        for (_,stmt) in &program.procedures[0].body {
            assert!(matches!(stmt, Stmt::CallMethod(root,path,args)
                if root=="counter" && path==&["reset"] && args.is_empty()));
        }
    }
    #[test] fn missing_end() { assert!(parse(lex("Sub Main()\n").unwrap()).is_err()); }
}
