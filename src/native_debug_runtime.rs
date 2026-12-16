// Installed only in debug-generated executables. Typed ScriptError unwinds bypass panic hooks.
fn install_native_debug_hook(){
    std::panic::set_hook(Box::new(|info|{
        use std::io::Write;
        let (procedure,id)=SOURCE_SITE.with(|s|s.get());
        let (file,line)=SOURCE_FILES.iter().find(|(_,first,count)|id>=*first&&id-*first<*count)
            .map_or(("",id),|(file,first,_)|(*file,id-*first+1));
        let _=writeln!(std::io::stderr().lock(),
            "[xps debug] unexpected native Rust panic: {info}\n[xps debug] XPScript origin: {procedure} at {file}:{line}\n{}",
            std::backtrace::Backtrace::force_capture());
    }));
}
