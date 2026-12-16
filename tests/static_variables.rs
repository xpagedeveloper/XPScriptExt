#[test]
fn static_variables_persist(){
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/static-variables.xps");
    for debug in [false,true] {
        let mut cmd=std::process::Command::new(env!("CARGO_BIN_EXE_xpscriptext"));
        cmd.arg("run").arg(&source);
        if debug{cmd.arg("--debug");}
        let out=cmd.output().unwrap();
        assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"73\n1\n74\n1\n1\n2\n3\n4\n1\n3\n11\n2\n3\n12\n1\n2\n");
    }
}
#[test]
fn invalid_static_declarations(){
    for source in [
        "Static x As Long\nSub Main()\nEnd Sub",
        "Sub Main()\nStatic x As Long\nStatic X As Long\nEnd Sub",
        "Sub Main()\nStatic x As Long\nDim x As Long\nEnd Sub",
        "Sub Main()\nDim x As Long\nStatic x As Long\nEnd Sub",
        "Dim x As Long\nSub Main()\nStatic x As Long\nConst X=1\nEnd Sub",
        "Sub Main()\nEnd Sub\nSub Worker(x As Long)\nStatic x As Long\nEnd Sub",
        "Sub Main()\nIf True Then\nStatic x As Long\nEnd If\nStatic X As Long\nEnd Sub",
        "Sub Main()\nOn Error Resume Next\nIf True Then\nStatic x As Long\nEnd If\nDim X As Long\nEnd Sub",
        "Sub Main()\nStatic x(2 To 1) As Long\nEnd Sub",
        "Sub Main()\nDim n As Long\nStatic x(n) As Long\nEnd Sub",
        "Sub Main()\nPrint hidden\nEnd Sub\nSub Worker()\nStatic hidden As Long\nEnd Sub",
    ]{
        assert!(xpscriptext::compile(source).is_err(),"{source}");
    }
}

#[test]
fn static_procedure_modifiers(){
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/static-procedures.xps");
    for debug in [false,true] {
        let mut cmd=std::process::Command::new(env!("CARGO_BIN_EXE_xpscriptext"));
        cmd.arg("run").arg(&source);
        if debug{cmd.arg("--debug");}
        let out=cmd.output().unwrap();
        assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"1\n2\n6\n2\n4\n6\n5\n3\n4\n42\n0\n1\n3\n11\n2\n3\n12\n");
    }
}
#[test]
fn invalid_static_procedure_modifiers(){
    for source in [
        "Static Static Sub Main()\nEnd Sub",
        "Static Sub Main()\nDim x As Long\nStatic X As Long\nEnd Sub",
        "Static Sub Main()\nIf True Then\nDim x As Long\nEnd If\nDim X As Long\nEnd Sub",
        "Static Sub Main()\nOn Error Resume Next\nIf True Then\nDim x(2 To 1) As Long\nEnd If\nEnd Sub",
    ]{
        assert!(xpscriptext::compile(source).is_err(),"{source}");
    }
}

#[test]
fn invalid_local_constant_bounds(){
    for source in [
        "Sub Main()\nStatic x(later) As Long\nConst later=2\nEnd Sub",
        "Static Sub Main()\nDim x(later) As Long\nConst later=2\nEnd Sub",
        "Sub Main()\nIf True Then\nConst hidden=2\nEnd If\nStatic x(hidden) As Long\nEnd Sub",
        "Sub Main()\nEnd Sub\nSub Worker(n As Long)\nStatic x(n) As Long\nEnd Sub",
        "Sub Main()\nConst n=32768\nStatic x(n) As Long\nEnd Sub",
        "Sub Main()\nConst n=1/0\nStatic x(n) As Long\nEnd Sub",
    ]{
        assert!(xpscriptext::compile(source).is_err(),"{source}");
    }
}
#[test]
fn static_bounds_use_textual_include_order(){
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/static-bounds/main.xps");
    let generated=xpscriptext::compile_file(&source).unwrap();
    assert!(generated.contains("array_new(T::Long,false,vec![(V::Integer(0),V::Integer(3))])"));
}

#[test]
fn nested_static_declarations_have_procedure_scope(){
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/nested-static.xps");
    for debug in [false,true]{
        let mut cmd=std::process::Command::new(env!("CARGO_BIN_EXE_xpscriptext"));
        cmd.arg("run").arg(&source);
        if debug{cmd.arg("--debug");}
        let out=cmd.output().unwrap();
        assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"0\n0\n0\n0\n1\n10\n1\n2\n20\n111\n122\n");
    }
}
