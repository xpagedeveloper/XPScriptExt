use std::{fs,path::PathBuf,process::Command,time::{SystemTime,UNIX_EPOCH}};
#[test]
fn array_values_native_regression(){
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/array-values.xps");
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),include_str!("array-values.expected").replace("\r\n","\n"));
}
#[test]
fn invalid_array_values(){
    for s in [
        "Dim a(1) As Long\nDim b(1) As String\na=b",
        "Dim a(1) As Long\nDim b As Long\na=b",
        "Dim a(1) As Long\nCall Touch(a)",
        "Dim a(1) As Long\nCall RefString(a(0))",
        "Dim a(1) As Long\nForAll item In a\nEnd For",
        "Dim a(1) As Long\nDim item As Long\nForAll item In a\nEnd ForAll",
        "Dim a(1) As Long\nForAll item In a\nEnd ForAll\nPrint item",
        "Exit ForAll",
        "Dim a(1) As Long\nIf True Then ForAll item In a\nEnd ForAll",
    ]{
        let code=format!("Sub Touch(values() As String)\nEnd Sub\nSub RefString(value As String)\nEnd Sub\nSub Main()\n{s}\nEnd Sub\n");
        assert!(xpscriptext::compile(&code).is_err(),"{s}");
    }
}
#[test]
fn forall_resume_and_byref_origin(){
    let dir=std::env::temp_dir().join(format!("xps-array-values-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    struct Cleanup(PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    fs::write(dir.join("worker.xps"),"Sub Worker(ByRef value As Long)\nvalue=value+10\nError 71, \"worker\"\nEnd Sub\n").unwrap();
    let source=dir.join("main.xps");
    fs::write(&source,"Include \"worker.xps\"\nSub Main()\nDim a(1 To 3) As Long\na(1)=1\na(2)=2\na(3)=3\nOn Error GoTo Handler\nForAll item In a\nCall Worker(a(item))\nGoSub ShowValue\nEnd ForAll\nExit Sub\nHandler:\nPrint ErrFunc() & \"|\" & ErrFile() & \"|\" & CStr(Erl())\nResume Next\nShowValue:\nPrint itemValue(a)\nReturn\nEnd Sub\nFunction itemValue(ByVal a() As Long) As Long\nitemValue=a(1)+a(2)+a(3)\nEnd Function\n").unwrap();
    for debug in [false,true]{
        let mut cmd=Command::new(env!("CARGO_BIN_EXE_xpscriptext"));cmd.arg("run").arg(&source);
        if debug{cmd.arg("--debug");}
        let out=cmd.output().unwrap();
        assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"Worker|worker.xps|3\n16\nWorker|worker.xps|3\n26\nWorker|worker.xps|3\n36\n");
    }
}
#[test]
fn byref_subscripts_are_evaluated_once(){
    let source=r#"Function Index(ByRef count As Long) As Long
count=count+1
Index=0
End Function
Sub Mutate(ByRef x As Long)
x=x+1
x=x+1
End Sub
Sub Main()
Dim a(0) As Long
Dim count As Long
Call Mutate(a(Index(count)))
Print count
Print a(0)
End Sub
"#;
    let generated=xpscriptext::compile(source).unwrap();
    assert!(generated.contains("element_slot(get(&v_a),vec![p_index(v_count.clone())],T::Long)"));
}
