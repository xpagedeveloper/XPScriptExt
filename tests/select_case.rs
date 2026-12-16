use std::{fs,path::PathBuf,process::Command,time::{SystemTime,UNIX_EPOCH}};
#[test]
fn select_native_regression(){
    let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/select-case.xps");
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(path).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),include_str!("select-case.expected").replace("\r\n","\n"));
}
#[test]
fn invalid_select_syntax(){
    for s in ["Select 1\nEnd Select","Select Case\nEnd Select","Select Case 1\nPrint 1\nEnd Select","Select Case 1\nCase\nEnd Select","Select Case 1\nCase 1,\nEnd Select","Select Case 1\nCase Is 1\nEnd Select","Select Case 1\nCase 1 To\nEnd Select","Select Case 1\nCase Else\nCase 1\nEnd Select","Select Case 1\nCase Else\nCase Else\nEnd Select","Select Case 1\nEnd If","Case 1","End Select","If True Then Select Case 1\nEnd Select","Select Case 1\nCase missing\nEnd Select","Select Case 1\nCase 1\nDim inner As Long\nEnd Select\nPrint inner"]{
        assert!(xpscriptext::compile(&format!("Sub Main()\n{s}\nEnd Sub\n")).is_err(),"{s}");
    }
}
#[test]
fn select_error_origin_and_recovery(){
    let dir=std::env::temp_dir().join(format!("xps-select-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    struct Cleanup(PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    fs::write(dir.join("worker.xps"),"Sub Worker()\nSelect Case 1\nCase 1 / 0\nPrint \"wrong\"\nEnd Select\nEnd Sub\n").unwrap();
    let source=dir.join("main.xps");
    fs::write(&source,"Include \"worker.xps\"\nSub Main()\nOn Error Resume Next\nCall Worker()\nPrint ErrFunc() & \"|\" & ErrFile() & \"|\" & CStr(Erl())\nSelect Case 1\nCase 1 / 0\nPrint \"wrong\"\nEnd Select\nPrint ErrFunc() & \"|\" & ErrFile() & \"|\" & CStr(Erl())\nEnd Sub\n").unwrap();
    for debug in [false,true]{
        let mut command=Command::new(env!("CARGO_BIN_EXE_xpscriptext"));
        command.arg("run").arg(&source);
        if debug{command.arg("--debug");}
        let out=command.output().unwrap();
        assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"Worker|worker.xps|3\nMain|main.xps|7\n");
    }
}
