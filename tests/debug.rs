use std::{fs,path::{Path,PathBuf},process::{Command,Output},time::{SystemTime,UNIX_EPOCH}};
use xpscriptext::{compile_file,debug};
struct Temp(PathBuf);
impl Temp {
    fn new()->Self {
        let path=std::env::temp_dir().join(format!("xps-debug-test-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&path).unwrap();Self(path)
    }
}
impl Drop for Temp {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
fn cli()->Command{Command::new(env!("CARGO_BIN_EXE_xpscriptext"))}
fn stderr(out:&Output)->String{String::from_utf8_lossy(&out.stderr).replace("\r\n","\n")}
fn text(out:&Output)->String{String::from_utf8_lossy(&out.stdout).replace("\r\n","\n")}
fn normal_diagnostics(out:&Output)->String{
    stderr(out).lines().filter(|l|!l.starts_with("[xps debug]")).collect::<Vec<_>>().join("\n")
}
#[test]
fn debug_preserves_script_error_semantics(){
    let dir=Temp::new();
    fs::write(dir.0.join("worker.xps"),"Function Worker() As Long\n    ' comment\n\n    Error 71, \"included failure\"\nEnd Function\n").unwrap();
    let source=dir.0.join("main.xps");
    fs::write(&source,"Include \"worker.xps\"\nSub Main()\n    Dim divisor As Long\n    Dim value As Long\n    On Error GoTo Handler\n    value = 10 / divisor\n    Print value\n    On Error Resume Next\n    Print Worker()\n    Print Err() & \"|\" & Error$ & \"|\" & ErrFunc() & \"|\" & ErrFile() & \"|\" & Erl()\n    On Error GoTo 0\n    Error 72, \"uncaught\"\n    Exit Sub\nHandler:\n    Print Err()\n    divisor = 2\n    Resume\nEnd Sub\n").unwrap();
    let plain=cli().arg("run").arg(&source).output().unwrap();
    let traced=cli().args(["--debug","run"]).arg(&source).output().unwrap();
    assert_eq!(plain.status.code(),Some(1));
    assert_eq!(plain.status.code(),traced.status.code());
    assert_eq!(text(&plain),"11\n5\n71|included failure|Worker|worker.xps|4\n");
    assert_eq!(plain.stdout,traced.stdout);
    assert!(!stderr(&plain).contains("irrefutable"),"{}",stderr(&plain));
    assert!(!stderr(&traced).contains("irrefutable"),"{}",stderr(&traced));
    assert_eq!(normal_diagnostics(&plain),normal_diagnostics(&traced));
    assert!(!stderr(&plain).contains("[xps debug]"));
    assert!(stderr(&traced).contains("procedure Main: CFG lowering"));
    assert!(stderr(&traced).contains("worker.xps"));
    assert!(stderr(&traced).contains("XPScript error 72 at main:12: uncaught"));
    assert!(!stderr(&traced).contains("Rust panic"));
    let plain_validation=cli().arg("validate").arg(&source).output().unwrap();
    let traced_validation=cli().arg("validate").arg(&source).arg("--debug").output().unwrap();
    assert!(plain_validation.status.success()&&traced_validation.status.success());
    assert_eq!(plain_validation.stdout,traced_validation.stdout);
}
#[test]
fn debug_reports_actual_frontend_rust_locations(){
    let dir=Temp::new();let source=dir.0.join("invalid.xps");
    for (program,rust_site,diagnostic) in [
        ("Sub Main()\nPrint @\nEnd Sub\n","src/lexer.rs:","unsupported character"),
        ("Sub Main()\nIf True\nEnd If\nEnd Sub\n","src/parser.rs:","expected then"),
        ("Sub Main()\nPrint missing\nEnd Sub\n","src/codegen.rs:","undeclared variable missing"),
        ("Sub Main()\nGoTo missing\nEnd Sub\n","src/codegen/flow.rs:","unknown label missing"),
        ("Include \"missing.xps\"\nSub Main()\nEnd Sub\n","src/source.rs:","missing.xps"),
    ] {
        fs::write(&source,program).unwrap();
        let plain=cli().arg("validate").arg(&source).output().unwrap();
        let traced=cli().args(["validate","--debug"]).arg(&source).output().unwrap();
        assert_eq!(plain.status.code(),Some(1));
        assert_eq!(traced.status.code(),Some(1));
        assert_eq!(plain.stdout,traced.stdout);
        assert_eq!(normal_diagnostics(&plain),normal_diagnostics(&traced));
        let message=stderr(&traced).replace('\\',"/");
        assert!(message.lines().any(|line|line.starts_with("[xps debug]")&&line.contains(rust_site)&&line.contains("error:")&&line.contains(diagnostic)),"{program}: {message}");
    }
}
#[test]
fn debug_retains_generated_source_when_native_compiler_cannot_start(){
    let dir=Temp::new();let source=dir.0.join("main.xps");
    fs::write(&source,"Sub Main()\nPrint 42\nEnd Sub\n").unwrap();
    let plain=cli().arg("validate").arg(&source).env("RUSTC",dir.0.join("missing-rustc")).output().unwrap();
    let traced=cli().args(["validate","--debug"]).arg(&source).env("RUSTC",dir.0.join("missing-rustc")).output().unwrap();
    assert_eq!(plain.status.code(),Some(1));
    assert_eq!(traced.status.code(),Some(1));
    assert_eq!(normal_diagnostics(&plain),normal_diagnostics(&traced));
    let message=stderr(&traced);
    let retained=message.lines().find_map(|l|l.strip_prefix("[xps debug] retained generated source directory: ")).expect("retained source directory");
    let path=PathBuf::from(retained);
    assert_eq!(path.parent(),Some(std::env::temp_dir().as_path()));
    assert!(path.file_name().unwrap().to_string_lossy().starts_with("xpscriptext-"));
    let _cleanup=Temp(path.clone());
    let generated=fs::read_to_string(path.join("generated.rs")).unwrap();
    assert!(generated.contains("install_native_debug_hook(); run_program(p_main)"));
    assert!(message.contains("rustc:"));
}
fn rustc(source:&Path,out:&Path)->Output{
    Command::new(std::env::var_os("RUSTC").unwrap_or_else(||"rustc".into()))
        .args(["--edition=2021","--crate-name=xps_debug_test","-C","debuginfo=2"])
        .arg(source).arg("-o").arg(out).output().unwrap()
}
#[test]
fn native_panic_is_not_converted_to_a_script_error(){
    let dir=Temp::new();let source=dir.0.join("main.xps");
    fs::write(&source,"Sub Main()\nOn Error Resume Next\nPrint \"wrong\"\nEnd Sub\n").unwrap();
    let original=compile_file(&source).unwrap();
    assert!(!original.contains("fn install_native_debug_hook"));
    let code=debug::with_enabled(true,||compile_file(&source)).unwrap();
    assert!(!debug::enabled());
    assert!(code.contains("set_source_line(3);"));
    // Test-only fault injection into generated Rust, never a public compiler option.
    let code=code.replacen("set_source_line(3);","set_source_line(3); panic!(\"native diagnostic fixture\");",1);
    let generated=dir.0.join("generated.rs");fs::write(&generated,&code).unwrap();
    let executable=dir.0.join(if cfg!(windows){"app.exe"}else{"app"});
    let compiled=rustc(&generated,&executable);
    assert!(compiled.status.success(),"{}",stderr(&compiled));
    let out=Command::new(&executable).output().unwrap();
    assert!(!out.status.success());
    assert!(out.stdout.is_empty(),"unexpected native failure was swallowed");
    let err=stderr(&out);
    assert!(err.contains("unexpected native Rust panic")&&err.contains("native diagnostic fixture")&&err.contains("generated.rs:")&&err.contains("XPScript origin: Main at main.xps:3"),"{err}");
    assert!(!err.contains("XPScript error "),"{err}");
    // Verify real rustc diagnostics contain the precise generated source line.
    fs::write(&generated,"fn main() {\n    compile_error!(\"native compiler fixture\");\n}\n").unwrap();
    let failed=rustc(&generated,&executable);
    assert!(!failed.status.success());
    let err=stderr(&failed);
    assert!(err.contains("native compiler fixture")&&err.contains("generated.rs:2:"),"{err}");
}

#[test]
fn debug_preserves_module_initialization_entry(){
    let source="Dim values(2) As Long\nSub Main()\nPrint values(0)\nEnd Sub\n";
    let plain=xpscriptext::compile(source).unwrap();
    let traced=debug::with_enabled(true,||xpscriptext::compile(source)).unwrap();
    assert!(plain.contains("run_program(|| { initialize_modules(); p_main(); })"));
    assert!(traced.contains("install_native_debug_hook(); run_program(|| { initialize_modules(); p_main(); })"));
    for code in [&plain,&traced]{
        assert!(code.contains("set_source_line(1); m_values.with(|_|());"));
    }
}
