use std::{path::Path,process::Command};

#[test]
fn scalar_type_values_native(){
    for (name,expected) in [
        ("tests/fixtures/reference-types/type-value-copy.xps","FIRST=Changed:99\nSECOND=Alice:40\n"),
        ("examples/type-values.xps","0\n0\nTrue\nalpha\n2\n1\nTrue\n99\n2\nresult\n7\n1\n2\n"),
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
