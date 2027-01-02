#[test]
fn local_lists_native(){
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/lists.xps");
    for debug in [false,true]{
        let mut cmd=std::process::Command::new(env!("CARGO_BIN_EXE_xpscriptext"));
        cmd.arg("run").arg(&source);
        if debug{cmd.arg("--debug");}
        let out=cmd.output().unwrap();
        assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"Changed\nGuest\n42\nTrue\nTrue\n9\n3\n9\n3\n");
    }
}
#[test]
fn unsupported_list_forms_and_invalid_declarations(){
    for source in [
        "Sub Main()\nDim x List As Long\nDim X As Long\nEnd Sub",
        "Sub Main()\nDim x List As Long\nx(1,2)=3\nEnd Sub",
        "Sub Main()\nDim x List As Long\nPrint x(1,2)\nEnd Sub",
        "Sub Main()\nDim x List As Long\nx(1)=Null\nEnd Sub",
        "Sub Main()\nDim x List As Variant\nx=1\nEnd Sub",
        "Sub Main()\nDim x List As Variant\nReDim x(2)\nEnd Sub",
        "Static Sub Main()\nDim x List As Long\nStatic X List As Long\nEnd Sub",
        "Dim x List As Long\nPrivate X As Long\nSub Main()\nEnd Sub",
    ]{
        assert!(xpscriptext::compile(source).is_err(),"{source}");
    }
}

#[test]
fn list_membership_and_erase_native(){
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/list-operations.xps");
    for debug in [false,true]{
        let mut cmd=std::process::Command::new(env!("CARGO_BIN_EXE_xpscriptext"));
        cmd.arg("run").arg(&source);
        if debug{cmd.arg("--debug");}
        let out=cmd.output().unwrap();
        assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"True\nTrue\nFalse\nTrue\nTrue\n1\n2\nFalse\nTrue\nFalse\nvalue\nFalse\nFalse\n");
    }
}
#[test]
fn invalid_list_membership_and_erase(){
    for source in [
        "Sub Main()\nDim x List As Long\nPrint IsElement(x)\nEnd Sub",
        "Sub Main()\nDim x List As Long\nPrint IsElement(x(1,2))\nEnd Sub",
        "Sub Main()\nDim x(2) As Long\nPrint IsElement(x(1))\nEnd Sub",
        "Sub Main()\nPrint IsElement(1)\nEnd Sub",
        "Sub Main()\nDim x(2) As Long\nErase x(1)\nEnd Sub",
        "Sub Main()\nDim x List As Long\nErase x(1,2)\nEnd Sub",
        "Sub Main()\nDim x List As Long\nErase x()\nEnd Sub",
    ]{
        assert!(xpscriptext::compile(source).is_err(),"{source}");
    }
}

#[test]
fn list_forall_aliases_native(){
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/list-iteration.xps");
    for debug in [false,true]{
        let mut cmd=std::process::Command::new(env!("CARGO_BIN_EXE_xpscriptext"));
        cmd.arg("run").arg(&source);
        if debug{cmd.arg("--debug");}
        let out=cmd.output().unwrap();
        assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"a=10\nc=3\n11\n4\nc\nd\na\nx\nx:null\ny\ny:null\n6\n7\n7\n9\na\nworker\nb\nworker\n9\n9\n");
    }
}
#[test]
fn invalid_list_iteration(){
    for source in [
        "Sub Main()\nDim x As Long\nPrint ListTag(x)\nEnd Sub",
        "Sub Main()\nDim x List As Long\nPrint ListTag(x(1))\nEnd Sub",
        "Sub Main()\nDim x(2) As Long\nForAll item In x\nPrint ListTag(item)\nEnd ForAll\nEnd Sub",
        "Sub Main()\nDim x List As Long\nForAll item In x\nNext\nEnd Sub",
        "Sub Main()\nDim x List As Long\nForAll item In x\nEnd ForAll\nPrint ListTag(item)\nEnd Sub",
        "Sub Main()\nDim x List As Long\nFor x = 1 To 2\nNext\nEnd Sub",
    ]{
        assert!(xpscriptext::compile(source).is_err(),"{source}");
    }
}

#[test]
fn list_count_native(){
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/list-count.xps");
    for debug in [false,true]{
        let mut cmd=std::process::Command::new(env!("CARGO_BIN_EXE_xpscriptext"));
        cmd.arg("run").arg(&source);
        if debug{cmd.arg("--debug");}
        let out=cmd.output().unwrap();
        assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"0\n3\n3\n3\n2\n0\n0\n2\n2\n1\n");
    }
}
#[test]
fn invalid_list_count(){
    for source in [
        "Sub Main()\nPrint ListCount()\nEnd Sub",
        "Sub Main()\nDim x List As Long\nPrint ListCount(x,x)\nEnd Sub",
        "Sub Main()\nDim x List As Long\nPrint ListCount(x(1))\nEnd Sub",
        "Sub Main()\nDim x As Variant\nPrint ListCount(x)\nEnd Sub",
        "Sub Main()\nDim x(2) As Long\nPrint ListCount(x)\nEnd Sub",
        "Sub Main()\nPrint ListCount(1)\nEnd Sub",
    ]{
        assert!(xpscriptext::compile(source).is_err(),"{source}");
    }
}

