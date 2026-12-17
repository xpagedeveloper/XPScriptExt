// Typed script exceptions are transported by unwinding native frames.
// Only ScriptError is recoverable; unexpected Rust panics are never normalized.
#[derive(Clone,Debug)]
struct ScriptError {
    number:i32,
    description:String,
    procedure:&'static str,
    file:&'static str,
    line:usize,
}
std::thread_local! {
    static LAST_ERROR:std::cell::RefCell<Option<ScriptError>> = const {std::cell::RefCell::new(None)};
    static SOURCE_SITE:std::cell::Cell<(&'static str,usize)> = const {std::cell::Cell::new(("",0))};
}
struct SourceFrame((&'static str,usize));
impl SourceFrame {
    fn enter(procedure:&'static str)->Self {
        Self(SOURCE_SITE.with(|s|s.replace((procedure,0))))
    }
}
impl Drop for SourceFrame {
    fn drop(&mut self){SOURCE_SITE.with(|s|s.set(self.0));}
}
fn set_source_line(line:usize) {
    SOURCE_SITE.with(|s|s.set((s.get().0,line)));
}
fn error_description(number:i32)->String {
    match number {
        5=>"Invalid procedure call",6=>"Overflow",9=>"Subscript out of range",
        11=>"Division by zero",13=>"Type mismatch",20=>"Resume without error",53=>"File not found",
        55=>"File already open",62=>"Input past end of file",
        _=>return format!("XPScript error {number}"),
    }.into()
}
fn script_error(number:i32,description:impl Into<String>)->! {
    let (procedure,id)=SOURCE_SITE.with(|s|s.get());
    let (file,line)=SOURCE_FILES.iter().find(|(_,first,count)|id>=*first&&id-*first<*count)
        .map_or(("",id),|(file,first,_)|(*file,id-*first+1));
    std::panic::resume_unwind(Box::new(ScriptError{number,description:description.into(),procedure,file,line}))
}
fn error_number(number:&V)->i32 {
    i32::try_from(integer(number)).unwrap_or_else(|_|script_error(6,"Error number overflow"))
}
fn raise_error(number:V,description:Option<V>)->! {
    let number=error_number(&number);
    let description=match description {
        None|Some(V::Empty)=>error_description(number),
        Some(v)=>text(&v),
    };
    script_error(number,description)
}
fn catch_script<T>(f:impl FnOnce()->T)->Result<T,ScriptError> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(value)=>Ok(value),
        Err(payload)=>match payload.downcast::<ScriptError>() {
            Ok(error)=>Err(*error),
            Err(other)=>std::panic::resume_unwind(other),
        },
    }
}
fn run_program(main:impl FnOnce()) {
    if let Err(error)=catch_script(main) {
        eprintln!("XPScript error {} at {}:{}: {}",error.number,error.procedure.to_ascii_lowercase(),error.line,error.description);
        if !error.file.is_empty(){eprintln!("Source: {}:{}",error.file,error.line);}
        std::process::exit(1);
    }
}


// Each procedure invocation owns its handler state. An active handler cannot catch itself.
#[derive(Default)]
struct ErrorContext {
    handlers:std::collections::HashMap<i32,usize>,
    active:bool,
    resume_next:bool,
}
impl ErrorContext {
    fn set(&mut self,number:i32,target:Option<usize>) {
        match target {
            Some(target)=>{self.resume_next=false;self.handlers.insert(number,target);}
            None if number==0=>{self.resume_next=false;self.handlers.clear();},
            None=>{self.handlers.remove(&number);}
        }
    }
    fn resume_mode(&mut self){self.handlers.clear();self.resume_next=true;}
    fn capture(&mut self,error:&ScriptError)->HandlerAction {
        if self.active{return HandlerAction::Propagate;}
        if self.resume_next{remember_error(error);return HandlerAction::Next;}
        if let Some(target)=self.handlers.get(&error.number).or_else(||self.handlers.get(&0)).copied(){
            remember_error(error);
            self.active=true;
            HandlerAction::Jump(target)
        }else{HandlerAction::Propagate}
    }
}

enum HandlerAction { Jump(usize), Next, Propagate }
type NestedObjects=Vec<Option<Rc<Vec<Slot>>>>;
type GoSubFrame=(usize,Vec<Option<ForRange>>,Vec<(usize,V)>,NestedObjects);
struct ResumeFrame {
    current:usize,
    after:usize,
    ranges:Vec<Option<ForRange>>,
    locals:Vec<(usize,V)>,
    objects:NestedObjects,
    gosub:Vec<GoSubFrame>,
}

fn remember_error(error:&ScriptError){LAST_ERROR.with(|s|*s.borrow_mut()=Some(error.clone()));}
fn clear_error(){LAST_ERROR.with(|s|*s.borrow_mut()=None);}
fn error_builtin(name:&str,args:&[V])->V {
    if matches!(name,"error"|"error$") {
        if let Some(n)=args.first(){return V::Str(error_description(error_number(n)));}
    }
    LAST_ERROR.with(|s|{
        let state=s.borrow();
        match name {
            "errfunc"=>V::Str(state.as_ref().map_or_else(String::new,|e|e.procedure.to_owned())),
            "errfile"=>V::Str(state.as_ref().map_or_else(String::new,|e|e.file.to_owned())),
            "err"=>V::Integer(state.as_ref().map_or(0,|e|e.number)),
            "erl"=>V::Integer(state.as_ref().map_or(0,|e|i32::try_from(e.line).unwrap_or(i32::MAX))),
            "error"|"error$"=>V::Str(state.as_ref().map_or_else(String::new,|e|e.description.clone())),
            _=>unreachable!("unknown error builtin"),
        }
    })
}
