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
