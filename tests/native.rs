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


#[test]
fn native_loop_regression() {
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/loops.xps");
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),include_str!("loops.expected").replace("\r\n","\n"));
}
#[test]
fn invalid_loop_syntax() {
    for s in ["For i = 1 To 2\nNext j","For i = 1 To 2\nEnd If","For i = 1\nNext","For unknown = 1 To 2\nNext","For flag = 1 To 2\nNext","While True\nLoop","Do While True\nLoop Until False","Exit For","Exit Do","Exit While","For i = 1 To 2\nExit Do\nNext","Next","Loop","Wend","If True Then For i = 1 To 2\nNext"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nDim i As Long\nDim flag As Boolean\n{s}\nEnd Sub\n")).is_err(),"{s}");
    }
}
#[test]
fn invalid_loop_step() {
    let dir=std::env::temp_dir().join(format!("xps-loop-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    let source=dir.join("invalid.xps");
    for (step,error) in [("0","For Step cannot be zero"),("0.5","For Step cannot be zero"),("Null","cannot convert Null")] {
        fs::write(&source,format!("Sub Main()\nDim i As Long\nFor i = 1 To 2 Step {step}\nPrint i\nNext\nEnd Sub\n")).unwrap();
        let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&source).output().unwrap();
        assert!(!out.status.success(),"{step}");
        assert!(String::from_utf8_lossy(&out.stderr).contains(error),"{step}: {}",String::from_utf8_lossy(&out.stderr));
    }
}


#[test]
fn native_jump_regression() {
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/jumps.xps");
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),include_str!("jumps.expected").replace("\r\n","\n"));
}
#[test]
fn invalid_jump_targets() {
    for s in ["GoTo missing","GoSub missing","target:\nTARGET:","If True Then\ninside:\nEnd If\nGoTo inside","If True Then GoTo missing","GoTo target\nDim v As Long\nother:"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\n{s}\nEnd Sub\n")).is_err(),"{s}");
    }
    assert!(xpscriptext::compile("Sub F()\nelsewhere:\nEnd Sub\nSub Main()\nGoTo elsewhere\nEnd Sub\n").is_err());
}
#[test]
fn return_requires_gosub_at_runtime() {
    let dir=std::env::temp_dir().join(format!("xps-return-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    let source=dir.join("return.xps");
    fs::write(&source,"Sub Main()\nReturn\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(source).output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("Return without GoSub"));
}
#[test]
fn ordinary_procedure_retains_direct_codegen() {
    let native=xpscriptext::compile("Sub Main()\nPrint 1\nEnd Sub\n").unwrap();
    assert!(!native.contains("let mut __pc:usize"));
}
