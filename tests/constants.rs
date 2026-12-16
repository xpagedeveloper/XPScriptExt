#[test]
fn constants_native() {
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/constants.xps");
    let out=std::process::Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"42\n42\nhello\nTrue\n2147483648\n100\n-5\n0.3\n42\n42\n");
}
#[test]
fn invalid_constants(){
    for s in ["Const x=1\nx=2","Const x=1\nDim x As Long","Dim x As Long\nConst x=1","Const x=1\nFor x=1 To 2\nNext","Const x As Byte=256","Const x=Rnd()","Const x=y","Const x=1\nConst x=2","On Error Resume Next\nConst x=1\nx=2"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\n{s}\nEnd Sub\n")).is_err(),"{s}");
    }
}

#[test]
fn invalid_module_constants(){
    for s in ["Const x=1\nConst x=2\nSub Main()\nEnd Sub","Const x=1\nSub Main()\nx=2\nEnd Sub","Const x=1\nSub Main()\nDim x As Integer\nConst X=2\nEnd Sub","Const Main=1\nSub Main()\nEnd Sub","Const x=y\nSub Main()\nEnd Sub"] {
        assert!(xpscriptext::compile(s).is_err(),"{s}");
    }
}

#[test]
fn invalid_constant_expressions(){
    for s in ["Const x=1/0","Const x=9223372036854775807+1","Const x As Byte=200+100","Const x=Now()","Const x As Variant=1","Const x=Null","Dim v As Long\nConst x=v+1"]{
        assert!(xpscriptext::compile(&format!("Sub Main()\n{s}\nEnd Sub\n")).is_err(),"{s}");
    }
}
