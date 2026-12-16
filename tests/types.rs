use std::{path::Path,process::Command};

#[test]
fn scalar_type_values_native(){
    for (name,expected) in [
        ("tests/fixtures/reference-types/type-value-copy.xps","FIRST=Changed:99\nSECOND=Alice:40\n"),
        ("examples/type-values.xps","0\n0\nTrue\nalpha\n2\n1\nTrue\n99\n2\nresult\n7\n1\n2\n"),
        ("tests/fixtures/reference-types/type-nested-value-copy-scalar-only.xps","NAME=Fredrik\nCITY=Linkoping\nCODE=A\n"),
        ("examples/nested-type-values.xps","0\n0\nTrue\nchanged\n2\noriginal\n1\nTrue\nchanged\noriginal\n2\n1\n1\n2\nresult\n7\n11\n"),
    ]{
        let path=Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
        for debug in [false,true]{
            let mut cmd=Command::new(env!("CARGO_BIN_EXE_xpscriptext"));
            cmd.arg("run").arg(&path);
            if debug{cmd.arg("--debug");}
            let out=cmd.output().unwrap();
            assert!(out.status.success(),"{name}: {}",String::from_utf8_lossy(&out.stderr));
            assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),expected,"{name}");
        }
    }
}

#[test]
fn invalid_type_forms(){
    for source in [
        "Type Info\nX As Long\nx As String\nEnd Type\nSub Main()\nEnd Sub",
        "Type Info\nEnd Type\nSub Main()\nEnd Sub",
        "Type Info\nX As Info\nEnd Type\nSub Main()\nEnd Sub",
        "Type Info\nX(2) As Long\nEnd Type\nSub Main()\nEnd Sub",
        "Type Info\nX As Long\nEnd Type\nSub Main()\nDim a As Info\na.Missing=1\nEnd Sub",
        "Type Info\nX As Long\nEnd Type\nSub Main()\nDim a As Info\na=1\nEnd Sub",
        "Type Info\nX As Long\nEnd Type\nType Other\nX As Long\nEnd Type\nSub Main()\nDim a As Info\nDim b As Other\na=b\nEnd Sub",
        "Type Info\nX As Long\nEnd Type\nSub Main()\nDim a(2) As Info\nEnd Sub",
        "Type Info\nX As Long\nEnd Type\nSub Main()\nDim a List As Info\nEnd Sub",
        "Sub Main()\nDim a As Long\na.X=1\nEnd Sub",
    ]{
        assert!(xpscriptext::compile(source).is_err(),"{source}");
    }
}

#[test]
fn invalid_nested_type_forms(){
    let path=Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reference-types/type-cycle-error.xps");
    let error=xpscriptext::compile_file(&path).unwrap_err();
    assert!(error.contains("cyclic Type definition"),"{error}");
    for (source,expected) in [
        ("Type A\nBfield As B\nEnd Type\nType B\nAfield As A\nEnd Type\nSub Main()\nEnd Sub","cyclic Type definition"),
        ("Type A\nX As Missing\nEnd Type\nSub Main()\nEnd Sub","unsupported type"),
        ("Type A\nX As Long\nEnd Type\nType a\nX As Long\nEnd Type\nSub Main()\nEnd Sub","duplicate or reserved Type name"),
        ("Type A\nX As Long\nEnd Type\nSub Main()\nDim a As A\na.X.Bad=1\nEnd Sub","non-Type member"),
        ("Type A\nX As Long\nEnd Type\nType B\nChild As A\nEnd Type\nSub Main()\nDim b As B\nb.Child=1\nEnd Sub","Type assignment requires matching"),
        ("Type A\nX As Long\nEnd Type\nType B\nChild As A\nEnd Type\nSub Main()\nDim b As B\nDim n As Long\nn=b.Child\nEnd Sub","Type assignment requires matching"),
        ("Type A\nX As Long\nEnd Type\nType B\nChild As A\nEnd Type\nSub Main()\nDim b As B\nCall Change(b.Child.X)\nEnd Sub\nSub Change(v As String)\nEnd Sub","ByRef Type field type mismatch"),
    ]{
        let error=xpscriptext::compile(source).unwrap_err();
        assert!(error.contains(expected),"{error}");
    }
    let mut deep=String::from("Type T0\nX As Long\nEnd Type\n");
    for i in 1..129{deep.push_str(&format!("Type T{i}\nChild As T{}\nEnd Type\n",i-1));}
    deep.push_str("Sub Main()\nEnd Sub\n");
    assert!(xpscriptext::compile(&deep).unwrap_err().contains("nesting exceeds"));
    let mut wide=String::from("Type T0\nX As Long\nEnd Type\n");
    for i in 1..21{wide.push_str(&format!("Type T{i}\nLeftChild As T{}\nRightChild As T{}\nEnd Type\n",i-1,i-1));}
    wide.push_str("Sub Main()\nEnd Sub\n");
    assert!(xpscriptext::compile(&wide).unwrap_err().contains("field slots"));
}
