#[test]
fn constants_native() {
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/constants.xps");
    let out=std::process::Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"42\n42\nhello\nTrue\n2147483648\n");
}
#[test]
fn invalid_constants(){
    for s in ["Const x=1\nx=2","Const x=1\nDim x As Long","Dim x As Long\nConst x=1","Const x=1\nFor x=1 To 2\nNext","Const x As Byte=256","Const x=Rnd()","Const x=y","Const x=1\nConst x=2","On Error Resume Next\nConst x=1\nx=2"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\n{s}\nEnd Sub\n")).is_err(),"{s}");
    }
}
