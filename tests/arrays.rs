use std::{fs,path::PathBuf,process::Command,time::{SystemTime,UNIX_EPOCH}};
#[test]
fn arrays_native_regression(){
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/arrays.xps");
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),include_str!("arrays.expected").replace("\r\n","\n"));
}
#[test]
fn invalid_array_syntax(){
    for s in ["Dim a(1,1,1,1,1,1,1,1,1) As Long","Dim a(1 To) As Long","Dim a(1,) As Long","Dim a(1) As Long\nDim a As Long","Dim a As Long\nDim a(1) As Long","ReDim a(1)","Dim a() As Long\nReDim a()","Dim a() As Long\nReDim a(1) As String","Dim a As Long\na(0)=1","Dim a(1) As Long\na()=1","Dim a(1) As Long\nPrint a()","Dim a(1) As Long\nFor a=1 To 2\nNext","Dim a(1) As Long\na=3","Erase x","Dim a(1) As Long\nCall a(0)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\n{s}\nEnd Sub\n")).is_err(),"{s}");
    }
    for header in ["Option Base 2","Option Base 1\nOption Base 0"]{
        assert!(xpscriptext::compile(&format!("{header}\nSub Main()\nEnd Sub\n")).is_err(),"{header}");
    }
}
#[test]
fn arrays_error_locations_and_resume(){
    let dir=std::env::temp_dir().join(format!("xps-arrays-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    struct Cleanup(PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    fs::write(dir.join("worker.xps"),"Sub Worker()\nDim a(2) As Long\n\nPrint a(3)\nEnd Sub\n").unwrap();
    let source=dir.join("main.xps");
    fs::write(&source,"Include \"worker.xps\"\nSub Main()\nDim a(2) As Long\nDim index As Long\nindex=3\nOn Error GoTo Handler\na(index)=42\nPrint a(2)\nPrint LBound(a)\nOn Error Resume Next\nCall Worker()\nPrint ErrFunc() & \"|\" & ErrFile() & \"|\" & CStr(Erl())\nExit Sub\nHandler:\nPrint Err()\nPrint Erl()\nindex=2\nResume\nEnd Sub\n").unwrap();
    for debug in [false,true]{
        let mut cmd=Command::new(env!("CARGO_BIN_EXE_xpscriptext"));cmd.arg("run").arg(&source);
        if debug{cmd.arg("--debug");}
        let out=cmd.output().unwrap();
        assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"9\n7\n42\n0\nWorker|worker.xps|4\n");
    }
}
