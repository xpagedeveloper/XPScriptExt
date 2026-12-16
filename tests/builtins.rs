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
