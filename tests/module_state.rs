#[test]
fn shared_module_state(){
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/module-state.xps");
    for debug in [false,true] {
        let mut cmd=std::process::Command::new(env!("CARGO_BIN_EXE_xpscriptext"));
        cmd.arg("run").arg(&source);
        if debug{cmd.arg("--debug");}
        let out=cmd.output().unwrap();
        assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"0\n0\n2\n12\n13\n0.3\nshared\n16\n15\n8\n3\n0\n9\n");
    }
}
#[test]
fn invalid_module_declarations(){
    for s in ["Dim x As Long\nDim X As Integer\nSub Main()\nEnd Sub","Const x=1\nDim x As Long\nSub Main()\nEnd Sub","Dim Main As Long\nSub Main()\nEnd Sub","Dim x As Long\nSub Main()\nDim x As Long\nEnd Sub","Dim x As Long\nSub Main()\nOn Error Resume Next\nDim x As Long\nEnd Sub","Dim x(2 To 1) As Long\nSub Main()\nEnd Sub","Dim n As Long\nDim x(n) As Long\nSub Main()\nEnd Sub","Dim x(32768) As Long\nSub Main()\nEnd Sub","Dim x(32767,32767) As Long\nSub Main()\nEnd Sub","Dim x As Long\nSub Main()\nEnd Sub\nSub Worker(x As Long)\nEnd Sub"] {
        assert!(xpscriptext::compile(s).is_err(),"{s}");
    }
}
