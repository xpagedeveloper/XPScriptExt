use std::{fs, path::PathBuf, process::Command, time::{SystemTime,UNIX_EPOCH}};
struct Temp(PathBuf);
impl Drop for Temp { fn drop(&mut self) { let _=fs::remove_dir_all(&self.0); } }

#[test]
fn option_charset_native() {
    let dir=Temp(std::env::temp_dir().join(format!("xps-charset-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos())));
    fs::create_dir(&dir.0).unwrap();
    let path=dir.0.join("charset.xps");
    let cases=[
        ("latin-1","1\nå\nå\nå\n2\n5Q==\n5Q==\n5Q==\n?\nPw==\n"),
        ("iso-8859-1","1\nå\nå\nå\n2\n5Q==\n5Q==\n5Q==\n?\nPw==\n"),
        ("windows-1252","1\nå\nå\nå\n2\n5Q==\n5Q==\n5Q==\n€\ngA==\n"),
        ("cp1252","1\nå\nå\nå\n2\n5Q==\n5Q==\n5Q==\n€\ngA==\n"),
        ("iso-8859-15","1\nå\nå\nå\n2\n5Q==\n5Q==\n5Q==\n€\npA==\n"),
        ("utf-8","2\n�\n�\n�\n3\nw6U=\nw6U=\nw6U=\n�\n4oKs\n"),
        ("ascii","1\n?\n?\n?\n2\nPw==\nPw==\nPw==\n?\nPw==\n"),
    ];
    for (name,expected) in cases {
        let src=format!("Option Charset \"{name}\"\nOption Declare\nSub Main()\nPrint LenB(\"å\")\nPrint LeftB(\"åx\",1)\nPrint RightB(\"xå\",1)\nPrint MidB(\"aåb\",2,1)\nPrint InStrB(\"åx\",\"x\")\nPrint Base64Encode(\"å\")\nPrint Base64Encode(\"å\",\"default\")\nPrint Base64Encode(\"å\",\"\")\nPrint LeftB(\"€\",1)\nPrint Base64Encode(\"€\")\nPrint Base64Encode(\"å\",\"utf-8\")\nPrint Base64Decode(\"5Q==\",\"iso-8859-1\")\nPrint Base64Decode(Base64Encode(\"å\"))\nPrint UrlEncode(\"å\")\nEnd Sub\n");
        fs::write(&path,src).unwrap();
        let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
        assert!(out.status.success(),"{name}: {}",String::from_utf8_lossy(&out.stderr));
        let roundtrip=if name=="ascii" {"?"} else {"å"};
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),format!("{expected}w6U=\nå\n{roundtrip}\n%C3%A5\n"),"{name}");
    }
    fs::write(&path,"Option Declare\nOption Charset \"utf-16be\"\nSub Main()\nPrint LenB(\"å\")\nPrint Base64Encode(\"å\")\nPrint LeftB(\"å\",1)\nPrint RightB(\"aå\",2)\nPrint InStrB(\"åx\",\"x\")\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"2\nAOU=\n�\nå\n3\n");
}
#[test]
fn invalid_charset_directives() {
    for s in ["Option Charset \"unknown\"\n","Option Charset windows-1252\n","Option Charset \"utf-8\"\nOption Charset \"latin-1\"\n","Option Charset 1252\n"] {
        assert!(xpscriptext::compile(&format!("{s}Sub Main()\nEnd Sub\n")).is_err(),"{s}");
    }
    assert!(xpscriptext::compile("Sub Main()\nOption Charset \"latin-1\"\nEnd Sub").is_err());
    let json=xpscriptext::builtins::json("charset");
    assert!(json.contains("\"kind\":\"directive\"") && json.contains("\"qualifiedName\":\"Option Charset\""));
}
