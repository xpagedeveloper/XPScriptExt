//! Opt-in compiler diagnostics. The normal Result and script error contracts are unchanged.
use std::{cell::Cell,fmt::Display,io::Write,panic::Location};
thread_local! {static ENABLED:Cell<bool>=const {Cell::new(false)};}
pub fn enabled()->bool{ENABLED.with(Cell::get)}
pub fn with_enabled<T>(enabled:bool,f:impl FnOnce()->T)->T{
    struct Reset(bool);
    impl Drop for Reset {fn drop(&mut self){ENABLED.with(|v|v.set(self.0));}}
    let _reset=Reset(ENABLED.with(|v|v.replace(enabled)));
    f()
}
#[track_caller]
pub fn trace(message:impl Display){
    if enabled(){
        let site=Location::caller();
        let _=writeln!(std::io::stderr().lock(),"[xps debug] {}:{}:{}: {message}",site.file(),site.line(),site.column());
    }
}
#[track_caller]
pub fn diagnostic(message:impl Into<String>)->String{
    let message=message.into();
    trace(format_args!("error: {message}"));
    message
}
pub fn install_compiler_panic_hook(){
    std::panic::set_hook(Box::new(|info|{
        let _=writeln!(std::io::stderr().lock(),"[xps debug] compiler Rust panic: {info}\n{}",std::backtrace::Backtrace::force_capture());
    }));
}
