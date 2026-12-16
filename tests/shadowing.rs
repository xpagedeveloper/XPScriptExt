#[test]
fn module_symbols_can_be_shadowed(){
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/shadowing.xps");
    for debug in [false,true]{
        let mut cmd=std::process::Command::new(env!("CARGO_BIN_EXE_xpscriptext"));
        cmd.arg("run").arg(&source);
        if debug{cmd.arg("--debug");}
        let out=cmd.output().unwrap();
        assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"local\n3\n4\n10\n5\n6\n20\n11\n1\nx\n2\n1\n2\nxx\n2\n2\n99\n8\n10\n21\n7\nmodule\n");
    }
}
#[test]
fn shadowed_constants_and_duplicate_locals_are_rejected(){
    for source in [
        "Const n=2\nSub Main()\nDim n As Long\nStatic values(n) As Long\nEnd Sub",
        "Const n=2\nSub Main()\nStatic values(n) As Long\nStatic n As Long\nEnd Sub",
        "Const n=2\nSub Main()\nDim n As Long\nConst N=3\nEnd Sub",
        "Dim n(2) As Long\nSub Main()\nDim n As Long\nPrint n(1)\nEnd Sub",
        "Const n=2\nSub Main()\nConst n=3\nn=4\nEnd Sub",
        "Dim n As Long\nSub Main()\nEnd Sub\nSub Work(n As Long)\nDim N As Long\nEnd Sub",
    ]{
        assert!(xpscriptext::compile(source).is_err(),"{source}");
    }
}
