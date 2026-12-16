use std::{fs,process::Command,time::{SystemTime,UNIX_EPOCH}};
#[test]
fn handler_native_regression() {
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/error-handlers.xps");
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"specific\ngeneral fallback\nlocal handler\nlocal handler\ninner handler\nouter handler\n");
}
#[test]
fn handler_native_paths() {
    let dir=std::env::temp_dir().join(format!("xps-handler-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    let source=dir.join("handler.xps");
    for (program,stdout,error) in [
        ("Function F() As Long\nError 123\nEnd Function\nSub Main()\nOn Error GoTo H\nPrint F()\nPrint \"wrong\"\nH:\nPrint \"caught\"\nEnd Sub\n","caught\n",None),
        ("Sub Main()\nOn Error GoTo H\nOn Error GoTo 0\nError 123\nH:\nPrint \"wrong\"\nEnd Sub\n","",Some("XPScript error 123 at main:4:")),
        ("Sub Main()\nOn Error 7 GoTo H\nError 8\nH:\nPrint \"wrong\"\nEnd Sub\n","",Some("XPScript error 8 at main:3:")),
        ("Sub Main()\nOn Error GoTo H\nError 1\nH:\nError 2\nEnd Sub\n","",Some("XPScript error 2 at main:5:")),
        ("Sub Main()\nOn Error GoTo H\nFor i = 1 To 2\nNext\nH:\nEnd Sub\n","",Some("undeclared For variable i")),
        ("Sub F(ByVal n As Long)\nIf n = 0 Then Error 70\nOn Error GoTo H\nCall F(n - 1)\nExit Sub\nH:\nPrint n\nError 70\nEnd Sub\nSub Main()\nOn Error GoTo H\nCall F(2)\nExit Sub\nH:\nPrint \"done\"\nEnd Sub\n","1\n2\ndone\n",None),
        ("Sub Main()\nDim i As Long\nOn Error GoTo H\nFor i = 1 To 3\nIf i = 2 Then Error 123\nNext\nExit Sub\nH:\nPrint i\nEnd Sub\n","2\n",None),
        ("Sub Main()\nOn Error GoTo H\nPrint 1 / 0\nH:\nPrint \"division caught\"\nEnd Sub\n","division caught\n",None),
    ] {
        fs::write(&source,program).unwrap();
        let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&source).output().unwrap();
        assert_eq!(out.status.success(),error.is_none(),"{program}: {}",String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),stdout,"{program}");
        if let Some(message)=error {assert!(String::from_utf8_lossy(&out.stderr).contains(message),"{program}: {}",String::from_utf8_lossy(&out.stderr));}
    }
}
#[test]
fn invalid_handler_targets() {
    for s in ["On Error GoTo missing","On Error 7 GoTo missing","On Error GoTo","On Error GoTo 1","On Error","On Error GoTo H\nIf True Then\nH:\nEnd If"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\n{s}\nEnd Sub\n")).is_err(),"{s}");
    }
}
