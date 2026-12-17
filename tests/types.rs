use std::{path::Path,process::Command};

#[test]
fn scalar_type_values_native(){
    for (name,expected) in [
        ("examples/isobject.xps","True\nFalse\nTrue\nFalse\nTrue\nFalse\nFalse\nFalse\nFalse\n"),
        ("tests/fixtures/reference-types/type-value-copy.xps","FIRST=Changed:99\nSECOND=Alice:40\n"),
        ("examples/type-values.xps","0\n0\nTrue\nalpha\n2\n1\nTrue\n99\n2\nresult\n7\n1\n2\n"),
        ("tests/fixtures/reference-types/type-nested-value-copy-scalar-only.xps","NAME=Fredrik\nCITY=Linkoping\nCODE=A\n"),
        ("examples/nested-type-values.xps","0\n0\nTrue\nchanged\n2\noriginal\n1\nTrue\nchanged\noriginal\n2\n1\n1\n2\nresult\n7\n11\n"),
        ("tests/fixtures/reference-types/type-array-members.xps","FIRST=99:changed\nSECOND=10:one\nBOUNDS=1:3\n"),
        ("tests/fixtures/reference-types/type-array-option-base.xps","LOW=1\nHIGH=3\nFIRST=10\nLAST=30\n"),
        ("tests/fixtures/reference-types/type-nested-value-copy.xps","NAME=Fredrik\nCITY=Linkoping\nCODE=A\nVALUE=10\n"),
        ("tests/fixtures/reference-types/module-nested-type-value-copy.xps","Original\nStockholm\n11122\n10\n20\nStockholm\n"),
        ("examples/type-array-fields.xps","1\n2\n0\n6\n5\n8\n7\nTrue\n3\nTrue\n2\n0\n2\n9\n2\n5\n5\nTrue\nFalse\n"),
        ("examples/indexed-type-list-members.xps","1\n2\nchanged\n4\n11\noriginal\n3\n10\n12\n99\n2\n9\nFalse\n9\n11\n100\n"),
        ("tests/fixtures/type-array-cfg-frames.xps","sub\n10\n11\n71\n10\n11\nsub\n20\n21\n71\n20\n21\n10\n20\n"),
        ("tests/fixtures/type-variant-boundaries.xps","True\n1\n7\n13\n7\n"),
        ("examples/type-array-values.xps","0\n1\noriginal\n10\n4\n12\n12\n0\n104\n103\n100\n4\n14\n13\n10\n9\n5\n1\n2\n0\n0\n9\n"),
        ("examples/indexed-type-field-resize.xps","9\n3\n0\n"),
        ("tests/fixtures/type-array-allocation-limit.xps","6\nTrue\n9\n"),
        ("examples/type-list-values.xps","original\n10\n3\n12\n2\na\nb\n4\n13\n9\nFalse\n10\nFalse\n11\n12\n1\n0\n"),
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
        "Type Info\nX As Long\nEnd Type\nSub Main()\nDim a As Info\na.Missing=1\nEnd Sub",
        "Type Info\nX As Long\nEnd Type\nSub Main()\nDim a As Info\na=1\nEnd Sub",
        "Type Info\nX As Long\nEnd Type\nType Other\nX As Long\nEnd Type\nSub Main()\nDim a As Info\nDim b As Other\na=b\nEnd Sub",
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

#[test]
fn invalid_type_array_forms(){
    let path=Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reference-types/type-array-nonconstant-bound-error.xps");
    assert!(xpscriptext::compile_file(&path).unwrap_err().contains("not a constant"));
    for (source,expected) in [
        ("Type A\nX(2) As A\nEnd Type\nSub Main()\nEnd Sub","arrays of Type values"),
        ("Type A\nX As Long\nEnd Type\nSub Main()\nDim a As A\na.X(1)=2\nEnd Sub","expected array Type field"),
        ("Type A\nX(2) As Long\nEnd Type\nSub Main()\nDim a As A\na.X=2\nEnd Sub","whole-array field assignment"),
        ("Type A\nX() As Long\nEnd Type\nSub Main()\nDim a As A\nReDim a.X(1) As String\nEnd Sub","ReDim cannot change the element type"),
        ("Type A\nX As Long\nEnd Type\nSub Main()\nDim a As A\nErase a.X\nEnd Sub","expected array Type field"),
        ("Type A\nX(2) As Long\nEnd Type\nSub Main()\nDim a As A\nCall Change(a.X(1))\nEnd Sub\nSub Change(v As String)\nEnd Sub","ByRef array field element type mismatch"),
        ("Type A\nX(0 To 1023,0 To 1023) As Long\nEnd Type\nType B\nFirst As A\nSecond As A\nEnd Type\nSub Main()\nEnd Sub","Type array allocation limit exceeded"),
    ]{
        let error=xpscriptext::compile(source).unwrap_err();
        assert!(error.contains(expected),"{error}");
    }
}

#[test]
fn invalid_type_list_forms(){
    let prefix="Type Info\nX As Long\nEnd Type\nType Other\nX As Long\nEnd Type\nSub Main()\nDim items List As Info\nDim value As Info\nDim otherValue As Other\nDim scalar As Long\nDim variants List As Variant\n";
    for (body,expected) in [
        ("items(\"a\")=otherValue","Type assignment requires matching"),
        ("items(\"a\")=1","Type assignment requires matching"),
        ("scalar=items(\"a\")","Type assignment requires matching"),
        ("variants(\"a\")=value","Type assignment requires matching"),
        ("items.X=1","collection Type members require an element"),
        ("value=items","Type assignment requires matching"),
        ("Call Change(items(\"a\"))","Type assignment requires matching"),
    ]{
        let source=format!("{prefix}{body}\nEnd Sub\nSub Change(v As Other)\nEnd Sub\n");
        let error=xpscriptext::compile(&source).unwrap_err();
        assert!(error.contains(expected),"{error}");
    }
}

#[test]
fn invalid_indexed_type_list_members(){
    let prefix="Type Info\nX As Long\nValues(2) As Long\nEnd Type\nSub Main()\nDim items List As Info\nDim numbers List As Long\nDim value As Info\n";
    for (body,expected) in [
        ("items(\"a\").Missing=1","unknown Type field"),
        ("items(\"a\").X.Bad=1","non-Type member"),
        ("numbers(\"a\").X=1","indexed Type members require a declared Type collection"),
        ("items(\"a\",\"b\").X=1","list indexing requires exactly one tag"),
        ("items(\"a\").X(1)=2","expected array Type field"),
        ("items(\"a\").Values=2","whole-array field assignment"),
        ("items(\"a\").X=value","Type assignment requires matching"),
        ("Call Change(items(\"a\").X)","ByRef indexed Type field type mismatch"),
    ]{
        let source=format!("{prefix}{body}\nEnd Sub\nSub Change(v As String)\nEnd Sub\n");
        let error=xpscriptext::compile(&source).unwrap_err();
        assert!(error.contains(expected),"{error}");
    }
}

#[test]
fn invalid_type_array_elements(){
    let prefix="Type Info\nX As Long\nValues() As Long\nEnd Type\nType Other\nX As Long\nEnd Type\nSub Main()\nDim items(2) As Info\nDim others(2) As Other\nDim value As Info\nDim otherValue As Other\nDim scalar As Long\n";
    for (body,expected) in [
        ("items(1)=otherValue","Type assignment requires matching"),
        ("items(1)=1","Type assignment requires matching"),
        ("scalar=items(1)","Type assignment requires matching"),
        ("items=others","array element type mismatch"),
        ("items.X=1","collection Type members require an element"),
        ("items(1).Missing=1","unknown Type field"),
        ("ReDim items(1).X(2)","expected array Type field"),
        ("ReDim items(1).Values(2) As String","ReDim cannot change the element type"),
        ("Erase items(1).X","expected array Type field"),
        ("Call Change(items(1))","Type assignment requires matching"),
    ]{
        let source=format!("{prefix}{body}\nEnd Sub\nSub Change(v As Other)\nEnd Sub\n");
        let error=xpscriptext::compile(&source).unwrap_err();
        assert!(error.contains(expected),"{error}");
    }
}

#[test]
fn rejects_direct_type_variant_conversion(){
    for statement in ["v = item","item = v","v = items(1)","items(1) = v","item.Payload = item","Call Accept(item)"]{
        let source=format!("Type Info\nPayload As Variant\nEnd Type\nSub Accept(ByVal x As Variant)\nEnd Sub\nSub Main()\nDim item As Info\nDim items(1) As Info\nDim v As Variant\n{statement}\nEnd Sub\n");
        let err=xpscriptext::compile(&source).unwrap_err();
        assert!(err.contains("direct conversion between Type and Variant"),"{statement}: {err}");
    }
}

#[test]
fn isobject_requires_one_argument(){
    for args in ["","1,2"]{
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint IsObject({args})\nEnd Sub")).is_err());
    }
}
