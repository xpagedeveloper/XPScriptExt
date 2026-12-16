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
