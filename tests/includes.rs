use std::{fs,path::{Path,PathBuf},process::Command,time::{SystemTime,UNIX_EPOCH}};
use xpscriptext::{compile_file,charset::{Charset,encode_text}};

struct Fixture(PathBuf);
impl Fixture {
    fn new()->Self {
        let path=std::env::temp_dir().join(format!("xps-include-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn write(&self,name:&str,bytes:impl AsRef<[u8]>)->PathBuf {
        let p=self.0.join(name);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p,bytes).unwrap();
        p
    }
}
impl Drop for Fixture {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
fn cli()->Command{Command::new(env!("CARGO_BIN_EXE_xpscriptext"))}
fn stdout(out:std::process::Output)->String {
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap().replace("\r\n","\n")
}
fn quote_path(path:&Path)->String{path.to_str().unwrap().replace('"',"\"\"")}

#[test]
fn include_native_paths_and_error_origins() {
    let dir=Fixture::new();
    let helper=dir.write("lib/åäö worker.xps","Include \"nested/failure.xps\"\n\nSub MixedCaseWorker()\n    Error 71, \"worker\"\nEnd Sub");
    let nested="Function NestedFailure() As Long\r\n    ' comment\r\n\r\n    Dim n As Long\r\n    n = 1 / 0\r\nEnd Function\r\n";
    let mut bytes=vec![0xff,0xfe];bytes.extend(encode_text(nested,Charset::Utf16Le));
    let nested=dir.write("lib/nested/failure.xps",bytes);
    let fragment=dir.write("lib/fragment.xps","' fragment comment\n\nError 73, \"fragment\"\nPrint ErrFunc() & \"|\" & ErrFile() & \"|\" & CStr(Erl)");
    let root=dir.write("root.xps",format!(
        "Option Declare\nInclude \"lib/åäö worker.xps\" ' comment\nInclude \"{}\"\nInclude \"./lib/../lib/åäö worker.xps\"\n\nSub Main()\n    On Error Resume Next\n    Print \"[\" & ErrFunc() & \"]|[\" & ErrFile() & \"]|\" & CStr(Erl)\n    Print NestedFailure()\n    Print ErrFunc() & \"|\" & ErrFile() & \"|\" & CStr(Erl)\n    Call MixedCaseWorker()\n    Print ErrFunc() & \"|\" & ErrFile() & \"|\" & CStr(Erl)\n    Print 1 / 0\n    Print ErrFunc() & \"|\" & ErrFile() & \"|\" & CStr(Erl)\n    Include \"lib/fragment.xps\"\nEnd Sub\n",quote_path(&helper)));
    let expected="[]|[]|0\nNestedFailure|failure.xps|5\nMixedCaseWorker|åäö worker.xps|4\nMain|root.xps|13\nMain|fragment.xps|3\n";
    // Deliberately use a different working directory from the root source.
    assert_eq!(stdout(cli().current_dir(dir.0.join("lib")).arg("run").arg(&root).output().unwrap()),expected);
    assert!(stdout(cli().arg("validate").arg(&root).output().unwrap()).contains("Validation succeeded"));
    let exe=dir.0.join(if cfg!(windows){"app.exe"}else{"app"});
    stdout(cli().arg("compile").arg(&root).arg("-o").arg(&exe).output().unwrap());
    // The executable does not need its source files after compilation.
    for p in [root,helper,nested,fragment]{fs::remove_file(p).unwrap();}
    assert_eq!(stdout(Command::new(exe).output().unwrap()),expected);
}
#[test]
fn include_handler_resume_and_loop_sites() {
    let dir=Fixture::new();
    dir.write("worker.xps","Sub HandleHere()\nOn Error GoTo H\nDo\nPrint \"body\"\nLoop While 1 / 0 > 0\nExit Sub\nH:\nPrint ErrFunc() & \"|\" & ErrFile() & \"|\" & CStr(Erl)\nResume Next\nEnd Sub\n");
    let root=dir.write("root.xps","Include \"worker.xps\"\nSub Main()\nCall HandleHere()\nOn Error Resume Next\nIf False Then\nPrint \"wrong\"\nElseIf 1 / 0 > 0 Then\nPrint \"wrong\"\nEnd If\nPrint ErrFunc() & \"|\" & ErrFile() & \"|\" & CStr(Erl)\nEnd Sub\n");
    assert_eq!(stdout(cli().arg("run").arg(root).output().unwrap()),"body\nHandleHere|worker.xps|5\nMain|root.xps|7\n");
}
#[test]
fn include_errors_are_local_and_cycles_are_rejected() {
    let dir=Fixture::new();
    let root=dir.write("root.xps","' padding\n\nInclude \"missing.xps\"\nSub Main()\nEnd Sub\n");
    let e=compile_file(&root).unwrap_err();assert!(e.contains("root.xps(3)")&&e.contains("missing.xps"),"{e}");
    for (name,code,expected) in [
        ("direct.xps","Include \"direct.xps\"\n","Include cycle detected"),
        ("a.xps","Include \"b.xps\"\n","Include cycle detected"),
        ("malformed.xps","Include \"worker.xps\" extra\n","expected Include"),
        ("extension.xps","Include \"worker.txt\"\n","requires a .xps"),
        ("directory.xps","Include \"folder.xps\"\n","regular file"),
        ("invalid-encoding.xps","Include \"bad.xps\"\n","invalid UTF-8"),
    ] {
        dir.write("b.xps","Include \"a.xps\"\n");
        dir.write("bad.xps",[0xff]);
        fs::create_dir_all(dir.0.join("folder.xps")).unwrap();
        let p=dir.write(name,code);
        let e=compile_file(&p).unwrap_err();
        assert!(e.contains(expected),"{e}");
        if name=="a.xps"{assert!(e.contains("a.xps")&&e.contains("b.xps"),"{e}");}
    }
    dir.write("syntax.xps","Sub Broken()\n' padding\nPrint @\nEnd Sub\n");
    let root=dir.write("root.xps","Include \"syntax.xps\"\nSub Main()\nEnd Sub\n");
    let e=compile_file(&root).unwrap_err();assert!(e.contains("syntax.xps")&&e.contains("line 3"),"{e}");
    dir.write("syntax.xps","Sub Broken()\n' padding\nPrint missing\nEnd Sub\n");
    let e=compile_file(&root).unwrap_err();assert!(e.contains("syntax.xps(3)")&&e.contains("missing"),"{e}");
    dir.write("syntax.xps","Sub Broken()\n' padding\nError 7\nEnd Sub\n");
    let root=dir.write("root.xps","Include \"syntax.xps\"\nSub Main()\nCall Broken()\nEnd Sub\n");
    let out=cli().arg("run").arg(&root).output().unwrap();
    let err=String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success()&&err.contains("Source: syntax.xps:3"),"{err}");
    #[cfg(unix)] {
        std::os::unix::fs::symlink(&root,dir.0.join("alias.xps")).unwrap();
        fs::write(&root,"Include \"alias.xps\"\n").unwrap();
        assert!(compile_file(&root).unwrap_err().contains("Include cycle detected"));
    }
}
#[test]
fn include_and_error_symbol_metadata() {
    for name in ["ErrFunc","ErrFile"]{
        assert!(xpscriptext::builtins::find(name).is_some());
        assert!(xpscriptext::builtins::json(name).contains("\"returnType\":\"String\""));
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {name}(1)\nEnd Sub\n")).is_err());
    }
    assert!(xpscriptext::builtins::json("Include").contains("\"kind\":\"directive\""));
}
