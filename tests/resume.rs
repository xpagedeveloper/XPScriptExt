use std::{fs,process::Command,time::{SystemTime,UNIX_EPOCH}};
#[test]
fn resume_native_regression() {
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/error-resume.xps");
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"5\n1\nnested handler\n12\n2\n3\ncall caught\ncall continued\nlabel resumed\nwork resumed\ngosub returned\nauto next\ncallee next\nif skipped\nwhile skipped\ndo body\ndo continued\nfor skipped\ndone\n");
}
#[test]
fn resume_error_paths() {
    let dir=std::env::temp_dir().join(format!("xps-resume-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    let source=dir.join("resume.xps");
    for (program,stdout,error) in [
        ("Sub Main()\nResume\nEnd Sub\n","",Some("XPScript error 20")),
        ("Sub Main()\nOn Error Resume Next\nError 5\nOn Error GoTo 0\nError 123\nEnd Sub\n","",Some("XPScript error 123")),
        ("Sub Main()\nDim n As Long\nOn Error GoTo H\nIf n = 0 Then Error 5\nPrint \"retried\"\nExit Sub\nH:\nn = 1\nResume 0\nEnd Sub\n","retried\n",None),
        ("Sub Main()\nOn Error GoTo H\nError 5\nError 5\nPrint \"twice\"\nExit Sub\nH:\nPrint \"caught\"\nResume Next\nEnd Sub\n","caught\ncaught\ntwice\n",None),
        ("Sub Main()\nOn Error Resume Next\nOn Error GoTo H\nError 5\nPrint \"wrong\"\nH:\nPrint \"goto\"\nEnd Sub\n","goto\n",None),
        ("Sub Main()\nOn Error GoTo H\nOn Error Resume Next\nError 5\nPrint \"next\"\nExit Sub\nH:\nPrint \"wrong\"\nEnd Sub\n","next\n",None),
        ("Sub Main()\nOn Error GoTo H\nDim i As Byte\nFor i = 255 To 256\nPrint i\nNext\nPrint \"continued\"\nExit Sub\nH:\nPrint \"overflow\"\nResume Next\nEnd Sub\n","255\noverflow\ncontinued\n",None),
        ("Sub Main()\nOn Error GoTo H\nError 5\nH:\nOn Error GoTo 0\nResume Next\nEnd Sub\n","",Some("XPScript error 20")),
    ] {
        fs::write(&source,program).unwrap();
        let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&source).output().unwrap();
        assert_eq!(out.status.success(),error.is_none(),"{program}: {}",String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),stdout,"{program}");
        if let Some(message)=error {assert!(String::from_utf8_lossy(&out.stderr).contains(message),"{program}: {}",String::from_utf8_lossy(&out.stderr));}
    }
}
#[test]
fn invalid_resume_syntax() {
    for s in ["Resume missing","Resume 1","Resume Next extra","On Error Resume","On Error Resume Next extra"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\n{s}\nEnd Sub\n")).is_err(),"{s}");
    }
}
