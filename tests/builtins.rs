use std::process::Command;
#[test]
fn builtin_native_regression() {
    let cli = env!("CARGO_BIN_EXE_xpscriptext");
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/builtins.xps");
    let out = Command::new(cli).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"), include_str!("builtins.expected").replace("\r\n","\n"));
}
#[test]
fn every_catalog_function_rejects_excess_arguments() {
    for b in xpscriptext::builtins::BUILTINS {
        let args = vec!["1"; b.max + 1].join(", ");
        let source = format!("Sub Main()\nPrint {}({args})\nEnd Sub", b.name);
        assert!(xpscriptext::compile(&source).is_err(), "{}", b.name);
    }
}
#[test]
fn symbol_export_and_user_shadowing() {
    let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).args(["symbols","--search","mid","--result-format","json"]).output().unwrap();
    assert!(out.status.success());
    let json = String::from_utf8(out.stdout).unwrap();
    assert!(json.contains("\"qualifiedName\":\"Mid\""));
    assert!(!json.contains("\"qualifiedName\":\"Left\""));
    let source = "Function Len(ByVal s As String) As Long\nLen = 99\nEnd Function\nSub Main()\nPrint Len(\"abc\")\nEnd Sub";
    assert!(xpscriptext::compile(source).unwrap().contains("p_len(slot"));
}

#[test]
fn rejects_missing_arguments() {
    for b in xpscriptext::builtins::BUILTINS {
        if b.min==0 {continue;}
        let args=vec!["1";b.min-1].join(", ");
        let source=format!("Sub Main()\nPrint {}({args})\nEnd Sub",b.name);
        assert!(xpscriptext::compile(&source).is_err(),"{}",b.name);
    }
}
#[test]
fn invalid_builtin_arguments_fail_at_runtime() {
    let dir=std::env::temp_dir().join(format!("xps-builtins-negative-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    let path=dir.join("negative.xps");
    for expression in ["UChr(55296)","Chr(65536)","Round(1,16)","InStr(1,\"abc\",\"a\",4)","String(999999999,\"x\")","StrConv(\"abc\",4)","StrConv(\"abc\",\"bad\")","LSet(\"a\",999999999)","LeftB(\"abc\",2147483648)"] {
        std::fs::write(&path,format!("Sub Main()\nPrint {expression}\nEnd Sub")).unwrap();
        let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
        assert!(!out.status.success(),"{expression}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("panicked"),"{expression}: {}",String::from_utf8_lossy(&out.stderr));
    }
}

#[test]
fn scalar_type_inspection_regression() {
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/type-inspection.xps");
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),include_str!("type-inspection.expected").replace("\r\n","\n"));
}
