use std::{fs,process::Command,time::{SystemTime,UNIX_EPOCH}};
#[test]
fn split_join_regression(){
    let dir=std::env::temp_dir().join(format!("xps-array-lib-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    let source=dir.join("array-library.xps");
    fs::write(&source,r#"Sub Main()
Dim parts As Variant
parts = Split("a,,b", ",")
Print Join(parts, "|")
Print LBound(parts)
Print UBound(parts)
Print Join(Split("a b c", " ", 2), "|")
parts = Split("a", ",", 0)
Print IsArray(parts)
Print LBound(parts)
Print UBound(parts)
Print Len(Join(parts))
Print Join(Split("abc", ""), "|")
Print Join(42)
End Sub
"#).unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"a||b\n0\n2\na|b c\nTrue\n0\n-1\n0\nabc\n42\n");
    for expr in ["Split()","Split(1,2,3,4,5)","Join()","Join(1,2,3)"]{
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expr}\nEnd Sub\n")).is_err(),"{expr}");
    }
    for expr in ["Join(parts)","Split(\"a\", \",\", Null)"]{
        fs::write(&source,format!("Sub Main()\nDim parts() As String\nPrint {expr}\nEnd Sub\n")).unwrap();
        let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&source).output().unwrap();
        assert!(!out.status.success(),"{expr}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("XPScript error"),"{}",String::from_utf8_lossy(&out.stderr));
    }
}

#[test]
fn remaining_array_functions(){
    let dir=std::env::temp_dir().join(format!("xps-array-ops-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    let source=dir.join("operations.xps");
    fs::write(&source,r#"Sub Main()
Dim a(1 To 3) As Integer
Dim v As Variant
Dim aliasValue As Variant
Dim result As Variant
a(1) = 3
a(2) = 1
a(3) = 3
Print Join(ArraySort(a), ",")
Print Join(a, ",")
result = ArrayUnique(a)
Print LBound(result)
Print Join(result, ",")
result = ArrayAppend(a, Array(4, 5))
Print LBound(result)
Print Join(result, ",")
Print ArrayGetIndex(result, 5)
Print IsNull(ArrayGetIndex(result, 99))
Print Join(ArrayReplace(a, 3, 9), ",")
Print Join(ArrayReplace(a, 3, "x"), ",")
Print Join(ArraySlice(a, -2), ",")
Print Join(ArraySlice(a, 0, -1), ",")
v = Array(1, 2, 3)
aliasValue = v
Print Join(ArraySplice(v, 1, 1, 9, 8), ",")
Print Join(aliasValue, ",")
Print UBound(Array())
Print Join(ArrayUnique(Array("a", "A", "b"), 1), ",")
Print Join(ArraySplice(v, 0), ",")
Print UBound(v)
End Sub
"#).unwrap();
    let cli=env!("CARGO_BIN_EXE_xpscriptext");
    let out=Command::new(cli).arg("run").arg(&source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"1,3,3\n3,1,3\n1\n3,1\n1\n3,1,3,4,5\n5\nTrue\n9,1,9\nx,1,x\n1,3\n3,1\n2\n1,9,8,3\n-1\na,b\n1,9,8,3\n-1\n");
    fs::write(&source,r#"Sub Main()
Dim fixedValues(0 To 1) As Integer
Dim matrix(0 To 1, 0 To 1) As Integer
Dim result As Variant
On Error Resume Next
result = ArraySort(Array(1))
Print Err
result = ArraySlice(matrix)
Print Err
result = ArrayAppend(42, 1)
Print Err
result = ArraySplice(fixedValues, 0, 1)
Print Err
Print UBound(fixedValues)
result = Array(Array(1))
Print Err
End Sub
"#).unwrap();
    let out=Command::new(cli).arg("run").arg(&source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"13\n13\n13\n9\n1\n13\n");
}

#[test]
fn array_compare_options(){
    let dir=std::env::temp_dir().join(format!("xps-array-compare-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    let source=dir.join("compare.xps");
    let body=r#"Sub Main()
Dim a(1 To 4) As String
a(1) = "Zulu"
a(2) = "alpha"
a(3) = "Bravo"
a(4) = "ALPHA"
Print IsNull(ArrayGetIndex(a, "Alpha"))
Print IsNull(ArrayGetIndex(a, "Alpha", 0))
Print ArrayGetIndex(a, "Alpha", 1)
Print Join(ArrayUnique(a), "|")
Print Join(ArraySort(a), "|")
End Sub
"#;
    for (option,want) in [("NoCase","False\nTrue\n2\nZulu|alpha|Bravo\nalpha|ALPHA|Bravo|Zulu\n"),("Case","True\nTrue\n2\nZulu|alpha|Bravo|ALPHA\nALPHA|Bravo|Zulu|alpha\n")]{
        fs::write(&source,format!("Option Compare {option}\n{body}")).unwrap();
        let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&source).output().unwrap();
        assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),want);
    }
    for option in ["Option Compare Invalid","Option Compare Case\nOption Compare NoCase"]{
        assert!(xpscriptext::compile(&format!("{option}\n{body}")).is_err());
    }
}

#[test]
fn implode_is_join_alias(){
    let dir=std::env::temp_dir().join(format!("xps-implode-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    let source=dir.join("implode.xps");
    fs::write(&source,r#"Sub Main()
Dim values As Variant
Dim matrix(0 To 1, 0 To 1) As String
Dim dynamic() As String
values = Array("alpha", 42, True, Empty, Null)
Print Implode(values, "|")
Print Implode(values)
Print Implode(values, "")
Print Implode(values, 0)
Print Len(Implode(Array()))
Print Implode(42)
matrix(0, 0) = "a"
matrix(0, 1) = "b"
matrix(1, 0) = "c"
matrix(1, 1) = "d"
Print Implode(matrix, ",")
On Error Resume Next
Print Implode(dynamic)
Print Err
End Sub
"#).unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"alpha|42|True||\nalpha 42 True  \nalpha42True\nalpha0420True00\n0\n42\na,b,c,d\n9\n");
    for expr in ["Implode()","Implode(1,2,3)"]{
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expr}\nEnd Sub\n")).is_err(),"{expr}");
    }
}

#[test]
fn lbound_dimensions_dynamic_and_errors(){
    let dir=std::env::temp_dir().join(format!("xps-lbound-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    let source=dir.join("lbound.xps");
    for (program,want) in [
        (r#"Sub Main()
Dim values(-2 To 1, 5 To 7) As Long
Dim aliasValue As Variant
Dim dynamic() As String
aliasValue = values
Print LBound(values)
Print LBound(values, 2)
Print LBound(aliasValue, 1.5)
Print LBound(values, "2")
Print LBound(Array())
On Error Resume Next
Print LBound(values, 0)
Print Err
Print LBound(values, 3)
Print Err
Print LBound(42)
Print Err
Print LBound(Null)
Print Err
Print LBound(dynamic)
Print Err
ReDim dynamic(-4 To -1)
Print LBound(dynamic)
Erase dynamic
Print LBound(dynamic)
Print Err
End Sub
"#,"-2\n5\n5\n5\n0\n9\n9\n13\n13\n9\n-4\n9\n"),
        ("Option Base 1\nSub Main()\nDim values(3) As Long\nPrint LBound(values)\nEnd Sub\n","1\n"),
    ]{
        fs::write(&source,program).unwrap();
        let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&source).output().unwrap();
        assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),want);
    }
    for expr in ["LBound()","LBound(values,1,2)"]{
        assert!(xpscriptext::compile(&format!("Sub Main()\nDim values(1) As Long\nPrint {expr}\nEnd Sub\n")).is_err(),"{expr}");
    }
}

#[test]
fn ubound_dimensions_dynamic_and_errors(){
    let dir=std::env::temp_dir().join(format!("xps-ubound-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    let source=dir.join("ubound.xps");
    for (program,want) in [
        (r#"Sub Main()
Dim values(-2 To 1, 5 To 7) As Long
Dim aliasValue As Variant
Dim dynamic() As String
aliasValue = values
Print UBound(values)
Print UBound(values, 2)
Print UBound(aliasValue, 1.5)
Print UBound(values, "2")
Print UBound(Array())
Print UBound(Split("a", ",", 0))
On Error Resume Next
Print UBound(values, 0)
Print Err
Print UBound(values, 3)
Print Err
Print UBound(42)
Print Err
Print UBound(Null)
Print Err
Print UBound(dynamic)
Print Err
ReDim dynamic(-4 To -1)
Print UBound(dynamic)
ReDim Preserve dynamic(-4 To 2)
Print UBound(dynamic)
Erase dynamic
Print UBound(dynamic)
Print Err
End Sub
"#,"1\n7\n7\n7\n-1\n-1\n9\n9\n13\n13\n9\n-1\n2\n9\n"),
        ("Option Base 1\nSub Main()\nDim values(3) As Long\nPrint UBound(values)\nEnd Sub\n","3\n"),
    ]{
        fs::write(&source,program).unwrap();
        let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&source).output().unwrap();
        assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),want);
    }
    for expr in ["UBound()","UBound(values,1,2)"]{
        assert!(xpscriptext::compile(&format!("Sub Main()\nDim values(1) As Long\nPrint {expr}\nEnd Sub\n")).is_err(),"{expr}");
    }
}
