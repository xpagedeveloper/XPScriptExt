use std::{fs, process::Command, time::{SystemTime, UNIX_EPOCH}};
#[test]
fn native_compile_and_run() {
    let dir = std::env::temp_dir().join(format!("xps-ext-test-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
    let _cleanup = Cleanup(dir.clone());
    let src = dir.join("sample.xps");
    fs::write(&src, include_str!("../examples/scalars.xps")).unwrap();
    let exe = dir.join(if cfg!(windows) {"sample.exe"} else {"sample"});
    let cli = env!("CARGO_BIN_EXE_xpscriptext");
    let build = Command::new(cli).arg("compile").arg(&src).arg("-o").arg(&exe).output().unwrap();
    assert!(build.status.success(), "{}", String::from_utf8_lossy(&build.stderr));
    let result = Command::new(&exe).output().unwrap();
    assert!(result.status.success());
    assert_eq!(String::from_utf8(result.stdout).unwrap().replace("\r\n", "\n"), "XPScript: 42\nTrue\n3.5\n");
    let result = Command::new(cli).arg("run").arg(&src).output().unwrap();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    assert_eq!(String::from_utf8(result.stdout).unwrap().replace("\r\n", "\n"), "XPScript: 42\nTrue\n3.5\n");
    let result = Command::new(cli).arg("validate").arg(&src).output().unwrap();
    assert!(result.status.success());
    assert!(!Command::new(cli).arg("compile").arg(&src).arg("--runtime=false").output().unwrap().status.success());
}
