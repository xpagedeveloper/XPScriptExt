use std::{fs,process::Command,time::{SystemTime,UNIX_EPOCH}};
#[test]
fn error_inspection_native_regression() {
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/error-inspection.xps");
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),include_str!("error-inspection.expected").replace("\r\n","\n"));
}
#[test]
fn migrated_validation_errors_are_recoverable() {
    let dir=std::env::temp_dir().join(format!("xps-inspect-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    let source=dir.join("inspect.xps");
    let cases=[
        ("Print UChr(55296)",5),("Print Chr(65536)",5),("Print Round(1,16)",5),
        ("Print InStr(1,\"abc\",\"a\",4)",5),("Print String(999999999,\"x\")",5),
        ("Print StrConv(\"abc\",4)",5),("Print LSet(\"a\",999999999)",5),
        ("Print LeftB(\"abc\",2147483648)",6),("Print Base64Decode(\"A===\")",13),
        ("Print Base64Decode(\"abc\")",13),("Print Base64Decode(\"Zg==AAAA\")",13),
        ("Print Base64Decode(\"/w==\")",13),("Print Base64Encode(\"abc\",\"unknown\")",5),
        ("Print CDate(\"2023-02-29\")",13),("Print DateNumber(0,1,1)",5),
        ("Print Weekday(\"2024-01-01\",0)",5),("Print MonthName(13)",5),
        ("Print DateAdd(\"bad\",1,0)",5),("Print DateAdd(\"d\",-1,\"0001-01-01\")",6),
        ("Print TimeValue(\"24:00:00\")",13),("Randomize 2147483648",6),
        ("Print Sqr(-1)",5),("Print Exp(1000)",6),("Print CInt(\"bad\")",13),
    ];
    let mut program=String::from("Sub Main()\nOn Error Resume Next\n");
    let mut expected=String::new();
    for (statement,number) in cases {
        program.push_str(statement);program.push_str("\nPrint Err\n");
        expected.push_str(&format!("{number}\n"));
    }
    program.push_str("Dim dynamicValue As Variant\ndynamicValue = CDbl(\"1e308\") * CDbl(\"1e308\")\nPrint Err\nEnd Sub\n");
    expected.push_str("6\n");
    fs::write(&source,program).unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),expected);
    assert!(!String::from_utf8_lossy(&out.stderr).contains("panicked"));
    fs::write(&source,b"\xef\xbb\xbfSub Main()\r\nOn Error GoTo H\r\n' comment\r\n\r\nPrint CInt(\"bad\")\r\nExit Sub\r\nH:\r\nPrint Erl\r\nEnd Sub\r\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"5\n");
}
#[test]
fn error_inspection_metadata_and_arity() {
    for name in ["Err","Erl","Error","Error$"] {
        assert!(xpscriptext::builtins::find(name).is_some());
        assert!(xpscriptext::builtins::json(name).contains(&format!("\"name\":\"{name}\"")));
    }
    for e in ["Err(1)","Erl(1)","Error(1,2)","Error$(1,2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {e}\nEnd Sub\n")).is_err());
    }
}