#[test]
fn list_parameters_and_explicit_copies(){
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/list-parameters.xps");
    for debug in [false,true]{
        let mut cmd=std::process::Command::new(env!("CARGO_BIN_EXE_xpscriptext"));
        cmd.arg("run").arg(&source);
        if debug{cmd.arg("--debug");}
        let out=cmd.output().unwrap();
        assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"2\n2\n2\n1\n1\n3\n3\n9\noriginal\noriginal\nchanged\n5\n5\n5\n6\n6\n8\n9\n0\nkey\n11\n");
    }
}
#[test]
fn byval_copy_is_generated_once(){
    let source="Sub Touch(ByVal x List As Long)\nEnd Sub\nSub Main()\nDim x List As Long\nCall Touch(ByVal(ByVal(x)))\nEnd Sub";
    let generated=xpscriptext::compile(source).unwrap();
    assert!(generated.contains("p_touch(slot(copy_value(get(&v_x))))"));
    assert!(!generated.contains("copy_value(copy_value("));
}
#[test]
fn invalid_list_parameters_and_byval(){
    for source in [
        "Sub Main()\nDim x List As String\nCall Touch(x)\nEnd Sub\nSub Touch(x List As Long)\nEnd Sub",
        "Sub Main()\nDim x(1) As Long\nCall Touch(x)\nEnd Sub\nSub Touch(x List As Long)\nEnd Sub",
        "Sub Main()\nDim x List As Long\nCall Touch(x(1))\nEnd Sub\nSub Touch(x As String)\nEnd Sub",
        "Sub Main()\nDim x List As Long\nDim y List As String\nx=y\nEnd Sub",
        "Sub Main()\nCall Touch(ByVal())\nEnd Sub\nSub Touch(x As Long)\nEnd Sub",
        "Sub Main()\nCall Touch(ByVal(1,2))\nEnd Sub\nSub Touch(x As Long)\nEnd Sub",
        "Sub Main()\nPrint ByVal(1)\nEnd Sub",
        "Sub Main()\nEnd Sub\nSub Touch(x() List As Long)\nEnd Sub",
    ]{
        assert!(xpscriptext::compile(source).is_err(),"{source}");
    }
}

#[test]
fn persistent_lists_native(){
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/persistent-lists.xps");
    for debug in [false,true]{
        let mut cmd=std::process::Command::new(env!("CARGO_BIN_EXE_xpscriptext"));
        cmd.arg("run").arg(&source);
        if debug{cmd.arg("--debug");}
        let out=cmd.output().unwrap();
        assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"0\n0\n0\n1\nTrue\nshared\n11\nlocal\n7\n12\n1\n2\n0\n1\n0\nTrue\n1\nTrue\nkey\n1\nkey\n2\n3\n3\n0\n1\n12\n0\n");
    }
}
#[test]
fn invalid_persistent_list_declarations(){
    for source in [
        "Public x List As Long\nPrivate X List As String\nSub Main()\nEnd Sub",
        "Const x=1\nDim x List As Long\nSub Main()\nEnd Sub",
        "Dim Main List As Long\nSub Main()\nEnd Sub",
        "Static x List As Long\nSub Main()\nEnd Sub",
        "Sub Main()\nStatic x List As Long\nDim X As Long\nEnd Sub",
        "Sub Main()\nDim x List As Long\nStatic X List As Long\nEnd Sub",
        "Sub Main()\nOn Error Resume Next\nIf True Then\nStatic x List As Long\nEnd If\nStatic X As Long\nEnd Sub",
        "Sub Main()\nEnd Sub\nSub Worker(x List As Long)\nStatic x List As Long\nEnd Sub",
        "Sub Main()\nPrint ListCount(hidden)\nEnd Sub\nSub Worker()\nStatic hidden List As Long\nEnd Sub",
        "Public x List As Long\nSub Main()\nReDim x(2)\nEnd Sub",
        "Static Sub Main()\nIf True Then\nDim x List As Long\nEnd If\nDim X As Long\nEnd Sub",
    ]{
        assert!(xpscriptext::compile(source).is_err(),"{source}");
    }
}

#[test]
fn list_tag_nested_case_and_numeric_tags(){
    let dir=std::env::temp_dir().join(format!("xps-listtag-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    let source=dir.join("listtag.xps");
    std::fs::write(&source,r#"Sub Main()
Dim outer List As Long
Dim inner List As String
Dim blank List As Long
outer("A") = 1
outer("a") = 2
outer(1) = 3
inner("x") = "one"
inner("y") = "two"
ForAll item In outer
    ForAll entry In inner
        Print ListTag(item) & "/" & ListTag(entry) & "=" & entry
    End ForAll
    item = item + 10
End ForAll
Print outer("A") & "," & outer("a") & "," & outer("1")
ForAll item In blank
    Print "never"
End ForAll
Print "done"
End Sub
"#).unwrap();
    let out=std::process::Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"A/x=one\nA/y=two\na/x=one\na/y=two\n1/x=one\n1/y=two\n11,12,13\ndone\n");
    for source in [
        "Sub Main()\nDim x List As Long\nx(\"a\")=1\nForAll item In x\nPrint ListTag()\nEnd ForAll\nEnd Sub",
        "Sub Main()\nDim x List As Long\nx(\"a\")=1\nForAll item In x\nPrint ListTag(item,item)\nEnd ForAll\nEnd Sub",
    ]{
        assert!(xpscriptext::compile(source).is_err(),"{source}");
    }
}

#[test]
fn list_count_case_distinct_reinsert_and_parameter(){
    let dir=std::env::temp_dir().join(format!("xps-listcount-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    let source=dir.join("listcount.xps");
    std::fs::write(&source,r#"Function CountOf(entries List As Variant) As Long
    CountOf = ListCount(entries)
End Function
Sub Main()
Dim entries List As Variant
Print ListCount(entries)
entries("A") = 1
entries("a") = 2
entries(1) = 3
entries("1") = 4
Print ListCount(entries)
Print CountOf(entries)
Erase entries("a")
Print ListCount(entries)
entries("a") = Null
Print ListCount(entries)
Erase entries
Print ListCount(entries)
End Sub
"#).unwrap();
    let out=std::process::Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"0\n3\n3\n2\n3\n0\n");
}
