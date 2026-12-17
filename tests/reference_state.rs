use std::{path::Path,process::Command};

#[test]
fn pinned_state_reference_fixtures(){
    let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reference-state");
    for (name,expected) in [
        ("const-statements","APP_RUNTIME=C:\\Program Files\\Sample\\Runtime\nTEXT_VALUE=hello\nINTEGER_VALUE=42\nLONG_VALUE=2147483648\nDOUBLE_VALUE=12.5\nBOOLEAN_VALUE=True\nINFERRED_INTEGER=7\nINFERRED_LONG=2147483648\nINFERRED_DOUBLE=3.25\nINFERRED_BOOLEAN=False\nCONST_STATEMENTS=OK\n"),
        ("module-globals","GLOBALCOUNT=2\nGLOBALNAME=XPScript\nGLOBALENABLED=True\n"),
        ("variant-global-static-empty","GLOBAL_TYPE=EMPTY\nGLOBAL_DT=0\nGLOBAL_ISEMPTY=True\nGLOBAL_ISNULL=False\nSTATIC_FIRST_TYPE=EMPTY\nSTATIC_FIRST_DT=0\nSTATIC_FIRST_ISEMPTY=True\nSTATIC_FIRST_ISNULL=False\nSTATIC_RETAINED=73\n"),
    ]{
        let path=root.join(format!("{name}.xps"));
        for debug in [false,true]{
            let mut cmd=Command::new(env!("CARGO_BIN_EXE_xpscriptext"));
            cmd.arg("run").arg(&path);
            if debug{cmd.arg("--debug");}
            let output=cmd.output().unwrap();
            assert!(output.status.success(),"{name}: {}",String::from_utf8_lossy(&output.stderr));
            assert_eq!(String::from_utf8(output.stdout).unwrap().replace("\r\n","\n"),expected,"{name}");
        }
    }
}

#[test]
fn pinned_null_assignment_error(){
    let path=Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reference-state/null-module-global-assignment-error.xps");
    let error=xpscriptext::compile_file(&path).unwrap_err();
    assert!(error.contains("Null requires a Variant target"),"{error}");
    for debug in [false,true]{
        let mut cmd=Command::new(env!("CARGO_BIN_EXE_xpscriptext"));
        cmd.arg("validate").arg(&path);
        if debug{cmd.arg("--debug");}
        let output=cmd.output().unwrap();
        assert_eq!(output.status.code(),Some(1));
        assert!(output.stdout.is_empty());
        let diagnostic=String::from_utf8_lossy(&output.stderr);
        assert!(diagnostic.contains("Null requires a Variant target"),"{diagnostic}");
        assert!(!diagnostic.contains("XPScript error 13 at"),"{diagnostic}");
    }
}

#[test]
fn module_visibility_and_entry_validation(){
    for source in [
        "Public x As Long\nPrivate X As Long\nSub Main()\nEnd Sub",
        "Sub Main()\nPublic x As Long\nEnd Sub",
        "Sub Initialize(x As Long)\nEnd Sub",
        "Function Initialize() As Long\nEnd Function",
        "Sub Worker()\nEnd Sub",
    ]{
        assert!(xpscriptext::compile(source).is_err(),"{source}");
    }
    let generated=xpscriptext::compile("Sub Initialize()\nEnd Sub\nSub Main()\nEnd Sub").unwrap();
    assert!(generated.contains("run_program(p_main)"));
    let generated=xpscriptext::compile("Sub Initialize()\nEnd Sub").unwrap();
    assert!(generated.contains("run_program(p_initialize)"));
}

#[test]
fn visibility_arrays_native(){
    let path=Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reference-state/visibility-arrays.xps");
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(path).output().unwrap();
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8(output.stdout).unwrap().replace("\r\n","\n"),"3\n5\n");
}
