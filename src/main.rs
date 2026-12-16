use std::{env, fs, path::{Path, PathBuf}, process::{Command, ExitCode}, time::{SystemTime, UNIX_EPOCH}};

use xpscriptext::debug;

struct Temp(PathBuf, bool);
impl Temp {
    fn new() -> Result<Self, String> {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_nanos();
        let path = env::temp_dir().join(format!("xpscriptext-{}-{stamp}", std::process::id()));
        let mut builder=fs::DirBuilder::new();
        #[cfg(unix)] { use std::os::unix::fs::DirBuilderExt; builder.mode(0o700); }
        builder.create(&path).map_err(|e| e.to_string())?;
        Ok(Self(path,false))
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        if self.1 {
            use std::io::Write;
            let _=writeln!(std::io::stderr().lock(),"[xps debug] retained generated source directory: {}",self.0.display());
        }else{let _=fs::remove_dir_all(&self.0);}
    }
}

fn split_args(s: &str) -> Result<Vec<String>, String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut quotes = false;
    for c in s.chars() {
        if c == '"' { quotes = !quotes; }
        else if c.is_whitespace() && !quotes {
            if !current.is_empty() { args.push(std::mem::take(&mut current)); }
        } else { current.push(c); }
    }
    if quotes { return Err("--Args contains an unmatched quote".into()); }
    if !current.is_empty() { args.push(current); }
    Ok(args)
}
fn execute() -> Result<i32, String> {
    let mut args = env::args().skip(1).peekable();
    let mut debug_mode=false;
    if args.peek().is_some_and(|s|s=="--debug"){args.next();debug_mode=true;}
    if args.peek().map(String::as_str) == Some("symbols") {
        if debug_mode{return Err("--debug is supported for compile, run and validate".into());}
        args.next();
        let mut search = String::new();
        let mut format = "text".to_string();
        while let Some(a) = args.next() {
            match a.as_str() {
                "--search" => search = args.next().ok_or("missing search term")?,
                "--result-format" => format = args.next().ok_or("missing result format")?,
                _ => return Err(format!("unexpected symbols option: {a}")),
            }
        }
        if format == "json" { println!("{}", xpscriptext::builtins::json(&search)); }
        else if format == "text" {
            for b in xpscriptext::builtins::BUILTINS.iter().filter(|b| b.name.to_ascii_lowercase().contains(&search.to_ascii_lowercase())) {
                println!("{}({}) As {}: {}", b.name, b.parameters, b.returns, b.description);
            }
            for &(name,syntax,_,description,_,_) in xpscriptext::builtins::ARRAY_SYMBOLS {
                if name.to_ascii_lowercase().contains(&search.to_ascii_lowercase()){println!("{syntax}: {description}");}
            }
            for &(name,syntax,_,description,_) in xpscriptext::builtins::SELECT_SYMBOLS {
                if name.to_ascii_lowercase().contains(&search.to_ascii_lowercase()){println!("{syntax}: {description}");}
            }
            if xpscriptext::builtins::INCLUDE_DIRECTIVE.to_ascii_lowercase().contains(&search.to_ascii_lowercase()) {
                println!("{}: {}",xpscriptext::builtins::INCLUDE_SYNTAX,xpscriptext::builtins::INCLUDE_DESCRIPTION);
            }
            if xpscriptext::builtins::CHARSET_DIRECTIVE.to_ascii_lowercase().contains(&search.to_ascii_lowercase()) {
                println!("{}: {}",xpscriptext::builtins::CHARSET_SYNTAX,xpscriptext::builtins::CHARSET_DESCRIPTION);
            }
        } else { return Err("symbols --result-format must be text or json".into()); }
        return Ok(0);
    }

    if args.peek().is_none() || matches!(args.peek().map(String::as_str), Some("--help" | "-h")) {
        println!("xpscriptext compile SOURCE [-o OUTPUT] [--debug]\nxpscriptext run SOURCE [--Args \"arg1 arg2\"] [--debug]\nxpscriptext validate SOURCE [--debug]\nxpscriptext symbols [--search TEXT] [--result-format text|json]");
        return Ok(0);
    }
    let cmd = if matches!(args.peek().map(String::as_str), Some("compile" | "run" | "validate")) { args.next().unwrap() } else { "compile".into() };
    let mut source = None;
    let mut output = None;
    let mut program_args = Vec::new();
    let mut args_seen = false;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--debug" if !debug_mode => debug_mode=true,
            "-o" | "--output" if cmd == "compile" && output.is_none() => {
                output = Some(PathBuf::from(args.next().ok_or("missing output path")?));
            }
            a if a.eq_ignore_ascii_case("--args") && cmd == "run" && !args_seen => {
                args_seen = true;
                program_args = split_args(&args.next().ok_or("--Args requires one quoted string")?)?;
            }
            a if !a.starts_with('-') && source.is_none() => { source = Some(PathBuf::from(a)); }
            _ => return Err(format!("unsupported or unexpected argument: {a}")),
        }
    }
    let source = source.ok_or("missing source path")?;
    if debug_mode{debug::install_compiler_panic_hook();}
    debug::with_enabled(debug_mode,||run_command(&cmd,source,output,program_args))
}
// Generated programs are built directly by rustc, outside Cargo's release profile.
fn native_compiler(compiler:std::ffi::OsString,validate:bool,debug_mode:bool)->Command{
    let mut command=Command::new(compiler);
    command.args(["--edition=2021","--crate-name=xps_app",
        "-C","opt-level=3","-C","lto=fat","-C","codegen-units=1","-C","overflow-checks=yes"]);
    if validate{command.arg("--emit=metadata");}
    if debug_mode{command.args(["-C","debuginfo=2"]);}
    command
}
fn run_command(cmd:&str,source:PathBuf,output:Option<PathBuf>,program_args:Vec<String>)->Result<i32,String>{
    debug::trace(format_args!("command {cmd}; source {}",source.display()));
    let code = xpscriptext::compile_file(&source)?;
    let mut temp = Temp::new().map_err(debug::diagnostic)?;
    let generated = temp.0.join("generated.rs");
    fs::write(&generated, code).map_err(|e|debug::diagnostic(format!("{}: {e}",generated.display())))?;
    let executable = temp.0.join(if cfg!(windows) { "app.exe" } else { "app" });
    let compiler = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    debug::trace(format_args!("native compiler {:?}; generated Rust {}",compiler,generated.display()));
    let mut rustc = native_compiler(compiler,cmd=="validate",debug::enabled());
    // Preserve the actual Rust input only when an opt-in native build fails.
    temp.1=debug::enabled();
    let start=std::time::Instant::now();
    let status = rustc.arg(&generated).arg("-o").arg(&executable).status().map_err(|e|debug::diagnostic(format!("rustc: {e}")))?;
    debug::trace(format_args!("rustc {status} after {:?}",start.elapsed()));
    if !status.success() { return Err(debug::diagnostic("native compilation failed")); }
    temp.1=false;
    if cmd == "validate" { println!("Validation succeeded"); return Ok(0); }
    if cmd == "run" {
        debug::trace("executing native program");
        let status = Command::new(&executable).args(program_args).status().map_err(|e|debug::diagnostic(e.to_string()))?;
        debug::trace(format_args!("native program {status}"));
        // Script errors exit 1. Retain generated source for abnormal native failures.
        temp.1=debug::enabled()&&!status.success()&&status.code()!=Some(1);
        return Ok(status.code().unwrap_or(1));
    }
    let out = output.unwrap_or_else(|| {
        let mut p = source.with_extension("");
        if cfg!(windows) { p.set_extension("exe"); }
        p
    });
    let canonical = fs::canonicalize(&source).map_err(|e| e.to_string())?;
    if out == source || fs::canonicalize(&out).ok().as_ref() == Some(&canonical) { return Err("output must not overwrite source".into()); }
    publish(&executable, &out)?;
    println!("{}", out.display());
    Ok(0)
}
fn publish(from: &Path, to: &Path) -> Result<(), String> {
    // Refuse existing outputs in this milestone; avoids truncating source through hard links.
    let mut dest = fs::OpenOptions::new().write(true).create_new(true).open(to).map_err(|e| format!("{}: {e}", to.display()))?;
    let result = (|| -> std::io::Result<()> {
        std::io::copy(&mut fs::File::open(from)?, &mut dest)?;
        fs::set_permissions(to, fs::metadata(from)?.permissions())?;
        Ok(())
    })();
    drop(dest);
    if let Err(e) = result { let _ = fs::remove_file(to); return Err(e.to_string()); }
    Ok(())
}
fn main() -> ExitCode {
    match execute() {
        Ok(code) => { if code == 0 { ExitCode::SUCCESS } else { std::process::exit(code) } }
        Err(e) => { eprintln!("xpscriptext: {e}"); ExitCode::FAILURE }
    }
}
#[cfg(test)]
mod tests {
    #[test] fn native_release_policy(){
        for validate in [false,true]{
            for debug in [false,true]{
                let command=super::native_compiler("rustc".into(),validate,debug);
                let args=command.get_args().map(|a|a.to_str().unwrap()).collect::<Vec<_>>();
                for option in ["opt-level=3","lto=fat","codegen-units=1","overflow-checks=yes"]{
                    assert!(args.windows(2).any(|p|p==["-C",option]),"{option}: {args:?}");
                }
                assert_eq!(args.contains(&"--emit=metadata"),validate);
                assert_eq!(args.contains(&"debuginfo=2"),debug);
            }
        }
    }
    #[test] fn args_reference_split() {
        assert_eq!(super::split_args("first \"second value\"").unwrap(), ["first", "second value"]);
        assert!(super::split_args("\"oops").is_err());
    }
}
