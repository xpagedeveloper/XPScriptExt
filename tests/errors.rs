use std::{fs,process::Command,time::{SystemTime,UNIX_EPOCH}};
#[test]
fn structured_native_errors() {
    let dir=std::env::temp_dir().join(format!("xps-error-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    let source=dir.join("error.xps");
    let cases=[
        ("Sub Main()\nError 123, \"expected-error\"\nPrint \"wrong\"\nEnd Sub\n","XPScript error 123 at main:2: expected-error"),
        ("Sub Main()\nError 53\nEnd Sub\n","XPScript error 53 at main:2: File not found"),
        ("Sub Main()\nError 999\nEnd Sub\n","XPScript error 999 at main:2: XPScript error 999"),
        ("Sub Main()\nError 5, \"\"\nEnd Sub\n","XPScript error 5 at main:2: "),
        ("Sub Main()\nPrint 1 / 0\nEnd Sub\n","XPScript error 11 at main:2: Division by zero"),
        ("Sub Main()\nPrint 1 \\ 0\nEnd Sub\n","XPScript error 11 at main:2: Division by zero"),
        ("Sub Main()\nPrint 1 Mod 0\nEnd Sub\n","XPScript error 11 at main:2: Division by zero"),
        ("Sub Main()\nDim v As Variant\nv = 1 / 0\nEnd Sub\n","XPScript error 11 at main:3: Division by zero"),
        ("Sub Main()\nPrint CCur(1)/CCur(0)\nEnd Sub\n","XPScript error 11 at main:2: Currency division by zero"),
        ("Sub Main()\nDim b As Byte\nb = 256\nEnd Sub\n","XPScript error 6 at main:3: Byte overflow"),
        ("Sub Main()\nPrint CLng(9223372036854775807) + 1\nEnd Sub\n","XPScript error 6 at main:2: integer overflow"),
        ("Sub Main()\nPrint CInt(\"bad\")\nEnd Sub\n","XPScript error 13 at main:2: invalid numeric conversion"),
        ("Function F() As Long\nError 123, \"nested\"\nEnd Function\nSub Main()\nPrint F()\nEnd Sub\n","XPScript error 123 at f:2: nested"),
        ("Sub Worker()\nError 124\nEnd Sub\nSub Main()\nCall Worker()\nEnd Sub\n","XPScript error 124 at worker:2: XPScript error 124"),
        ("Function F() As Long\nF = 1\nEnd Function\nSub Main()\nPrint F() / 0\nEnd Sub\n","XPScript error 11 at main:5: Division by zero"),
        ("Sub Main()\nIf False Then\nPrint \"wrong\"\nElseIf 1 / 0 > 0 Then\nPrint \"wrong\"\nEnd If\nEnd Sub\n","XPScript error 11 at main:4: Division by zero"),
        ("Sub Main()\nDim i As Long\nWhile 1 / (1 - i) > 0\ni = i + 1\nWend\nEnd Sub\n","XPScript error 11 at main:3: Division by zero"),
        ("Sub Main()\nDo\nPrint \"body\"\nLoop While 1 / 0 > 0\nEnd Sub\n","XPScript error 11 at main:4: Division by zero"),
        ("Sub Main()\nGoTo Target\nTarget:\nError 123, \"cfg\"\nEnd Sub\n","XPScript error 123 at main:4: cfg"),
        ("Sub Main()\nGoTo Target\nTarget:\nDo\nPrint \"body\"\nLoop Until 1 / 0 > 0\nEnd Sub\n","XPScript error 11 at main:6: Division by zero"),
        ("Sub Main()\nReturn\nEnd Sub\n","XPScript error 5 at main:2: Return without GoSub"),
        ("Sub Main()\nError 2147483648\nEnd Sub\n","XPScript error 6 at main:2: Error number overflow"),
    ];
    for (program,expected) in cases {
        fs::write(&source,program).unwrap();
        let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&source).output().unwrap();
        assert_eq!(out.status.code(),Some(1),"{program}");
        let stderr=String::from_utf8_lossy(&out.stderr);
        assert!(stderr.lines().any(|l|l==expected),"{program}\nexpected {expected:?}\nactual {stderr}");
        assert!(!stderr.contains("panicked at"),"{stderr}");
        assert!(!String::from_utf8_lossy(&out.stdout).contains("wrong"),"{program}");
    }
}
#[test]
fn invalid_error_syntax() {
    for s in ["Error","Error , \"bad\"","Error 5,","Error 5, \"bad\", 7"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\n{s}\nEnd Sub\n")).is_err(),"{s}");
    }
}
