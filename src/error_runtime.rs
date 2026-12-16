// Typed script exceptions are transported by unwinding native frames.
// Only ScriptError is recoverable; unexpected Rust panics are never normalized.
#[derive(Clone,Debug)]
struct ScriptError {
    number:i32,
    description:String,
    procedure:&'static str,
    line:usize,
}
std::thread_local! {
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
        11=>"Division by zero",13=>"Type mismatch",53=>"File not found",
        55=>"File already open",62=>"Input past end of file",
        _=>return format!("XPScript error {number}"),
    }.into()
}
fn script_error(number:i32,description:impl Into<String>)->! {
    let (procedure,line)=SOURCE_SITE.with(|s|s.get());
    std::panic::resume_unwind(Box::new(ScriptError{number,description:description.into(),procedure,line}))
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
        eprintln!("XPScript error {} at {}:{}: {}",error.number,error.procedure,error.line,error.description);
        std::process::exit(1);
    }
}


// Each procedure invocation owns its handler state. An active handler cannot catch itself.
#[derive(Default)]
struct ErrorContext {
    handlers:std::collections::HashMap<i32,usize>,
    active:bool,
}
impl ErrorContext {
    fn set(&mut self,number:i32,target:Option<usize>) {
        match target {
            Some(target)=>{self.handlers.insert(number,target);}
            None if number==0=>self.handlers.clear(),
            None=>{self.handlers.remove(&number);}
        }
    }
    fn capture(&mut self,error:&ScriptError)->Option<usize> {
        if self.active{return None;}
        let target=self.handlers.get(&error.number).or_else(||self.handlers.get(&0)).copied()?;
        self.active=true;
        Some(target)
    }
}
