use xpscriptext::{charset::{Charset,encode_text,decode_bytes,decode_text_input},compile,compile_bytes};
use std::{fs,process::Command,time::{SystemTime,UNIX_EPOCH}};
#[test]
fn text_input_bom_detection() {
    let s="Åä€😀\u{feff}";
    for (bom,charset) in [(&[0xef,0xbb,0xbf][..],Charset::Utf8),(&[0xff,0xfe][..],Charset::Utf16Le),(&[0xfe,0xff][..],Charset::Utf16Be)] {
        let mut bytes=bom.to_vec();
        bytes.extend(encode_text(s,charset));
        assert_eq!(decode_text_input(&bytes,Charset::Latin1).unwrap(),s);
        assert_eq!(decode_text_input(bom,Charset::Utf8).unwrap(),"");
    }
    assert_eq!(decode_text_input(s.as_bytes(),Charset::Utf8).unwrap(),s);
    assert_eq!(decode_text_input(&[0xe5],Charset::Latin1).unwrap(),"å");
    assert_eq!(decode_bytes(&[0xef,0xbb,0xbf,65],Charset::Utf8).unwrap(),"\u{feff}A");
    assert_eq!(decode_text_input(&[0xef,0xbb,0xbf,0xef,0xbb,0xbf,65],Charset::Utf8).unwrap(),"\u{feff}A");
    for invalid in [&[0xff,0xfe,0,0][..],&[0,0,0xfe,0xff],&[0xef,0xbb],&[0xef,0xbb,0xbf,0xff],&[0xff,0xfe,65],&[0xfe,0xff,0xd8,0]] {
        assert!(decode_text_input(invalid,Charset::Utf8).is_err(),"{invalid:?}");
    }
}
#[test]
fn source_bom_compilation() {
    let s="Sub Main()\nPrint \"Åä€😀\u{feff}\"\nEnd Sub\n";
    let expected=compile(s).unwrap();
    assert_eq!(compile_bytes(s.as_bytes()).unwrap(),expected);
    assert_eq!(compile(&format!("\u{feff}{s}")).unwrap(),expected);
    for (bom,charset) in [(&[0xef,0xbb,0xbf][..],Charset::Utf8),(&[0xff,0xfe][..],Charset::Utf16Le),(&[0xfe,0xff][..],Charset::Utf16Be)] {
        let mut bytes=bom.to_vec();bytes.extend(encode_text(s,charset));
        assert_eq!(compile_bytes(&bytes).unwrap(),expected);
    }
    assert!(compile_bytes(format!("\u{feff}\u{feff}{s}").as_bytes()).is_err());
    assert!(compile_bytes(&[0xff]).is_err());
}
#[test]
fn cli_reads_bom_and_preserves_payload() {
    let dir=std::env::temp_dir().join(format!("xps-bom-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    let path=dir.join("unicode source.xps");
    let source="Option Charset \"latin-1\"\nSub Main()\nPrint \"Åä€😀\"\nPrint LenB(\"å\")\nPrint Base64Encode(Base64Decode(\"77u/QQ==\",\"utf-8\"),\"utf-8\")\nEnd Sub\n";
    for (bom,charset) in [(&[0xef,0xbb,0xbf][..],Charset::Utf8),(&[0xff,0xfe][..],Charset::Utf16Le),(&[0xfe,0xff][..],Charset::Utf16Be)] {
        let mut bytes=bom.to_vec();bytes.extend(encode_text(source,charset));
        fs::write(&path,bytes).unwrap();
        let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
        assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"Åä€😀\n1\n77u/QQ==\n");
    }
    fs::write(&path,[0xef,0xbb,0xbf,0xff]).unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("validate").arg(&path).output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("invalid UTF-8"));
}
