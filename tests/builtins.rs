use std::process::Command;
#[test]
fn asc_returns_the_first_utf16_code_unit_or_zero_for_empty_text(){
    let path=std::env::temp_dir().join(format!("xps-asc-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nPrint Asc(\"A\")\nPrint Asc(\"éclair\")\nPrint Asc(\"😀\")\nPrint Asc(\"\")\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"65\n233\n55357\n0\n");
}
#[test]
fn chr_converts_utf16_units_and_rejects_out_of_range_codes(){
    let path=std::env::temp_dir().join(format!("xps-chr-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nPrint Chr(65)\nPrint Chr(233)\nPrint Chr(55296)\nOn Error Resume Next\nPrint Chr(65536)\nPrint Err\nPrint Chr(-1)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"A\né\n�\n5\n5\n");
}
#[test]
fn fulltrim_collapses_lotuscript_whitespace_only(){
    let path=std::env::temp_dir().join(format!("xps-fulltrim-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nPrint FullTrim(\"  a \" & Chr(9) & \" b \" & Chr(13) & Chr(10) & \"c \" & Chr(10) & \" \" )\nPrint FullTrim(\"a  b\")\nPrint FullTrim(\"   \" )\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"a b c\na  b\n\n");
}
#[test]
fn instr_obeys_positive_start_and_empty_string_rules(){
    let path=std::env::temp_dir().join(format!("xps-instr-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nPrint InStr(\"\",\"\")\nPrint InStr(\"abc\",\"\")\nPrint InStr(3,\"abc\",\"\")\nPrint InStr(4,\"abc\",\"\")\nPrint InStr(4,\"abc\",\"b\")\nPrint InStr(\"a😀b\",\"b\")\nPrint InStr(1,\"aBc\",\"BC\",1)\nOn Error Resume Next\nPrint InStr(0,\"abc\",\"a\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"0\n1\n3\n0\n0\n4\n2\n5\n");
}
#[test]
fn instrb_obeys_positive_byte_start_and_empty_string_rules(){
    let path=std::env::temp_dir().join(format!("xps-instrb-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nPrint InStrB(\"\",\"\")\nPrint InStrB(\"abc\",\"\")\nPrint InStrB(3,\"abc\",\"\")\nPrint InStrB(4,\"abc\",\"\")\nPrint InStrB(4,\"abc\",\"b\")\nPrint InStrB(\"åx\",\"x\")\nPrint InStrB(2,\"åx\",\"x\")\nOn Error Resume Next\nPrint InStrB(0,\"abc\",\"a\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"0\n1\n3\n0\n0\n3\n3\n5\n");
}
#[test]
fn lcase_uses_locale_independent_unicode_lowercase_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-lcase-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint LCase(\"ABC ÅÄÖ É\")\nPrint LCase(\"ΟΣ İ ß\")\nPrint LCase(\"\")\nPrint LCase(123)\nPrint LCase(True)\nPrint LCase(v)\nPrint LCase(Null)\nOn Error Resume Next\nPrint LCase(Array(\"A\"))\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"abc åäö é\nος i\u{307} ß\n\n123\ntrue\n\n\n13\n");
}
#[test]
fn left_returns_utf16_prefix_with_clamped_count_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-left-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint \"[\" & Left(\"abcdef\",2) & \"]\"\nPrint \"[\" & Left(\"abcdef\",0) & \"]\"\nPrint \"[\" & Left(\"abcdef\",-1) & \"]\"\nPrint \"[\" & Left(\"abcdef\",99) & \"]\"\nPrint \"[\" & Left(\"\",3) & \"]\"\nPrint \"[\" & Left(\"a😀b\",2) & \"]\"\nPrint \"[\" & Left(\"a😀b\",3) & \"]\"\nPrint \"[\" & Left(\"e\u{301}x\",1) & \"]\"\nPrint \"[\" & Left(\"e\u{301}x\",2) & \"]\"\nPrint \"[\" & Left(12345,2) & \"]\"\nPrint \"[\" & Left(True,2) & \"]\"\nPrint \"[\" & Left(v,2) & \"]\"\nPrint \"[\" & Left(Null,2) & \"]\"\nPrint \"[\" & Left(\"abcdef\",2.5) & \"]\"\nPrint \"[\" & Left(\"abcdef\",3.5) & \"]\"\nPrint \"[\" & Left(\"abcdef\",\"2\") & \"]\"\nPrint \"[\" & Left(\"abc\",2147483648) & \"]\"\nOn Error Resume Next\nPrint Left(Array(\"abc\"),2)\nPrint Err\nPrint Left(\"abc\",Null)\nPrint Err\nPrint Left(\"abc\",\"x\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"[ab]\n[]\n[]\n[abcdef]\n[]\n[a�]\n[a😀]\n[e]\n[e\u{301}]\n[12]\n[Tr]\n[]\n[]\n[ab]\n[abcd]\n[ab]\n[abc]\n13\n13\n13\n");
}
#[test]
fn len_counts_utf16_units_in_scalar_text_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-len-{}.xps",std::process::id()));
    std::fs::write(&path,"Type Inner\n    number As Integer\nEnd Type\nSub Main()\nDim v As Variant\nDim item As Inner\nPrint Len(\"abc\")\nPrint Len(\"\")\nPrint Len(\"åäö\")\nPrint Len(\"😀\")\nPrint Len(\"a😀b\")\nPrint Len(\"e\u{301}\")\nPrint Len(12345)\nPrint Len(-1.5)\nPrint Len(True)\nPrint Len(v)\nPrint Len(Null)\nOn Error Resume Next\nPrint Len(Array(\"abc\"))\nPrint Err\nPrint Len(item)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"3\n0\n3\n2\n4\n2\n5\n4\n4\n0\n0\n13\n13\n");
}
#[test]
fn ltrim_trim_rtrim_remove_unicode_whitespace_and_coerce_scalars(){
    let path=std::env::temp_dir().join(format!("xps-ltrim-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint \"[\" & LTrim(\"  a b  \") & \"]\"\nPrint \"[\" & LTrim(Chr(9) & Chr(13) & Chr(10) & \" a\") & \"]\"\nPrint Len(LTrim(\"\u{a0}a\"))\nPrint Len(LTrim(\"\u{2003}a\"))\nPrint \"[\" & LTrim(\" \" & Chr(9)) & \"]\"\nPrint \"[\" & LTrim(\"\") & \"]\"\nPrint \"[\" & Trim(Chr(9) & \" a b \" & Chr(13) & Chr(10)) & \"]\"\nPrint Len(Trim(\"\u{a0}a\u{a0}\"))\nPrint \"[\" & RTrim(\"  a b\" & Chr(9) & Chr(13) & Chr(10)) & \"]\"\nPrint Len(RTrim(\"a\u{a0}\"))\nPrint \"[\" & LTrim(123) & \"]\"\nPrint \"[\" & LTrim(True) & \"]\"\nPrint \"[\" & LTrim(v) & \"]\"\nPrint \"[\" & LTrim(Null) & \"]\"\nOn Error Resume Next\nPrint LTrim(Array(\" a\"))\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"[a b  ]\n[a]\n1\n1\n[]\n[]\n[a b]\n1\n[  a b]\n1\n[123]\n[True]\n[]\n[]\n13\n");
}
#[test]
fn rtrim_removes_trailing_unicode_whitespace_and_coerces_scalars(){
    for expression in ["RTrim()","RTrim(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(),"{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-rtrim-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint \"[\" & RTrim(\"  a b  \") & \"]\"\nPrint \"[\" & RTrim(\"a b\" & Chr(9) & Chr(13) & Chr(10)) & \"]\"\nPrint Len(RTrim(\"a\u{a0}\"))\nPrint Len(RTrim(\"a\u{2003}\"))\nPrint Len(RTrim(\"a\u{200b}\"))\nPrint \"[\" & RTrim(\" \" & Chr(9)) & \"]\"\nPrint \"[\" & RTrim(\"\") & \"]\"\nPrint \"[\" & RTrim(123) & \"]\"\nPrint \"[\" & RTrim(True) & \"]\"\nPrint \"[\" & RTrim(v) & \"]\"\nPrint \"[\" & RTrim(Null) & \"]\"\nOn Error Resume Next\nPrint RTrim(Array(\"a \"))\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"[  a b]\n[a b]\n1\n1\n2\n[]\n[]\n[123]\n[True]\n[]\n[]\n13\n");
}
#[test]
fn space_returns_clamped_rounded_count_and_rejects_invalid_counts(){
    for expression in ["Space()","Space(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(),"{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-space-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint \"[\" & Space(3) & \"]\"\nPrint \"[\" & Space(0) & \"]\"\nPrint \"[\" & Space(-3) & \"]\"\nPrint Len(Space(2.5))\nPrint Len(Space(3.5))\nPrint Len(Space(\"4\"))\nPrint Len(Space(v))\nPrint Len(Space(True))\nPrint Len(Space(100000))\nOn Error Resume Next\nPrint Space(Null)\nPrint Err\nPrint Space(\"x\")\nPrint Err\nPrint Space(Array(3))\nPrint Err\nPrint Space(16777217)\nPrint Err\nPrint Space(2147483648)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"[   ]\n[]\n[]\n2\n4\n4\n0\n0\n100000\n13\n13\n13\n5\n5\n");
}
#[test]
fn str_formats_numbers_with_sign_space_and_coerces_scalars(){
    for expression in ["Str()","Str(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(),"{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-str-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint \"[\" & Str(42) & \"]\"\nPrint \"[\" & Str(-42) & \"]\"\nPrint \"[\" & Str(0) & \"]\"\nPrint \"[\" & Str(1.5) & \"]\"\nPrint \"[\" & Str(-2.25) & \"]\"\nPrint \"[\" & Str(1000000) & \"]\"\nPrint \"[\" & Str(2147483648) & \"]\"\nPrint \"[\" & Str(0.00001) & \"]\"\nPrint \"[\" & Str(100000000000000000000.0) & \"]\"\nPrint \"[\" & Str(\"42\") & \"]\"\nPrint \"[\" & Str(\"-42\") & \"]\"\nPrint \"[\" & Str(\"abc\") & \"]\"\nPrint \"[\" & Str(True) & \"]\"\nPrint \"[\" & Str(CCur(1.5)) & \"]\"\nPrint \"[\" & Str(v) & \"]\"\nPrint \"[\" & Str(Null) & \"]\"\nOn Error Resume Next\nPrint Str(Array(42))\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"[ 42]\n[-42]\n[ 0]\n[ 1.5]\n[-2.25]\n[ 1000000]\n[ 2147483648]\n[ 0.00001]\n[ 100000000000000000000]\n[ 42]\n[-42]\n[abc]\n[True]\n[ 1.5]\n[0]\n[]\n13\n");
}
#[test]
fn strcompare_uses_ordinal_utf16_with_ascii_case_folding(){
    for expression in ["StrCompare(\"a\")","StrCompare(\"a\",\"b\",0,1)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(),"{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-strcompare-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint StrCompare(\"a\",\"b\")\nPrint StrCompare(\"b\",\"a\")\nPrint StrCompare(\"a\",\"a\")\nPrint StrCompare(\"ab\",\"abc\",0)\nPrint StrCompare(\"abc\",\"ab\",0)\nPrint StrCompare(\"\",\"a\")\nPrint StrCompare(\"\",\"\")\nPrint StrCompare(\"A\",\"a\",0)\nPrint StrCompare(\"A\",\"a\",1)\nPrint StrCompare(\"a\",\"B\",0)\nPrint StrCompare(\"a\",\"B\",1)\nPrint StrCompare(\"\u{c5}\",\"\u{e5}\",1)\nPrint StrCompare(\"\u{1f600}\",\"\u{fffd}\")\nPrint StrComp(\"a\",\"A\",1)\nPrint StrCompare(123,45)\nPrint StrCompare(True,\"True\")\nPrint StrCompare(v,\"\")\nPrint StrCompare(Null,\"\")\nPrint StrCompare(\"A\",\"a\",0.5)\nPrint StrCompare(\"A\",\"a\",\"1\")\nOn Error Resume Next\nPrint StrCompare(Array(\"a\"),\"a\")\nPrint Err\nPrint StrCompare(\"a\",Array(\"a\"))\nPrint Err\nPrint StrCompare(\"a\",\"a\",Null)\nPrint Err\nPrint StrCompare(\"a\",\"a\",\"x\")\nPrint Err\nPrint StrCompare(\"a\",\"a\",2)\nPrint Err\nPrint StrCompare(\"a\",\"a\",4)\nPrint Err\nPrint StrCompare(\"a\",\"a\",5)\nPrint Err\nPrint StrCompare(\"a\",\"a\",-1)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"-1\n1\n0\n-1\n1\n-1\n0\n-1\n0\n1\n-1\n-1\n-1\n0\n-1\n0\n0\n0\n-1\n0\n13\n13\n13\n13\n5\n5\n5\n5\n");
}
#[test]
fn mid_returns_utf16_slice_with_clamped_start_and_count_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-mid-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint \"[\" & Mid(\"abcdef\",2,3) & \"]\"\nPrint \"[\" & Mid(\"abcdef\",2) & \"]\"\nPrint \"[\" & Mid(\"abcdef\",1) & \"]\"\nPrint \"[\" & Mid(\"abcdef\",0) & \"]\"\nPrint \"[\" & Mid(\"abcdef\",-3,2) & \"]\"\nPrint \"[\" & Mid(\"abcdef\",7) & \"]\"\nPrint \"[\" & Mid(\"abcdef\",99,2) & \"]\"\nPrint \"[\" & Mid(\"abcdef\",2,0) & \"]\"\nPrint \"[\" & Mid(\"abcdef\",2,-1) & \"]\"\nPrint \"[\" & Mid(\"abcdef\",4,99) & \"]\"\nPrint \"[\" & Mid(\"\",1) & \"]\"\nPrint \"[\" & Mid(\"a\u{1f600}b\",2,2) & \"]\"\nPrint \"[\" & Mid(\"a\u{1f600}b\",2,1) & \"]\"\nPrint \"[\" & Mid(\"a\u{1f600}b\",3) & \"]\"\nPrint \"[\" & Mid(\"a\u{1f600}b\",4) & \"]\"\nPrint \"[\" & Mid(\"e\u{301}x\",2,1) & \"]\"\nPrint \"[\" & Mid(12345,2,2) & \"]\"\nPrint \"[\" & Mid(True,2,2) & \"]\"\nPrint \"[\" & Mid(v,1) & \"]\"\nPrint \"[\" & Mid(Null,1) & \"]\"\nPrint \"[\" & Mid(\"abcdef\",2.5,2) & \"]\"\nPrint \"[\" & Mid(\"abcdef\",3.5,2) & \"]\"\nPrint \"[\" & Mid(\"abcdef\",1,3.5) & \"]\"\nPrint \"[\" & Mid(\"abcdef\",\"2\",\"3\") & \"]\"\nPrint \"[\" & Mid(\"abcdef\",2147483648) & \"]\"\nPrint \"[\" & Mid(\"abc\",2,2147483648) & \"]\"\nOn Error Resume Next\nPrint Mid(Array(\"abc\"),1)\nPrint Err\nPrint Mid(\"abc\",Null)\nPrint Err\nPrint Mid(\"abc\",\"x\")\nPrint Err\nPrint Mid(\"abc\",1,Null)\nPrint Err\nPrint Mid(\"abc\",1,\"x\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"[bcd]\n[bcdef]\n[abcdef]\n[abcdef]\n[ab]\n[]\n[]\n[]\n[]\n[def]\n[]\n[\u{1f600}]\n[\u{fffd}]\n[\u{fffd}b]\n[b]\n[\u{301}]\n[23]\n[ru]\n[]\n[]\n[bc]\n[de]\n[abcd]\n[bcd]\n[]\n[bc]\n13\n13\n13\n13\n13\n");
}
#[test]
fn replace_scalar_utf16_start_count_compare_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-replace-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint Replace(\"a-a-a\",\"a\",\"b\")\nPrint Replace(\"a-a-a\",\"a\",\"b\",3,1)\nPrint Replace(\"a-a-a\",\"a\",\"b\",0)\nPrint Replace(\"a-a-a\",\"a\",\"b\",-3)\nPrint Replace(\"a-a-a\",\"a\",\"b\",99)\nPrint Replace(\"aaa\",\"aa\",\"b\",2)\nPrint Replace(\"aaa\",\"aa\",\"b\")\nPrint Replace(\"a-a-a\",\"a\",\"b\",1,0)\nPrint Replace(\"a-a-a\",\"a\",\"b\",1,2)\nPrint Replace(\"a-a-a\",\"a\",\"b\",1,-2)\nPrint Replace(\"abc\",\"\",\"x\")\nPrint \"[\" & Replace(\"\",\"a\",\"x\") & \"]\"\nPrint Replace(\"a-a-a\",\"a\",\"\")\nPrint Replace(\"AaA\",\"a\",\"x\")\nPrint Replace(\"AaA\",\"a\",\"x\",1,-1,1)\nPrint Replace(\"Åå\",\"å\",\"x\",1,-1,1)\nPrint Replace(\"a\",\"a\",\"aa\")\nPrint Replace(\"a\u{1f600}b\",\"\u{1f600}\",\"x\")\nPrint Replace(\"a\u{1f600}b\",\"b\",\"x\",3)\nPrint Replace(12321,2,\"x\")\nPrint Replace(True,\"ru\",\"X\")\nPrint Replace(\"a1a\",1,\"x\")\nPrint Replace(\"aaa\",\"a\",2)\nPrint \"[\" & Replace(v,\"a\",\"x\") & \"]\"\nPrint \"[\" & Replace(Null,\"a\",\"x\") & \"]\"\nPrint Replace(\"abc\",Null,\"x\")\nPrint Replace(\"a-a\",\"a\",Null)\nPrint Replace(\"a-a-a\",\"a\",\"b\",2.5,1)\nPrint Replace(\"a-a-a\",\"a\",\"b\",1,1.5)\nPrint Replace(\"a-a-a\",\"a\",\"b\",\"3\",\"1\")\nPrint Replace(\"a-a-a\",\"a\",\"b\",2147483648)\nPrint Replace(\"a-a-a\",\"a\",\"b\",1,2147483648)\nOn Error Resume Next\nPrint Replace(Array(\"a\"),\"a\",\"b\")\nPrint Err\nPrint Replace(\"a\",Array(\"a\"),\"b\")\nPrint Err\nPrint Replace(\"a\",\"a\",Array(\"b\"))\nPrint Err\nPrint Replace(\"a\",\"a\",\"b\",Null)\nPrint Err\nPrint Replace(\"a\",\"a\",\"b\",1,Null)\nPrint Err\nPrint Replace(\"a\",\"a\",\"b\",1,-1,Null)\nPrint Err\nPrint Replace(\"a\",\"a\",\"b\",1,-1,2)\nPrint Err\nPrint Replace(\"a\",\"a\",\"b\",1,-1,\"x\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"b-b-b\na-b-a\nb-b-b\nb-b-b\na-a-a\nab\nba\na-a-a\nb-b-a\nb-b-b\nabc\n[]\n--\nAxA\nxxx\nÅx\naa\naxb\na\u{1f600}x\n1x3x1\nTXe\naxa\n222\n[]\n[]\nabc\n-\na-b-a\nb-b-a\na-b-a\na-a-a\nb-b-b\n13\n13\n13\n13\n13\n13\n5\n13\n");
}
#[test]
fn right_returns_utf16_suffix_with_clamped_count_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-right-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint \"[\" & Right(\"abcdef\",2) & \"]\"\nPrint \"[\" & Right(\"abcdef\",0) & \"]\"\nPrint \"[\" & Right(\"abcdef\",-1) & \"]\"\nPrint \"[\" & Right(\"abcdef\",99) & \"]\"\nPrint \"[\" & Right(\"\",3) & \"]\"\nPrint \"[\" & Right(\"a😀b\",2) & \"]\"\nPrint \"[\" & Right(\"a😀b\",3) & \"]\"\nPrint \"[\" & Right(\"a😀b\",1) & \"]\"\nPrint \"[\" & Right(\"e\u{301}x\",2) & \"]\"\nPrint \"[\" & Right(\"e\u{301}x\",1) & \"]\"\nPrint \"[\" & Right(12345,2) & \"]\"\nPrint \"[\" & Right(True,2) & \"]\"\nPrint \"[\" & Right(v,2) & \"]\"\nPrint \"[\" & Right(Null,2) & \"]\"\nPrint \"[\" & Right(\"abcdef\",2.5) & \"]\"\nPrint \"[\" & Right(\"abcdef\",3.5) & \"]\"\nPrint \"[\" & Right(\"abcdef\",\"2\") & \"]\"\nPrint \"[\" & Right(\"abc\",2147483648) & \"]\"\nOn Error Resume Next\nPrint Right(Array(\"abc\"),2)\nPrint Err\nPrint Right(\"abc\",Null)\nPrint Err\nPrint Right(\"abc\",\"x\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"[ef]\n[]\n[]\n[abcdef]\n[]\n[�b]\n[😀b]\n[b]\n[\u{301}x]\n[x]\n[45]\n[ue]\n[]\n[]\n[ef]\n[cdef]\n[ef]\n[abc]\n13\n13\n13\n");
}
#[test]
fn strconv_modes_aliases_unicode_case_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-strconv-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint StrConv(\"abc åäö ß\",1)\nPrint StrConv(\"ABC ÅÄÖ İ\",2)\nPrint StrConv(\"hELLO wORLD\",3)\nPrint StrConv(\"hello-world o'brien 123abc\",3)\nPrint StrConv(\"abc\",\" UPPERCASE \")\nPrint StrConv(\"ABC\",\"lower\")\nPrint StrConv(\"hello world\",\"propercase\")\nPrint StrConv(123,1)\nPrint StrConv(True,2)\nPrint \"[\" & StrConv(v,1) & \"]\"\nPrint \"[\" & StrConv(Null,1) & \"]\"\nPrint StrConv(\"ABC\",1.5)\nPrint StrConv(\"ABC\",2.5)\nOn Error Resume Next\nPrint StrConv(\"abc\",0)\nPrint Err\nPrint StrConv(\"abc\",4)\nPrint Err\nPrint StrConv(\"abc\",-1)\nPrint Err\nPrint StrConv(\"abc\",\"1\")\nPrint Err\nPrint StrConv(\"abc\",\"bad\")\nPrint Err\nPrint StrConv(Array(\"abc\"),1)\nPrint Err\nPrint StrConv(\"abc\",Null)\nPrint Err\nPrint StrConv(\"abc\",Array(1))\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"ABC ÅÄÖ SS\nabc åäö i\u{307}\nHello World\nHello-World O'brien 123Abc\nABC\nabc\nHello World\n123\ntrue\n[]\n[]\nabc\nabc\n5\n5\n5\n5\n5\n13\n13\n13\n");
}
#[test]
fn strleft_delimiter_compare_occurrences_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-strleft-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint StrLeft(\"a/b/c\",\"/\")\nPrint StrLeft(\"a/b/c\",\"/\",0,2)\nPrint \"[\" & StrLeft(\"a/b/c\",\"/\",0,3) & \"]\"\nPrint \"[\" & StrLeft(\"abc\",\"/\") & \"]\"\nPrint \"[\" & StrLeft(\"abc\",\"\") & \"]\"\nPrint \"[\" & StrLeft(\"/abc\",\"/\") & \"]\"\nPrint StrLeft(\"aXXbXXc\",\"xx\",1)\nPrint StrLeft(\"aXXbXXc\",\"xx\")\nPrint StrLeft(\"Åxåy\",\"å\",1)\nPrint StrLeft(\"aaa\",\"aa\",0,2)\nPrint StrLeft(12321,2)\nPrint StrLeft(True,\"u\")\nPrint \"[\" & StrLeft(v,\"/\") & \"]\"\nPrint \"[\" & StrLeft(Null,\"/\") & \"]\"\nPrint StrLeft(\"a/b\",Null)\nPrint StrLeft(\"a/b/c\",\"/\",\"0\",\"2\")\nOn Error Resume Next\nPrint StrLeft(\"a/b\",\"/\",4)\nPrint Err\nPrint StrLeft(\"a/b\",\"/\",0,0)\nPrint Err\nPrint StrLeft(\"a/b\",\"/\",0,-1)\nPrint Err\nPrint StrLeft(Array(\"a/b\"),\"/\")\nPrint Err\nPrint StrLeft(\"a/b\",Array(\"/\"))\nPrint Err\nPrint StrLeft(\"a/b\",\"/\",Null)\nPrint Err\nPrint StrLeft(\"a/b\",\"/\",0,Null)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"a\na/b\n[a/b/c]\n[abc]\n[abc]\n[]\na\naXXbXXc\nÅx\naaa\n1\nTr\n[]\n[]\na/b\na/b\n5\n5\n5\n13\n13\n13\n13\n");
}
#[test]
fn strleftback_delimiter_compare_occurrences_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-strleftback-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint StrLeftBack(\"a/b/c\",\"/\")\nPrint StrLeftBack(\"a/b/c\",\"/\",0,2)\nPrint \"[\" & StrLeftBack(\"a/b/c\",\"/\",0,3) & \"]\"\nPrint \"[\" & StrLeftBack(\"abc\",\"/\") & \"]\"\nPrint \"[\" & StrLeftBack(\"abc\",\"\") & \"]\"\nPrint \"[\" & StrLeftBack(\"abc/\",\"/\") & \"]\"\nPrint StrLeftBack(\"aXXbXXc\",\"xx\",1)\nPrint StrLeftBack(\"aXXbXXc\",\"xx\",1,2)\nPrint StrLeftBack(\"aaa\",\"aa\",0,2)\nPrint StrLeftBack(12321,2)\nPrint \"[\" & StrLeftBack(v,\"/\") & \"]\"\nPrint \"[\" & StrLeftBack(Null,\"/\") & \"]\"\nPrint StrLeftBack(\"a/b\",Null)\nOn Error Resume Next\nPrint StrLeftBack(\"a/b\",\"/\",5)\nPrint Err\nPrint StrLeftBack(\"a/b\",\"/\",0,0)\nPrint Err\nPrint StrLeftBack(Array(\"a/b\"),\"/\")\nPrint Err\nPrint StrLeftBack(\"a/b\",\"/\",Null)\nPrint Err\nPrint StrLeftBack(\"a/b\",\"/\",0,Null)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"a/b\na\n[a/b/c]\n[abc]\n[abc]\n[abc]\naXXb\na\naaa\n123\n[]\n[]\na/b\n5\n5\n13\n13\n13\n");
}
#[test]
fn strright_delimiter_compare_occurrences_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-strright-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint StrRight(\"a/b/c\",\"/\")\nPrint StrRight(\"a/b/c\",\"/\",0,2)\nPrint \"[\" & StrRight(\"a/b/c\",\"/\",0,3) & \"]\"\nPrint \"[\" & StrRight(\"abc\",\"/\") & \"]\"\nPrint \"[\" & StrRight(\"abc\",\"\") & \"]\"\nPrint \"[\" & StrRight(\"/abc\",\"/\") & \"]\"\nPrint \"[\" & StrRight(\"abc/\",\"/\") & \"]\"\nPrint StrRight(\"aXXbXXc\",\"xx\",1)\nPrint StrRight(\"aXXbXXc\",\"xx\",1,2)\nPrint \"[\" & StrRight(\"aaa\",\"aa\",0,2) & \"]\"\nPrint StrRight(12321,2)\nPrint \"[\" & StrRight(v,\"/\") & \"]\"\nPrint \"[\" & StrRight(Null,\"/\") & \"]\"\nPrint \"[\" & StrRight(\"a/b\",Null) & \"]\"\nOn Error Resume Next\nPrint StrRight(\"a/b\",\"/\",4)\nPrint Err\nPrint StrRight(\"a/b\",\"/\",0,-2)\nPrint Err\nPrint StrRight(Array(\"a/b\"),\"/\")\nPrint Err\nPrint StrRight(\"a/b\",Array(\"/\"))\nPrint Err\nPrint StrRight(\"a/b\",\"/\",0,Null)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"b/c\nc\n[]\n[]\n[]\n[abc]\n[]\nbXXc\nc\n[]\n321\n[]\n[]\n[]\n5\n5\n13\n13\n13\n");
}
#[test]
fn strrightback_delimiter_compare_occurrences_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-strrightback-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint StrRightBack(\"a/b/c\",\"/\")\nPrint StrRightBack(\"a/b/c\",\"/\",0,2)\nPrint \"[\" & StrRightBack(\"a/b/c\",\"/\",0,3) & \"]\"\nPrint \"[\" & StrRightBack(\"abc\",\"/\") & \"]\"\nPrint \"[\" & StrRightBack(\"abc\",\"\") & \"]\"\nPrint \"[\" & StrRightBack(\"abc/\",\"/\") & \"]\"\nPrint StrRightBack(\"aXXbXXc\",\"xx\",1)\nPrint StrRightBack(\"aXXbXXc\",\"xx\",1,2)\nPrint \"[\" & StrRightBack(\"aaa\",\"aa\",0,2) & \"]\"\nPrint StrRightBack(12321,2)\nPrint \"[\" & StrRightBack(v,\"/\") & \"]\"\nPrint \"[\" & StrRightBack(Null,\"/\") & \"]\"\nPrint \"[\" & StrRightBack(\"a/b\",Null) & \"]\"\nOn Error Resume Next\nPrint StrRightBack(\"a/b\",\"/\",5)\nPrint Err\nPrint StrRightBack(\"a/b\",\"/\",0,0)\nPrint Err\nPrint StrRightBack(Array(\"a/b\"),\"/\")\nPrint Err\nPrint StrRightBack(\"a/b\",\"/\",Null)\nPrint Err\nPrint StrRightBack(\"a/b\",\"/\",0,Null)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"c\nb/c\n[]\n[]\n[]\n[]\nc\nbXXc\n[]\n1\n[]\n[]\n[]\n5\n5\n13\n13\n13\n");
}
#[test]
fn strtoken_index_compare_empty_tokens_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-strtoken-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint StrToken(\"a,,b\",\",\",1)\nPrint \"[\" & StrToken(\"a,,b\",\",\",2) & \"]\"\nPrint StrToken(\"a,,b\",\",\",3)\nPrint StrToken(\"a,,b\",\",\",0)\nPrint StrToken(\"a,,b\",\",\",-1)\nPrint StrToken(\"a,,b\",\",\",-3)\nPrint \"[\" & StrToken(\"a,,b\",\",\",-4) & \"]\"\nPrint \"[\" & StrToken(\"a,,b\",\",\",9) & \"]\"\nPrint \"[\" & StrToken(\" hello there \",\" \",1) & \"]\"\nPrint StrToken(\" hello there \",\" \",2)\nPrint \"[\" & StrToken(\" hello there \",\" \",-1) & \"]\"\nPrint StrToken(\"a, b, c\",\", \",2)\nPrint StrToken(\"a,b\",\", \",1)\nPrint StrToken(\"aXXbXXc\",\"xx\",2,1)\nPrint StrToken(\"aXXbXXc\",\"xx\",1)\nPrint \"[\" & StrToken(\"abc\",\"\",1) & \"]\"\nPrint \"[\" & StrToken(\"abc\",\"\",-1) & \"]\"\nPrint \"[\" & StrToken(\"abc\",\"\",2) & \"]\"\nPrint StrToken(12321,2,2)\nPrint \"[\" & StrToken(v,\",\",1) & \"]\"\nPrint \"[\" & StrToken(Null,\",\",1) & \"]\"\nPrint StrToken(\"a/b\",Null,1)\nPrint StrToken(\"a,b,c\",\",\",1.5)\nPrint StrToken(\"a,b,c\",\",\",\"2\")\nOn Error Resume Next\nPrint StrToken(Array(\"a,b\"),\",\",1)\nPrint Err\nPrint StrToken(\"a,b\",Array(\",\"),1)\nPrint Err\nPrint StrToken(\"a,b\",\",\",Null)\nPrint Err\nPrint StrToken(\"a,b\",\",\",1,4)\nPrint Err\nPrint StrToken(\"a,b\",\",\",1,Null)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"a\n[]\nb\na\nb\na\n[]\n[]\n[]\nhello\n[]\nb\na,b\nb\naXXbXXc\n[abc]\n[abc]\n[]\n3\n[]\n[]\na/b\nb\nb\n13\n13\n13\n5\n13\n");
}
#[test]
fn builtin_native_regression() {
    let cli = env!("CARGO_BIN_EXE_xpscriptext");
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/builtins.xps");
    let out = Command::new(cli).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"), include_str!("builtins.expected").replace("\r\n","\n"));
}
#[test]
fn instrbp_uses_character_start_and_returns_program_charset_byte_position(){
    let path=std::env::temp_dir().join(format!("xps-instrbp-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nPrint InStrBP(\"ABCDE\",\"CD\")\nPrint InStrBP(\"åx\",\"x\")\nPrint InStrBP(3,\"åbX\",\"b\")\nPrint InStrB(3,\"åbX\",\"b\")\nPrint InStrBP(2,\"åx\",\"\")\nPrint InStrBP(99,\"abc\",\"b\")\nPrint InStrBP(\"\",\"\")\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"3\n3\n0\n3\n2\n0\n0\n");
}
#[test]
fn instrc_searches_from_a_unicode_character_offset(){
    let path=std::env::temp_dir().join(format!("xps-instrc-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nPrint InStrC(1,\"a😀b\",\"b\")\nPrint InStrC(2,\"a😀b\",\"b\")\nPrint InStrC(3,\"a😀b\",\"b\")\nPrint InStr(1,\"a😀b\",\"b\")\nPrint InStrC(4,\"a😀b\",\"b\")\nPrint InStrC(2,\"abc\",\"\")\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"3\n3\n3\n4\n0\n2\n");
}
#[test]
fn leftbp_drops_characters_cut_by_the_byte_limit(){
    let path=std::env::temp_dir().join(format!("xps-leftbp-utf8-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nPrint LeftBP(\"åx\",1)\nPrint LeftBP(\"åx\",2)\nPrint LeftBP(\"åx\",3)\nPrint LeftBP(\"😀x\",3)\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"\nå\nåx\n\n");

    let path=std::env::temp_dir().join(format!("xps-leftbp-utf16-{}.xps",std::process::id()));
    std::fs::write(&path,"Option Charset \"utf-16le\"\nSub Main()\nPrint LeftBP(\"😀x\",2)\nPrint LeftBP(\"😀x\",4)\nPrint LeftBP(\"😀x\",5)\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"\n😀\n😀\n");
}
#[test]
fn leftb_returns_program_charset_byte_prefix_with_clamped_count_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-leftb-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint LeftB(\"åäx\",2)\nPrint LeftB(\"åäx\",1)\nPrint LeftB(\"åäx\",3)\nPrint LeftB(\"åäx\",4)\nPrint LeftB(\"åäx\",99)\nPrint LeftB(\"abc\",0)\nPrint LeftB(\"abc\",-1)\nPrint LeftB(\"\",5)\nPrint LeftB(\"😀x\",3)\nPrint LeftB(\"😀x\",4)\nPrint LeftB(12345,3)\nPrint LeftB(True,2)\nPrint LeftB(v,2)\nPrint LeftB(Null,2)\nPrint LeftB(\"abcdef\",2.5)\nPrint LeftB(\"abcdef\",3.5)\nPrint LeftB(\"abcdef\",\"2\")\nOn Error Resume Next\nPrint LeftB(Array(\"A\"),1)\nPrint Err\nPrint LeftB(\"abc\",Null)\nPrint Err\nPrint LeftB(\"abc\",\"x\")\nPrint Err\nPrint LeftB(\"abc\",2147483648)\nPrint Err\nPrint LeftB(\"abc\",-2147483649)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"å\n�\nå�\nåä\nåäx\n\n\n\n�\n😀\n123\nTr\n\n\nab\nabcd\nab\n13\n13\n13\n6\n6\n");

    let path=std::env::temp_dir().join(format!("xps-leftb-utf16-{}.xps",std::process::id()));
    std::fs::write(&path,"Option Charset \"utf-16le\"\nSub Main()\nPrint LeftB(\"åx\",1)\nPrint LeftB(\"åx\",2)\nPrint LeftB(\"åx\",3)\nPrint LeftB(\"åx\",4)\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"�\nå\nå�\nåx\n");

    let path=std::env::temp_dir().join(format!("xps-leftb-latin1-{}.xps",std::process::id()));
    std::fs::write(&path,"Option Charset \"iso-8859-1\"\nSub Main()\nPrint LeftB(\"åäx\",2)\nPrint LeftB(\"åäx\",1)\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"åä\nå\n");
}
#[test]
fn rightb_returns_program_charset_byte_suffix_with_clamped_count_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-rightb-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint RightB(\"xåä\",2)\nPrint RightB(\"xåä\",1)\nPrint RightB(\"xåä\",3)\nPrint RightB(\"xåä\",4)\nPrint RightB(\"xåä\",99)\nPrint RightB(\"abc\",0)\nPrint RightB(\"abc\",-1)\nPrint RightB(\"\",5)\nPrint RightB(\"x😀\",3)\nPrint RightB(\"x😀\",4)\nPrint RightB(\"x😀\",5)\nPrint RightB(12345,3)\nPrint RightB(True,2)\nPrint RightB(v,2)\nPrint RightB(Null,2)\nPrint RightB(\"abcdef\",2.5)\nPrint RightB(\"abcdef\",3.5)\nPrint RightB(\"abcdef\",\"2\")\nOn Error Resume Next\nPrint RightB(Array(\"A\"),1)\nPrint Err\nPrint RightB(\"abc\",Null)\nPrint Err\nPrint RightB(\"abc\",\"x\")\nPrint Err\nPrint RightB(\"abc\",2147483648)\nPrint Err\nPrint RightB(\"abc\",-2147483649)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"ä\n�\n�ä\nåä\nxåä\n\n\n\n���\n😀\nx😀\n345\nue\n\n\nef\ncdef\nef\n13\n13\n13\n6\n6\n");

    let path=std::env::temp_dir().join(format!("xps-rightb-utf16-{}.xps",std::process::id()));
    std::fs::write(&path,"Option Charset \"utf-16le\"\nSub Main()\nPrint RightB(\"åx\",1)\nPrint RightB(\"åx\",2)\nPrint RightB(\"åx\",3)\nPrint RightB(\"åx\",4)\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"�\nx\n\u{7800}�\nåx\n");

    let path=std::env::temp_dir().join(format!("xps-rightb-latin1-{}.xps",std::process::id()));
    std::fs::write(&path,"Option Charset \"iso-8859-1\"\nSub Main()\nPrint RightB(\"xåä\",2)\nPrint RightB(\"xåä\",1)\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"åä\nä\n");
}
#[test]
fn lenb_counts_program_charset_bytes_of_scalar_text_and_coerces_scalars(){
    for expression in ["LenB()","LenB(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(),"{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-lenb-{}.xps",std::process::id()));
    std::fs::write(&path,"Type Item\n    number As Integer\nEnd Type\nSub Main()\nDim v As Variant\nDim i As Integer\nDim l As Long\nDim item As Item\ni = 12345\nl = 123\nPrint LenB(\"\")\nPrint LenB(\"abc\")\nPrint LenB(\"å\")\nPrint LenB(\"ÅÄÖ\")\nPrint LenB(\"€\")\nPrint LenB(\"😀\")\nPrint LenB(\"e\u{301}\")\nPrint LenB(12345)\nPrint LenB(i)\nPrint LenBP(i)\nPrint LenB(l)\nPrint LenBP(l)\nPrint LenB(True)\nPrint LenB(False)\nPrint LenB(v)\nPrint LenB(Null)\nOn Error Resume Next\nPrint LenB(Array(\"abc\"))\nPrint Err\nPrint LenB(item)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"0\n3\n2\n6\n3\n4\n3\n5\n5\n4\n3\n8\n4\n5\n0\n0\n13\n13\n");

    let path=std::env::temp_dir().join(format!("xps-lenb-utf16-{}.xps",std::process::id()));
    std::fs::write(&path,"Option Charset \"utf-16le\"\nSub Main()\nPrint LenB(\"\")\nPrint LenB(\"abc\")\nPrint LenB(\"å\")\nPrint LenB(\"😀\")\nPrint LenB(123)\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"0\n6\n2\n4\n6\n");

    let path=std::env::temp_dir().join(format!("xps-lenb-latin1-{}.xps",std::process::id()));
    std::fs::write(&path,"Option Charset \"iso-8859-1\"\nSub Main()\nPrint LenB(\"åäx\")\nPrint LenB(\"€😀\")\nPrint LenB(\"abc\")\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"3\n2\n3\n");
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
    for expression in ["UChr(55296)","Chr(65536)","Round(1,16)","InStr(1,\"abc\",\"a\",4)","String(999999999,\"x\")","StrConv(\"abc\",4)","StrConv(\"abc\",\"bad\")","LSet(\"a\",999999999)","LeftB(\"abc\",2147483648)","Base64Decode(\"A===\")","Base64Decode(\"abc\")","Base64Decode(\"Zg==AAAA\")","Base64Decode(\"/w==\")","Base64Decode(\"QQ==\",\"utf-16le\")","Base64Encode(\"abc\",\"unknown\")","CInt(Null)","CBool(Null)","CCur(Null)","CCur(\"abc\")","CCur(\"79228162514264337593543950336\")","CCur(1)/CCur(0)","CCur(\"79228162514264337593543950335\")+CCur(1)","CDate(Null)","CDate(2958466)","CDate(-657435)","CDate(\"1900-02-29\")","CDate(\"2024-01-01T24:00:00\")","CInt(CDate(0))","CCur(CDate(0))","Week(Null)","Week(\"2023-02-29\")","Weekday(\"2024-01-01\",0)","WeekdayName(8)","MonthName(13)","DateAdd(\"bad\",1,0)","DateAdd(\"d\",-1,\"0001-01-01\")","DateAdd(\"m\",1,\"9999-12-31\")","DateDiff(\"bad\",0,1)","DatePart(\"bad\",0)","CDate(0) = True","CDate(0) < \"bad\"","Not Null","1 And Null"] {
        std::fs::write(&path,format!("Sub Main()\nPrint {expression}\nEnd Sub")).unwrap();
        let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
        assert!(!out.status.success(),"{expression}");
        assert!({let s=String::from_utf8_lossy(&out.stderr);s.contains("XPScript error ")&&s.contains(" at main:")&&!s.contains("panicked")},"{expression}: {}",String::from_utf8_lossy(&out.stderr));
    }
}

#[test]
fn scalar_type_inspection_regression() {
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/type-inspection.xps");
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),include_str!("type-inspection.expected").replace("\r\n","\n"));
}

#[test]
fn random_function_regression() {
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/random.xps");
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    let raw=String::from_utf8(out.stdout).unwrap();
    let lines=raw.lines().collect::<Vec<_>>();
    assert_eq!(lines.len(),11);
    let expected=[0.24866858415709278,0.11074397718102856,0.46701067987224587,
        0.24866858415709278,0.24866858415709278,0.6681064659115423,0.14090729837348093,0.12551828945312568];
    for (line,want) in lines.iter().zip(expected) {
        let n=line.parse::<f64>().unwrap();
        assert!((n-want).abs()<1e-14,"{n} != {want}");
    }
    assert_eq!(lines[8],"DOUBLE");
    for line in &lines[9..] { assert!((0.0..1.0).contains(&line.parse::<f64>().unwrap())); }
}
#[test]
fn rejects_invalid_random_syntax() {
    for s in ["Print Randomize(1)", "Randomize 1,2", "Randomize(1,2)", "Print Rnd(1,2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\n{s}\nEnd Sub")).is_err(),"{s}");
    }
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).args(["symbols","--search","randomize","--result-format","json"]).output().unwrap();
    assert!(out.status.success());
    let json=String::from_utf8(out.stdout).unwrap();
    assert!(json.contains("\"kind\":\"keyword\""));
    assert!(json.contains("\"returnType\":\"Void\""));
}

#[test]
fn variant_native_regression() {
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/variant.xps");
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),include_str!("variant.expected").replace("\r\n","\n"));
}
#[test]
fn rejects_invalid_null_targets() {
    for s in ["Sub Main()\nDim x As Integer\nx = Null\nEnd Sub", "Sub Main()\nDim x As String\nx = Null\nEnd Sub", "Sub Main()\nDim x As Variant\nx = Nothing\nEnd Sub", "Sub F(ByVal x As Long)\nEnd Sub\nSub Main()\nCall F(Null)\nEnd Sub"] {
        assert!(xpscriptext::compile(s).is_err(),"{s}");
    }
}

#[test]
fn currency_native_regression() {
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/currency.xps");
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),include_str!("currency.expected").replace("\r\n","\n"));
}

#[test]
fn date_native_regression() {
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/date.xps");
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),include_str!("date.expected").replace("\r\n","\n"));
}

#[test]
fn date_time_native_regression() {
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/date-time.xps");
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),include_str!("date-time.expected").replace("\r\n","\n"));
}
#[test]
fn date_time_invalid_inputs_and_local_clock() {
    let dir=std::env::temp_dir().join(format!("xps-clock-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    let source=dir.join("clock.xps");
    let cli=env!("CARGO_BIN_EXE_xpscriptext");
    for e in ["DateNumber(0,1,1)","DateNumber(9999,13,1)","DateNumber(1,1,0)","TimeNumber(2147483648,0,0)","TimeNumber(2147483647,0,0)","TimeValue(\"24:00:00\")","Year(Null)"] {
        std::fs::write(&source,format!("Sub Main()\nPrint {e}\nEnd Sub\n")).unwrap();
        let out=Command::new(cli).arg("run").arg(&source).output().unwrap();
        assert!(!out.status.success(),"{e}");
        assert!({let s=String::from_utf8_lossy(&out.stderr);s.contains("XPScript error ")&&s.contains(" at main:")&&!s.contains("panicked")},"{e}: {}",String::from_utf8_lossy(&out.stderr));
    }
    std::fs::write(&source,"Sub Main()\nPrint CDbl(Now())\nEnd Sub\n").unwrap();
    let exe=dir.join(if cfg!(windows){"clock.exe"}else{"clock"});
    let out=Command::new(cli).arg("compile").arg(&source).arg("-o").arg(&exe).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    let clock=|tz:&str| {
        let out=Command::new(&exe).env("TZ",tz).output().unwrap();
        assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap().trim().parse::<f64>().unwrap()
    };
    let utc=clock("UTC0");
    assert!((36526.0..2958466.0).contains(&utc));
    #[cfg(unix)] {
        let west=clock("EST5");
        assert!(((utc-west)*24.0-5.0).abs()<0.02,"local timezone difference: {}",(utc-west)*24.0);
    }
}

#[test]
fn calendar_native_regression() {
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/calendar.xps");
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),include_str!("calendar.expected").replace("\r\n","\n"));
}
#[test]
fn timer_native_regression() {
    let dir=std::env::temp_dir().join(format!("xps-timer-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    let source=dir.join("timer.xps");
    std::fs::write(&source,"Sub Main()\nPrint Timer()\nPrint Timer\nPrint TypeName(Timer())\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    let raw=String::from_utf8(out.stdout).unwrap();
    let lines=raw.lines().collect::<Vec<_>>();
    assert_eq!(lines.len(),3);
    for line in &lines[..2] {assert!((0.0..86400.0).contains(&line.parse::<f64>().unwrap()));}
    assert_eq!(lines[2],"DOUBLE");
}

#[test]
fn second_returns_component_and_rejects_invalid_dates(){
    let path=std::env::temp_dir().join(format!("xps-second-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint Second(\"2024-02-29T12:34:56.789\")\nPrint Second(TimeNumber(23,59,59))\nPrint Second(0.5)\nPrint Second(v)\nPrint Second(True)\nPrint TypeName(Second(0))\nOn Error Resume Next\nPrint Second(Null)\nPrint Err\nPrint Second(\"bad\")\nPrint Err\nPrint Second(Array(0))\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"56\n59\n0\n0\n0\nINTEGER\n13\n13\n13\n");
}
#[test]
fn time_returns_local_time_on_ole_epoch(){
    let path=std::env::temp_dir().join(format!("xps-time-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nPrint Year(Time())\nPrint Month(Time())\nPrint Day(Time())\nPrint TypeName(Time())\nPrint CDbl(Time()) >= 0 And CDbl(Time()) < 1\nPrint Abs(CDbl(Time()) * 86400 - Timer()) < 2 Or Abs(CDbl(Time()) * 86400 - Timer()) > 86398\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"1899\n12\n30\nDATE\nTrue\nTrue\n");
}
#[test]
fn timenumber_normalizes_offsets_from_ole_epoch(){
    let path=std::env::temp_dir().join(format!("xps-timenumber-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nPrint TimeNumber(12,34,56)\nPrint TimeNumber(25,61,61)\nPrint TimeNumber(0,0,-1)\nPrint TimeNumber(1.5,2.5,3.5)\nPrint TimeNumber(\"12\",\"30\",\"15\")\nPrint CDbl(TimeNumber(12,0,0))\nPrint TypeName(TimeNumber(0,0,0))\nOn Error Resume Next\nPrint TimeNumber(2147483647,0,0)\nPrint Err\nPrint TimeNumber(0,0,2147483648)\nPrint Err\nPrint TimeNumber(Null,0,0)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"1899-12-30 12:34:56\n1899-12-31 02:02:01\n1899-12-29 23:59:59\n1899-12-30 02:02:04\n1899-12-30 12:30:15\n0.5\nDATE\n6\n6\n13\n");
}
#[test]
fn timer_returns_local_seconds_since_midnight(){
    let path=std::env::temp_dir().join(format!("xps-timer2-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim first As Double\nDim second As Double\nfirst = Timer()\nsecond = Timer\nPrint first >= 0 And first < 86400\nPrint second >= first Or second < 2\nPrint TypeName(Timer())\nPrint Abs(Timer() - CDbl(Time()) * 86400) < 2 Or Abs(Timer() - CDbl(Time()) * 86400) > 86398\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"True\nTrue\nDOUBLE\nTrue\n");
}
#[test]
fn timevalue_extracts_time_on_ole_epoch(){
    let path=std::env::temp_dir().join(format!("xps-timevalue-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint TimeValue(\"12:34:56.123\")\nPrint TimeValue(\"2024-02-29 12:34:56\")\nPrint TimeValue(2.5)\nPrint TimeValue(-1.5)\nPrint TimeValue(v)\nPrint CDbl(TimeValue(\"06:00:00\"))\nOn Error Resume Next\nPrint TimeValue(\"24:00:00\")\nPrint Err\nPrint TimeValue(\"12:60:00\")\nPrint Err\nPrint TimeValue(Null)\nPrint Err\nPrint TimeValue(\"bad\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"1899-12-30 12:34:56.123\n1899-12-30 12:34:56\n1899-12-30 12:00:00\n1899-12-30 12:00:00\n1899-12-30 00:00:00\n0.25\n13\n13\n13\n13\n");
}
#[test]
fn today_returns_local_date_at_midnight(){
    let path=std::env::temp_dir().join(format!("xps-today-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nPrint TypeName(Today())\nPrint Hour(Today()) + Minute(Today()) + Second(Today())\nPrint CDbl(Today()) = Int(CDbl(Today()))\nPrint Abs(CDbl(Today()) - CDbl(DateValue(Now()))) <= 1\nPrint Weekday(Today()) >= 1 And Weekday(Today()) <= 7\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"DATE\n0\nTrue\nTrue\nTrue\n");
}
#[test]
fn weekday_numbers_days_from_first_day_of_week(){
    let path=std::env::temp_dir().join(format!("xps-weekday-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nPrint Weekday(\"2024-03-03\")\nPrint Weekday(\"2024-03-03\",2)\nPrint Weekday(\"2024-03-03\",7)\nPrint Weekday(\"2024-02-29\")\nPrint Weekday(0)\nPrint Weekday(\"2024-03-04\",2.5)\nOn Error Resume Next\nPrint Weekday(\"2024-01-01\",0)\nPrint Err\nPrint Weekday(\"2024-01-01\",8)\nPrint Err\nPrint Weekday(Null)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"1\n7\n2\n5\n7\n1\n5\n5\n13\n");
}
#[test]
fn year_returns_component_and_rejects_invalid_dates(){
    let path=std::env::temp_dir().join(format!("xps-year-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint Year(\"2024-02-29T12:34:56.123\")\nPrint Year(DateNumber(1,1,1))\nPrint Year(DateNumber(9999,12,31))\nPrint Year(0)\nPrint Year(-1.5)\nPrint Year(v)\nPrint TypeName(Year(0))\nOn Error Resume Next\nPrint Year(Null)\nPrint Err\nPrint Year(\"bad\")\nPrint Err\nPrint Year(Array(0))\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"2024\n1\n9999\n1899\n1899\n1899\nINTEGER\n13\n13\n13\n");
}
#[test]
fn operator_native_regression() {
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/operators.xps");
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),include_str!("operators.expected").replace("\r\n","\n"));
}
#[test]
fn invalid_operator_syntax() {
    for s in ["Print 1 <","Print Not","Dim And As Long","Print 1 == 2","Print 1 And Or 2"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\n{s}\nEnd Sub")).is_err(),"{s}");
    }
}

#[test]
fn conditional_native_regression() {
    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/conditions.xps");
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(source).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),include_str!("conditions.expected").replace("\r\n","\n"));
}
#[test]
fn invalid_conditional_syntax_and_scope() {
    for s in [
        "If True\nPrint 1\nEnd If",
        "If True Then\nPrint 1",
        "Else\nPrint 1",
        "ElseIf True Then Print 1",
        "End If",
        "If True Then Print 1 Else",
        "If True Then\nElse\nElse\nEnd If",
        "If True Then\nElse\nElseIf True Then\nEnd If",
        "If True Then If True Then\nEnd If",
        "If True Then\nDim localValue As Long\nEnd If\nPrint localValue",
        "If False Then Print missing",
        "If True Then\nExit Function\nEnd If",
    ] {
        assert!(xpscriptext::compile(&format!("Sub Main()\n{s}\nEnd Sub\n")).is_err(),"{s}");
    }
}
#[test]
fn invalid_condition_values() {
    let dir=std::env::temp_dir().join(format!("xps-condition-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
    let _cleanup=Cleanup(dir.clone());
    let source=dir.join("invalid.xps");
    for e in ["\"bad\"","\"1\"","CDate(0)"] {
        std::fs::write(&source,format!("Sub Main()\nIf {e} Then Print 1\nEnd Sub\n")).unwrap();
        let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&source).output().unwrap();
        assert!(!out.status.success(),"{e}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("invalid Boolean condition"),"{e}: {}",String::from_utf8_lossy(&out.stderr));
    }
}


#[test]
fn lenbp_scalar_and_charset_lengths() {
    for (name, directive, expected) in [
        ("utf8", "", "6\n4\n0\n4\n8\n3\n94\n"),
        ("utf16", "Option Charset \"utf-16le\"\n", "6\n4\n0\n4\n8\n6\n94\n"),
    ] {
        let path = std::env::temp_dir().join(format!("xps-lenbp-{name}-{}.xps", std::process::id()));
        std::fs::write(&path, format!("{directive}Sub Main()\nDim i As Integer\nDim l As Long\nDim v As Variant\ni = 123\nl = 123\nv = i\nPrint LenBP(\"åäö\")\nPrint LenBP(\"😀\")\nPrint LenBP(\"\")\nPrint LenBP(i)\nPrint LenBP(l)\nPrint LenBP(v)\nOn Error Resume Next\nPrint LenBP(Null)\nPrint Err\nEnd Sub\n")).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
        let _ = std::fs::remove_file(path);
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), expected);
    }
}

#[test]
fn lenbp_invalid_arity() {
    for expression in ["LenBP()", "LenBP(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
}

#[test]
fn lenbp_empty_and_scalar_widths() {
    let path = std::env::temp_dir().join(format!("xps-lenbp-widths-{}.xps", std::process::id()));
    std::fs::write(&path, "Sub Main()\nDim v As Variant\nDim b As Byte\nDim s As Single\nDim d As Double\nPrint LenBP(v)\nPrint LenBP(b)\nPrint LenBP(s)\nPrint LenBP(d)\nEnd Sub\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(path);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), "0\n1\n4\n8\n");
}

#[test]
fn lenbp_nested_type_widths() {
    let path = std::env::temp_dir().join(format!("xps-lenbp-type-{}.xps", std::process::id()));
    std::fs::write(&path, "Type Inner\n    number As Integer\nEnd Type\nType Outer\n    child As Inner\n    values(0 To 2) As Long\n    label As String\nEnd Type\nSub Main()\nDim item As Outer\nitem.label = \"å\"\nPrint LenBP(item)\nEnd Sub\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(path);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), "30\n");
}

#[test]
fn lenc_character_columns() {
    let path = std::env::temp_dir().join(format!("xps-lenc-{}.xps", std::process::id()));
    std::fs::write(&path, "Sub Main()\nDim v As Variant\nPrint LenC(\"ABC\")\nPrint LenC(\"åäö\")\nPrint LenC(\"ก้\")\nPrint LenC(\"á\")\nPrint LenC(\"😀\")\nPrint LenC(\"\")\nPrint LenC(v)\nOn Error Resume Next\nPrint LenC(Null)\nPrint Err\nEnd Sub\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(path);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), "3\n3\n1\n1\n1\n0\n0\n94\n");
}

#[test]
fn lenc_counts_logical_columns_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-lenc-columns-{}.xps",std::process::id()));
    std::fs::write(&path,"Type Inner\n    number As Integer\nEnd Type\nSub Main()\nDim v As Variant\nDim item As Inner\nPrint LenC(\"ABC\")\nPrint LenC(\"ก้ข\")\nPrint LenC(\"e\u{302}\u{301}x\")\nPrint LenC(\"ế\")\nPrint LenC(\"\u{301}ab\")\nPrint LenC(\"中文x\")\nPrint LenC(\"👍🏽x\")\nPrint LenC(\"✈\u{fe0f}x\")\nPrint LenC(\"1\u{fe0f}\u{20e3}x\")\nPrint LenC(\"👨\u{200d}👩\u{200d}👧\")\nPrint LenC(\"🇸🇪\")\nPrint LenC(\"\u{1100}\u{1161}\u{11a8}\")\nPrint LenC(\"क\u{94d}ष\")\nPrint LenC(\"א\u{5b0}ב\")\nPrint LenC(\"ب\u{64b}ت\")\nPrint LenC(\"क\u{93e}ख\")\nPrint LenC(\"\")\nPrint LenC(12345)\nPrint LenC(True)\nPrint LenC(v)\nOn Error Resume Next\nPrint LenC(Null)\nPrint Err\nPrint LenC(Array(\"abc\"))\nPrint Err\nPrint LenC(item)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"3\n2\n2\n1\n3\n3\n2\n2\n2\n3\n2\n3\n2\n2\n2\n2\n0\n5\n4\n0\n94\n13\n13\n");
}
#[test]
fn lenc_invalid_arity() {
    for expression in ["LenC()", "LenC(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
}

#[test]
fn leftc_logical_columns() {
    let path = std::env::temp_dir().join(format!("xps-leftc-{}.xps", std::process::id()));
    std::fs::write(&path, "Sub Main()\nPrint LeftC(\"ABC\", 2)\nPrint LeftC(\"ก้ข\", 1)\nPrint LeftC(\"áb\", 1)\nPrint LeftC(\"😀b\", 1)\nPrint LeftC(\"ABC\", 0)\nPrint LeftC(\"ABC\", 9)\nEnd Sub\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(path);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), "AB\nก้\ná\n😀\n\nABC\n");
}

#[test]
fn leftc_columns_keep_combining_marks_and_propagate_null(){
    let path=std::env::temp_dir().join(format!("xps-leftc-columns-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint \"[\" & LeftC(\"abcdef\",2) & \"]\"\nPrint \"[\" & LeftC(\"abcdef\",0) & \"]\"\nPrint \"[\" & LeftC(\"abcdef\",-1) & \"]\"\nPrint \"[\" & LeftC(\"abcdef\",99) & \"]\"\nPrint \"[\" & LeftC(\"\",3) & \"]\"\nPrint \"[\" & LeftC(\"ก้ข\",1) & \"]\"\nPrint \"[\" & LeftC(\"e\u{302}\u{301}x\",1) & \"]\"\nPrint \"[\" & LeftC(\"א\u{5b0}ב\",1) & \"]\"\nPrint \"[\" & LeftC(\"ب\u{64b}ت\",1) & \"]\"\nPrint \"[\" & LeftC(\"क\u{93e}ख\",1) & \"]\"\nPrint \"[\" & LeftC(\"👍🏽x\",1) & \"]\"\nPrint \"[\" & LeftC(\"✈\u{fe0f}x\",1) & \"]\"\nPrint \"[\" & LeftC(\"1\u{20e3}x\",1) & \"]\"\nPrint \"[\" & LeftC(\"\u{301}ab\",1) & \"]\"\nPrint \"[\" & LeftC(\"\u{301}ab\",2) & \"]\"\nPrint \"[\" & LeftC(\"中文x\",2) & \"]\"\nPrint \"[\" & LeftC(12345,2) & \"]\"\nPrint \"[\" & LeftC(True,2) & \"]\"\nPrint \"[\" & LeftC(v,2) & \"]\"\nPrint IsNull(LeftC(Null,2))\nPrint \"[\" & LeftC(\"abcdef\",2.5) & \"]\"\nPrint \"[\" & LeftC(\"abcdef\",3.5) & \"]\"\nPrint \"[\" & LeftC(\"abcdef\",\"2\") & \"]\"\nPrint \"[\" & LeftC(\"abc\",2147483648) & \"]\"\nOn Error Resume Next\nPrint LeftC(Array(\"abc\"),2)\nPrint Err\nPrint LeftC(\"abc\",Null)\nPrint Err\nPrint LeftC(\"abc\",\"x\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"[ab]\n[]\n[]\n[abcdef]\n[]\n[ก้]\n[e\u{302}\u{301}]\n[א\u{5b0}]\n[ب\u{64b}]\n[क\u{93e}]\n[👍🏽]\n[✈\u{fe0f}]\n[1\u{20e3}]\n[\u{301}]\n[\u{301}a]\n[中文]\n[12]\n[Tr]\n[]\nTrue\n[ab]\n[abcd]\n[ab]\n[abc]\n13\n13\n13\n");
}
#[test]
fn leftc_invalid_arity() {
    for expression in ["LeftC()", "LeftC(1)", "LeftC(1, 2, 3)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
}

#[test]
fn midb_returns_program_charset_byte_slice_with_clamped_start_and_count_and_coerces_scalars(){
    for expression in ["MidB()","MidB(1)","MidB(1, 2, 3, 4)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(),"{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-midb-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint MidB(\"a\u{e5}b\",2,2)\nPrint MidB(\"a\u{e5}b\",2,1)\nPrint MidB(\"a\u{e5}b\",3,1)\nPrint MidB(\"a\u{e5}b\",3)\nPrint MidB(\"a\u{e5}b\",4)\nPrint MidB(\"a\u{e5}b\",5)\nPrint MidB(\"abc\",0,2)\nPrint MidB(\"abc\",-5)\nPrint MidB(\"abc\",2,0)\nPrint MidB(\"abc\",2,-1)\nPrint MidB(\"abc\",2,99)\nPrint MidB(\"\",1)\nPrint MidB(12345,2,2)\nPrint MidB(True,2,2)\nPrint MidB(v,1)\nPrint MidB(Null,1)\nPrint MidB(\"abcdef\",2.5,2)\nPrint MidB(\"abcdef\",1,3.5)\nPrint MidB(\"abcdef\",\"2\",\"3\")\nOn Error Resume Next\nPrint MidB(Array(\"A\"),1)\nPrint Err\nPrint MidB(\"abc\",Null)\nPrint Err\nPrint MidB(\"abc\",1,\"x\")\nPrint Err\nPrint MidB(\"abc\",2147483648)\nPrint Err\nPrint MidB(\"abc\",1,2147483648)\nPrint Err\nPrint MidB(\"abc\",-2147483649)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"\u{e5}\n\u{fffd}\n\u{fffd}\n\u{fffd}b\nb\n\nab\nabc\n\n\nbc\n\n23\nru\n\n\nbc\nabcd\nbcd\n13\n13\n13\n6\n6\n6\n");

    let path=std::env::temp_dir().join(format!("xps-midb-utf16-{}.xps",std::process::id()));
    std::fs::write(&path,"Option Charset \"utf-16le\"\nSub Main()\nPrint MidB(\"\u{e5}x\",1,1)\nPrint MidB(\"\u{e5}x\",1,3)\nPrint MidB(\"\u{e5}x\",3)\nPrint MidB(\"\u{e5}x\",5)\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"\u{fffd}\n\u{e5}\u{fffd}\nx\n\n");

    let path=std::env::temp_dir().join(format!("xps-midb-latin1-{}.xps",std::process::id()));
    std::fs::write(&path,"Option Charset \"iso-8859-1\"\nSub Main()\nPrint MidB(\"\u{e5}\u{e4}x\",2,2)\nPrint MidB(\"a\u{20ac}b\",2,1)\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"\u{e4}x\n?\n");
}

#[test]
fn midbp_complete_characters() {
    let path = std::env::temp_dir().join(format!("xps-midbp-{}.xps", std::process::id()));
    std::fs::write(&path, "Sub Main()\nPrint MidBP(\"åx\", 1, 1)\nPrint MidBP(\"åx\", 1, 2)\nPrint MidBP(\"åx\", 2)\nPrint MidBP(\"åx\", 3)\nPrint MidBP(\"åx\", 4)\nPrint MidBP(\"åx\", 1, -1)\nEnd Sub\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(path);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), "\nå\nx\nx\n\n\n");
}

#[test]
fn midbp_invalid_arity() {
    for expression in ["MidBP()", "MidBP(1)", "MidBP(1, 2, 3, 4)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
}

#[test]
fn midc_logical_columns() {
    let path = std::env::temp_dir().join(format!("xps-midc-{}.xps", std::process::id()));
    std::fs::write(&path, "Sub Main()\nPrint MidC(\"ก้ขค\", 1, 1)\nPrint MidC(\"ก้ขค\", 2, 1)\nPrint MidC(\"ก้ขค\", 2)\nPrint MidC(\"áb\", 1, 1)\nPrint MidC(\"😀b\", 2)\nPrint MidC(\"ABC\", 2, 0)\nPrint MidC(\"ABC\", 9)\nEnd Sub\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(path);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), "ก้\nข\nขค\ná\nb\n\n\n");
}

#[test]
fn midc_invalid_arity() {
    for expression in ["MidC()", "MidC(1)", "MidC(1, 2, 3, 4)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
}

#[test]
fn rightbp_returns_complete_characters_within_program_charset_byte_count() {
    let path = std::env::temp_dir().join(format!("xps-rightbp-{}.xps", std::process::id()));
    std::fs::write(&path, "Sub Main()\nDim v As Variant\nPrint RightBP(\"x\u{e5}\u{e4}\",1)\nPrint RightBP(\"x\u{e5}\u{e4}\",2)\nPrint RightBP(\"x\u{e5}\u{e4}\",3)\nPrint RightBP(\"x\u{e5}\u{e4}\",4)\nPrint RightBP(\"x\u{e5}\u{e4}\",99)\nPrint RightBP(\"abc\",0)\nPrint RightBP(\"abc\",-1)\nPrint RightBP(\"\",5)\nPrint RightBP(\"x\u{1f600}\",3)\nPrint RightBP(\"x\u{1f600}\",4)\nPrint RightBP(\"x\u{1f600}\",5)\nPrint RightBP(12345,3)\nPrint RightBP(True,2)\nPrint RightBP(v,2)\nPrint RightBP(Null,2)\nPrint RightBP(\"abcdef\",2.5)\nPrint RightBP(\"abcdef\",3.5)\nPrint RightBP(\"abcdef\",\"2\")\nOn Error Resume Next\nPrint RightBP(Array(\"A\"),1)\nPrint Err\nPrint RightBP(\"abc\",Null)\nPrint Err\nPrint RightBP(\"abc\",\"x\")\nPrint Err\nPrint RightBP(\"abc\",2147483648)\nPrint Err\nPrint RightBP(\"abc\",-2147483649)\nPrint Err\nEnd Sub\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(&path);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), "\n\u{e4}\n\u{e4}\n\u{e5}\u{e4}\nx\u{e5}\u{e4}\n\n\n\n\n\u{1f600}\nx\u{1f600}\n345\nue\n\n\nef\ncdef\nef\n13\n13\n13\n6\n6\n");
    let path = std::env::temp_dir().join(format!("xps-rightbp-utf16-{}.xps", std::process::id()));
    std::fs::write(&path, "Option Charset \"utf-16le\"\nSub Main()\nPrint RightBP(\"\u{e5}x\",1)\nPrint RightBP(\"\u{e5}x\",2)\nPrint RightBP(\"\u{e5}x\",3)\nPrint RightBP(\"\u{e5}x\",4)\nPrint RightBP(\"x\u{1f600}\",3)\nPrint RightBP(\"x\u{1f600}\",4)\nPrint RightBP(\"x\u{1f600}\",5)\nEnd Sub\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(&path);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), "\nx\nx\n\u{e5}x\n\n\u{1f600}\n\u{1f600}\n");
    let path = std::env::temp_dir().join(format!("xps-rightbp-latin1-{}.xps", std::process::id()));
    std::fs::write(&path, "Option Charset \"iso-8859-1\"\nSub Main()\nPrint RightBP(\"x\u{e5}\u{e4}\",2)\nPrint RightBP(\"a\u{20ac}b\",2)\nEnd Sub\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(path);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), "\u{e5}\u{e4}\n?b\n");
}

#[test]
fn rightbp_invalid_arity() {
    for expression in ["RightBP()", "RightBP(1)", "RightBP(1, 2, 3)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
}

#[test]
fn rightc_logical_columns() {
    let path = std::env::temp_dir().join(format!("xps-rightc-{}.xps", std::process::id()));
    std::fs::write(&path, "Sub Main()\nPrint RightC(\"ABC\", 2)\nPrint RightC(\"ขก้\", 1)\nPrint RightC(\"bá\", 1)\nPrint RightC(\"b😀\", 1)\nPrint RightC(\"ABC\", 0)\nPrint RightC(\"ABC\", 9)\nEnd Sub\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(path);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), "BC\nก้\ná\n😀\n\nABC\n");
}

#[test]
fn rightc_invalid_arity() {
    for expression in ["RightC()", "RightC(1)", "RightC(1, 2, 3)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
}

#[test]
fn ustring_unicode_scalar() {
    let path = std::env::temp_dir().join(format!("xps-ustring-{}.xps", std::process::id()));
    std::fs::write(&path, "Sub Main()\nPrint UString(3, \"😀x\")\nPrint UString(2, 128512)\nPrint UString(0, \"A\")\nOn Error Resume Next\nPrint UString(1, -1)\nPrint Err\nEnd Sub\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(path);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), "😀😀😀\n😀😀\n\n5\n");
}

#[test]
fn ustring_invalid_arity() {
    for expression in ["UString()", "UString(1)", "UString(1, 2, 3)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
}

#[test]
fn islist_inspection() {
    let path = std::env::temp_dir().join(format!("xps-islist-{}.xps", std::process::id()));
    std::fs::write(&path, "Sub Main()\nDim items List As Integer\nDim arr(1) As Integer\nDim x As Integer\nPrint IsList(items)\nPrint IsList(arr)\nPrint IsList(x)\nPrint IsList(123)\nEnd Sub\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(path);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), "True\nFalse\nFalse\nFalse\n");
}

#[test]
fn islist_invalid_arity() {
    for expression in ["IsList()", "IsList(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
}

#[test]
fn string_repeats_first_utf16_unit_or_code_with_clamped_count(){
    for expression in ["String()","String(1)","String(1,2,3)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-string-repeat-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint \"[\" & String(3,\"xy\") & \"]\"\nPrint \"[\" & String(3,65) & \"]\"\nPrint \"[\" & String(2,233) & \"]\"\nPrint \"[\" & String(0,\"x\") & \"]\"\nPrint \"[\" & String(-2,\"x\") & \"]\"\nPrint \"[\" & String(2.5,\"x\") & \"]\"\nPrint \"[\" & String(3.5,\"x\") & \"]\"\nPrint \"[\" & String(\"3\",\"x\") & \"]\"\nPrint \"[\" & String(2,\"åä\") & \"]\"\nPrint Len(String(2,\"😀x\"))\nPrint Asc(String(1,\"😀\"))\nPrint \"[\" & String(2,65.0) & \"]\"\nPrint \"[\" & String(2,True) & \"]\"\nPrint Len(String(2,\"\"))\nPrint Len(String(2,v))\nPrint Len(String(2,Null))\nOn Error Resume Next\nPrint String(1,65536)\nPrint Err\nPrint String(1,-1)\nPrint Err\nPrint String(16777217,\"x\")\nPrint Err\nPrint String(Null,\"x\")\nPrint Err\nPrint String(2,Array(\"x\"))\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"[xxx]\n[AAA]\n[éé]\n[]\n[]\n[xx]\n[xxxx]\n[xxx]\n[åå]\n2\n65533\n[66]\n[TT]\n2\n2\n2\n5\n5\n5\n13\n13\n");
}

#[test]
fn trim_removes_surrounding_unicode_whitespace_and_preserves_interior(){
    for expression in ["Trim()","Trim(1,2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-trim-full-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint \"[\" & Trim(\"  a  b  \") & \"]\"\nPrint \"[\" & Trim(Chr(9) & Chr(13) & Chr(10) & \" a b \" & Chr(9) & Chr(13) & Chr(10)) & \"]\"\nPrint Len(Trim(\"\u{a0}a\u{a0}\"))\nPrint Len(Trim(\"\u{2003}a\u{2003}\"))\nPrint \"[\" & Trim(\" \" & Chr(9) & \" \") & \"]\"\nPrint \"[\" & Trim(\"\") & \"]\"\nPrint \"[\" & Trim(123) & \"]\"\nPrint \"[\" & Trim(True) & \"]\"\nPrint \"[\" & Trim(v) & \"]\"\nPrint \"[\" & Trim(Null) & \"]\"\nOn Error Resume Next\nPrint Trim(Array(\" a\"))\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"[a  b]\n[a b]\n1\n1\n[]\n[]\n[123]\n[True]\n[]\n[]\n13\n");
}

#[test]
fn ucase_uses_locale_independent_unicode_uppercase_and_coerces_scalars(){
    for expression in ["UCase()","UCase(1,2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-ucase-full-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint UCase(\"abc åäö é\")\nPrint UCase(\"ß ﬁ i ı ſ ǳ\")\nPrint UCase(\"ΟΣ\")\nPrint \"[\" & UCase(\"\") & \"]\"\nPrint UCase(123)\nPrint UCase(True)\nPrint \"[\" & UCase(v) & \"]\"\nPrint \"[\" & UCase(Null) & \"]\"\nOn Error Resume Next\nPrint UCase(Array(\"a\"))\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"ABC ÅÄÖ É\nSS FI I I S Ǳ\nΟΣ\n[]\n123\nTRUE\n[]\n[]\n13\n");
}

#[test]
fn uchr_converts_unicode_scalars_and_rejects_invalid_codes(){
    for expression in ["UChr()","UChr(1,2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-uchr-full-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nPrint UChr(65)\nPrint UChr(233)\nPrint UChr(128512)\nPrint Uni(UChr(0))\nPrint Uni(UChr(1114111))\nPrint UChr(65.5)\nPrint UChr(66.5)\nPrint UChr(\"67\")\nOn Error Resume Next\nPrint UChr(-1)\nPrint Err\nPrint UChr(55296)\nPrint Err\nPrint UChr(57343)\nPrint Err\nPrint UChr(1114112)\nPrint Err\nPrint UChr(2147483648)\nPrint Err\nPrint UChr(Null)\nPrint Err\nPrint UChr(\"x\")\nPrint Err\nPrint UChr(Array(65))\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"A\né\n😀\n0\n1114111\nB\nB\nC\n5\n5\n5\n5\n5\n13\n13\n13\n");
}

#[test]
fn uni_returns_first_unicode_scalar_or_zero_and_coerces_scalars(){
    for expression in ["Uni()","Uni(1,2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-uni-full-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint Uni(\"A\")\nPrint Uni(\"éclair\")\nPrint Uni(\"😀x\")\nPrint Uni(\"\")\nPrint Uni(123)\nPrint Uni(True)\nPrint Uni(v)\nPrint Uni(Null)\nOn Error Resume Next\nPrint Uni(Array(\"A\"))\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"65\n233\n128512\n0\n49\n84\n0\n0\n13\n");
}

#[test]
fn val_parses_invariant_decimal_prefix_and_coerces_scalars(){
    for expression in ["Val()","Val(1,2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-val-full-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint Val(\" -12.5e2abc\")\nPrint Val(\"+3.25\")\nPrint Val(\".5x\")\nPrint Val(\"5.\")\nPrint Val(\"5.e2\")\nPrint Val(\"1e\")\nPrint Val(\"1e+\")\nPrint Val(\"1e-2\")\nPrint Val(Chr(9) & \"42\")\nPrint Val(\"abc\")\nPrint Val(\"\")\nPrint Val(\"  \")\nPrint Val(\"&H10\")\nPrint Val(\"1,5\")\nPrint Val(\"1 2\")\nPrint Val(\"$12\")\nPrint Val(\"1_000\")\nPrint Val(12.5)\nPrint Val(True)\nPrint Val(v)\nPrint Val(Null)\nOn Error Resume Next\nPrint Val(Array(\"1\"))\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"-1250\n3.25\n0.5\n5\n500\n1\n1\n0.01\n42\n0\n0\n0\n0\n1\n1\n0\n1\n12.5\n0\n0\n0\n13\n");
}
#[test]
fn abs_returns_double_absolute_value_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-abs-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nDim x As Long\nx = -9223372036854775807 - 1\nPrint Abs(-4)\nPrint Abs(4)\nPrint Abs(0)\nPrint Abs(-0.5)\nPrint Abs(\"-2.5\")\nPrint Abs(True)\nPrint Abs(v)\nPrint Abs(-2147483647 - 1)\nPrint Abs(x)\nPrint TypeName(Abs(-4))\nOn Error Resume Next\nPrint Abs(Null)\nPrint Err\nPrint Abs(Array(1))\nPrint Err\nPrint Abs(\"x\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"4\n4\n0\n0.5\n2.5\n1\n0\n2147483648\n9223372036854776000\nDOUBLE\n13\n13\n13\n");
    for expression in ["Abs()", "Abs(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
}

#[test]
fn acos_returns_radians_within_domain_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-acos-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint ACos(1)\nPrint ACos(0)\nPrint ACos(-1)\nPrint ACos(0.5)\nPrint ACos(\"-0.5\")\nPrint ACos(v)\nOn Error Resume Next\nPrint ACos(2)\nPrint Err\nPrint ACos(-1.5)\nPrint Err\nPrint ACos(Null)\nPrint Err\nPrint ACos(Array(1))\nPrint Err\nPrint ACos(\"x\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"0\n1.5707963267948966\n3.141592653589793\n1.0471975511965979\n2.0943951023931957\n1.5707963267948966\n5\n5\n13\n13\n13\n");
    for expression in ["ACos()", "ACos(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
}

#[test]
fn asin_returns_radians_within_domain_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-asin-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint ASin(0)\nPrint ASin(1)\nPrint ASin(-1)\nPrint ASin(0.5)\nPrint ASin(\"-0.5\")\nPrint ASin(v)\nOn Error Resume Next\nPrint ASin(2)\nPrint Err\nPrint ASin(-1.5)\nPrint Err\nPrint ASin(Null)\nPrint Err\nPrint ASin(Array(1))\nPrint Err\nPrint ASin(\"x\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"0\n1.5707963267948966\n-1.5707963267948966\n0.5235987755982989\n-0.5235987755982989\n0\n5\n5\n13\n13\n13\n");
    for expression in ["ASin()", "ASin(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
}

#[test]
fn atn_returns_radians_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-atn-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint ATn(0)\nPrint ATn(1)\nPrint ATn(-1)\nPrint ATn(\"1e308\")\nPrint ATn(\"-1e308\")\nPrint ATn(\"0.5\")\nPrint ATn(True)\nPrint ATn(v)\nOn Error Resume Next\nPrint ATn(Null)\nPrint Err\nPrint ATn(Array(1))\nPrint Err\nPrint ATn(\"x\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"0\n0.7853981633974483\n-0.7853981633974483\n1.5707963267948966\n-1.5707963267948966\n0.4636476090008061\n-0.7853981633974483\n0\n13\n13\n13\n");
    for expression in ["ATn()", "ATn(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
}

#[test]
fn atn2_takes_y_then_x_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-atn2-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint ATn2(0, 1)\nPrint ATn2(1, 0)\nPrint ATn2(0, -1)\nPrint ATn2(-1, 0)\nPrint ATn2(1, 1)\nPrint ATn2(1, -1)\nPrint ATn2(-1, -1)\nPrint ATn2(-1, 1)\nPrint ATn2(0, 0)\nPrint ATn2(\"1\", \"1\")\nPrint ATn2(v, 1)\nOn Error Resume Next\nPrint ATn2(Null, 1)\nPrint Err\nPrint ATn2(1, Null)\nPrint Err\nPrint ATn2(Array(1), 1)\nPrint Err\nPrint ATn2(1, \"x\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"0\n1.5707963267948966\n3.141592653589793\n-1.5707963267948966\n0.7853981633974483\n2.356194490192345\n-2.356194490192345\n-0.7853981633974483\n0\n0.7853981633974483\n0\n13\n13\n13\n13\n");
    for expression in ["ATn2(1)", "ATn2(1, 2, 3)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
}

#[test]
fn bin_returns_long_binary_text_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-bin-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint Bin(0)\nPrint Bin(1)\nPrint Bin(10)\nPrint Bin(255)\nPrint Bin(-1)\nPrint Len(Bin(-1))\nPrint Bin(-2)\nPrint Bin(2.5)\nPrint Bin(3.5)\nPrint Bin(\"10\")\nPrint Bin(v)\nPrint Len(Bin(True))\nOn Error Resume Next\nPrint Bin(Null)\nPrint Err\nPrint Bin(Array(1))\nPrint Err\nPrint Bin(\"x\")\nPrint Err\nPrint Bin(\"1e19\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"0\n1\n1010\n11111111\n1111111111111111111111111111111111111111111111111111111111111111\n64\n1111111111111111111111111111111111111111111111111111111111111110\n10\n100\n1010\n0\n64\n13\n13\n13\n6\n");
    for expression in ["Bin()", "Bin(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
}

#[test]
fn cos_returns_cosine_in_radians_and_coerces_scalars(){
    let path=std::env::temp_dir().join(format!("xps-cos-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint Cos(0)\nPrint Cos(3.141592653589793)\nPrint Cos(1)\nPrint Cos(-1)\nPrint Cos(\"0\")\nPrint Cos(v)\nOn Error Resume Next\nPrint Cos(Null)\nPrint Err\nPrint Cos(Array(1))\nPrint Err\nPrint Cos(\"x\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"1\n-1\n0.5403023058681398\n0.5403023058681398\n1\n1\n13\n13\n13\n");
    for expression in ["Cos()", "Cos(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
}

#[test]
fn exp_returns_exponential_and_rejects_overflow(){
    let path=std::env::temp_dir().join(format!("xps-exp-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint Exp(0)\nPrint Exp(1)\nPrint Exp(-1)\nPrint Exp(2)\nPrint Exp(\"-1000\")\nPrint Exp(v)\nOn Error Resume Next\nPrint Exp(710)\nPrint Err\nPrint Exp(Null)\nPrint Err\nPrint Exp(Array(1))\nPrint Err\nPrint Exp(\"x\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"1\n2.718281828459045\n0.36787944117144233\n7.38905609893065\n0\n1\n6\n13\n13\n13\n");
    for expression in ["Exp()", "Exp(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
}
#[test]
fn fix_truncates_toward_zero_and_coerces_scalars() {
    for expression in ["Fix()", "Fix(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
    let path = std::env::temp_dir().join(format!("xps-fix-{}.xps", std::process::id()));
    std::fs::write(&path, "Sub Main()\nDim v As Variant\nPrint Fix(2.9)\nPrint Fix(-2.9)\nPrint Fix(2)\nPrint Fix(-2)\nPrint Fix(0.5)\nPrint Fix(\" -2.9 \")\nPrint Fix(True)\nPrint Fix(v)\nOn Error Resume Next\nPrint Fix(Null)\nPrint Err\nPrint Fix(\"x\")\nPrint Err\nPrint Fix(Array(1))\nPrint Err\nEnd Sub\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(path);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), "2\n-2\n2\n-2\n0\n-2\n-1\n0\n13\n13\n13\n");
}

#[test]
fn fraction_returns_signed_fractional_part_and_coerces_scalars() {
    for expression in ["Fraction()", "Fraction(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
    let path = std::env::temp_dir().join(format!("xps-fraction-{}.xps", std::process::id()));
    std::fs::write(&path, "Sub Main()\nDim v As Variant\nPrint Fraction(2.5)\nPrint Fraction(-2.5)\nPrint Fraction(2)\nPrint Fraction(0.25)\nPrint Fraction(-2.5) + Fix(-2.5)\nPrint Fraction(\"1.25\")\nPrint Fraction(False)\nPrint Fraction(v)\nOn Error Resume Next\nPrint Fraction(Null)\nPrint Err\nPrint Fraction(\"x\")\nPrint Err\nPrint Fraction(Array(1))\nPrint Err\nEnd Sub\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(path);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), "0.5\n-0.5\n0\n0.25\n-2.5\n0.25\n0\n0\n13\n13\n13\n");
}

#[test]
fn hex_returns_uppercase_signed64_twos_complement_and_coerces_scalars() {
    for expression in ["Hex()", "Hex(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
    let path = std::env::temp_dir().join(format!("xps-hex-{}.xps", std::process::id()));
    std::fs::write(&path, "Sub Main()\nDim v As Variant\nPrint Hex(0)\nPrint Hex(255)\nPrint Hex(16)\nPrint Hex(-1)\nPrint Hex(-16)\nPrint Hex(254.5)\nPrint Hex(255.5)\nPrint Hex(\"255\")\nPrint Hex(True)\nPrint Hex(v)\nOn Error Resume Next\nPrint Hex(Null)\nPrint Err\nPrint Hex(\"x\")\nPrint Err\nPrint Hex(Array(1))\nPrint Err\nPrint Hex(\"10000000000000000000\")\nPrint Err\nEnd Sub\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(path);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), "0\nFF\n10\nFFFFFFFFFFFFFFFF\nFFFFFFFFFFFFFFF0\nFE\n100\nFF\nFFFFFFFFFFFFFFFF\n0\n13\n13\n13\n6\n");
}

#[test]
fn int_rounds_toward_negative_infinity_and_coerces_scalars() {
    for expression in ["Int()", "Int(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
    let path = std::env::temp_dir().join(format!("xps-int-{}.xps", std::process::id()));
    std::fs::write(&path, "Sub Main()\nDim v As Variant\nPrint Int(2.9)\nPrint Int(-2.1)\nPrint Int(2)\nPrint Int(-2)\nPrint Int(0.5)\nPrint Int(-0.5)\nPrint Int(\" -2.1 \")\nPrint Int(True)\nPrint Int(v)\nOn Error Resume Next\nPrint Int(Null)\nPrint Err\nPrint Int(\"x\")\nPrint Err\nPrint Int(Array(1))\nPrint Err\nEnd Sub\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(path);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), "2\n-3\n2\n-2\n0\n-1\n-3\n-1\n0\n13\n13\n13\n");
}

#[test]
fn log_returns_natural_logarithm_and_rejects_nonpositive() {
    for expression in ["Log()", "Log(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
    let path = std::env::temp_dir().join(format!("xps-log-{}.xps", std::process::id()));
    std::fs::write(&path, "Sub Main()\nDim v As Variant\nPrint Log(1)\nPrint Log(10) > 2.3 And Log(10) < 2.31\nPrint Round(Exp(Log(5)), 10)\nPrint Log(\"1\")\nOn Error Resume Next\nPrint Log(0)\nPrint Err\nPrint Log(-1)\nPrint Err\nPrint Log(v)\nPrint Err\nPrint Log(True)\nPrint Err\nPrint Log(Null)\nPrint Err\nPrint Log(\"x\")\nPrint Err\nPrint Log(Array(1))\nPrint Err\nEnd Sub\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(path);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), "0\nTrue\n5\n0\n5\n5\n5\n5\n13\n13\n13\n");
}

#[test]
fn oct_returns_signed64_twos_complement_and_coerces_scalars() {
    for expression in ["Oct()", "Oct(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
    let path = std::env::temp_dir().join(format!("xps-oct-{}.xps", std::process::id()));
    std::fs::write(&path, "Sub Main()\nDim v As Variant\nPrint Oct(0)\nPrint Oct(64)\nPrint Oct(8)\nPrint Oct(-1)\nPrint Oct(62.5)\nPrint Oct(63.5)\nPrint Oct(\"64\")\nPrint Oct(True)\nPrint Oct(v)\nOn Error Resume Next\nPrint Oct(Null)\nPrint Err\nPrint Oct(\"x\")\nPrint Err\nPrint Oct(Array(1))\nPrint Err\nPrint Oct(\"10000000000000000000\")\nPrint Err\nEnd Sub\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(path);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), "0\n100\n10\n1777777777777777777777\n76\n100\n100\n1777777777777777777777\n0\n13\n13\n13\n6\n");
}

#[test]
fn rnd_is_seeded_deterministic_in_range_and_validates_argument() {
    assert!(xpscriptext::compile("Sub Main()\nPrint Rnd(1, 2)\nEnd Sub\n").is_err());
    let path = std::env::temp_dir().join(format!("xps-rnd-{}.xps", std::process::id()));
    std::fs::write(&path, "Sub Main()\nDim v As Variant\nDim a As Double\nRandomize 1\na = Rnd()\nPrint a >= 0 And a < 1\nRandomize 1\nPrint Rnd() = a\nPrint Rnd(0) >= 0 And Rnd(0) < 1\nPrint Rnd(-1) >= 0 And Rnd(-1) < 1\nPrint Rnd(\"1\") >= 0 And Rnd(\"1\") < 1\nPrint Rnd(True) >= 0 And Rnd(True) < 1\nPrint Rnd(v) >= 0 And Rnd(v) < 1\nOn Error Resume Next\nPrint Rnd(Null)\nPrint Err\nPrint Rnd(\"x\")\nPrint Err\nPrint Rnd(Array(1))\nPrint Err\nEnd Sub\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(path);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), "True\nTrue\nTrue\nTrue\nTrue\nTrue\nTrue\n13\n13\n13\n");
}
#[test]
#[test]
fn round_ties_to_even_with_digits_and_coerces_scalars(){
    for expression in ["Round()","Round(1,2,3)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(),"{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-round-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint Round(2.5)\nPrint Round(3.5)\nPrint Round(-2.5)\nPrint Round(-3.5)\nPrint Round(1.125,2)\nPrint Round(1.375,2)\nPrint Round(123.456,1)\nPrint Round(123.456,0)\nPrint Round(123.456,15)\nPrint Round(10000000000000000.5)\nPrint Round(\"2.5\")\nPrint Round(True)\nPrint Round(v)\nPrint Round(1.2345,1.5)\nPrint Round(1.2345,2.5)\nPrint Round(1.2345,\"2\")\nOn Error Resume Next\nPrint Round(1.5,-1)\nPrint Err\nPrint Round(1.5,16)\nPrint Err\nPrint Round(Null)\nPrint Err\nPrint Round(Array(1))\nPrint Err\nPrint Round(\"x\")\nPrint Err\nPrint Round(1.5,Null)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"2\n4\n-2\n-4\n1.12\n1.38\n123.5\n123\n123.456\n10000000000000000\n2\n-1\n0\n1.23\n1.23\n1.23\n5\n5\n13\n13\n13\n13\n");
}
#[test]
fn sgn_returns_sign_and_coerces_scalars(){
    for expression in ["Sgn()","Sgn(1,2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(),"{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-sgn-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint Sgn(-4)\nPrint Sgn(0)\nPrint Sgn(0.001)\nPrint Sgn(-0.001)\nPrint Sgn(\"-2\")\nPrint Sgn(True)\nPrint Sgn(False)\nPrint Sgn(v)\nOn Error Resume Next\nPrint Sgn(Null)\nPrint Err\nPrint Sgn(Array(1))\nPrint Err\nPrint Sgn(\"x\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"-1\n0\n1\n-1\n-1\n-1\n0\n0\n13\n13\n13\n");
}
#[test]
fn sin_returns_sine_in_radians_and_coerces_scalars(){
    for expression in ["Sin()","Sin(1,2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(),"{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-sin-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint Sin(0)\nPrint Sin(1)\nPrint Sin(-1)\nPrint Sin(\"1\")\nPrint Sin(v)\nPrint Sin(True)\nOn Error Resume Next\nPrint Sin(Null)\nPrint Err\nPrint Sin(Array(1))\nPrint Err\nPrint Sin(\"x\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"0\n0.8414709848078965\n-0.8414709848078965\n0.8414709848078965\n0\n-0.8414709848078965\n13\n13\n13\n");
}
#[test]
fn sqr_returns_square_root_and_rejects_negative(){
    for expression in ["Sqr()","Sqr(1,2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(),"{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-sqr-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint Sqr(9)\nPrint Sqr(2)\nPrint Sqr(0)\nPrint Sqr(\"16\")\nPrint Sqr(v)\nOn Error Resume Next\nPrint Sqr(-1)\nPrint Err\nPrint Sqr(True)\nPrint Err\nPrint Sqr(Null)\nPrint Err\nPrint Sqr(Array(1))\nPrint Err\nPrint Sqr(\"x\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"3\n1.4142135623730951\n0\n4\n0\n5\n5\n13\n13\n13\n");
}
#[test]
fn tan_returns_tangent_in_radians_and_coerces_scalars(){
    for expression in ["Tan()","Tan(1,2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(),"{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-tan-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint Tan(0)\nPrint Tan(1)\nPrint Tan(-1)\nPrint Tan(\"1\")\nPrint Tan(v)\nPrint Tan(True)\nOn Error Resume Next\nPrint Tan(Null)\nPrint Err\nPrint Tan(Array(1))\nPrint Err\nPrint Tan(\"x\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"0\n1.5574077246549023\n-1.5574077246549023\n1.5574077246549023\n0\n-1.5574077246549023\n13\n13\n13\n");
}
#[test]
fn cbool_converts_numbers_and_boolean_text(){
    for expression in ["CBool()","CBool(1,2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(),"{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-cbool-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint CBool(0)\nPrint CBool(1)\nPrint CBool(-1)\nPrint CBool(0.001)\nPrint CBool(\"True\")\nPrint CBool(\"FALSE\")\nPrint CBool(\" true \")\nPrint CBool(\"0\")\nPrint CBool(\"0.0\")\nPrint CBool(\"-2\")\nPrint CBool(True)\nPrint CBool(False)\nPrint CBool(v)\nOn Error Resume Next\nPrint CBool(Null)\nPrint Err\nPrint CBool(Array(1))\nPrint Err\nPrint CBool(\"yes\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"False\nTrue\nTrue\nTrue\nTrue\nFalse\nTrue\nFalse\nFalse\nTrue\nTrue\nFalse\nFalse\n13\n13\n13\n");
}
#[test]
fn cbyte_rounds_ties_to_even_and_checks_range(){
    for expression in ["CByte()","CByte(1,2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(),"{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-cbyte-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint CByte(0)\nPrint CByte(255)\nPrint CByte(254.5)\nPrint CByte(253.5)\nPrint CByte(12.5)\nPrint CByte(13.5)\nPrint CByte(-0.5)\nPrint CByte(\"42\")\nPrint CByte(\"12.5\")\nPrint CByte(False)\nPrint CByte(v)\nOn Error Resume Next\nPrint CByte(256)\nPrint Err\nPrint CByte(255.5)\nPrint Err\nPrint CByte(-1)\nPrint Err\nPrint CByte(-0.6)\nPrint Err\nPrint CByte(True)\nPrint Err\nPrint CByte(Null)\nPrint Err\nPrint CByte(Array(1))\nPrint Err\nPrint CByte(\"x\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"0\n255\n254\n254\n12\n14\n0\n42\n12\n0\n0\n6\n6\n6\n6\n6\n13\n13\n13\n");
}
#[test]
fn ccur_converts_to_checked_decimal_currency(){
    for expression in ["CCur()","CCur(1,2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(),"{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-ccur-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint CCur(\"0.1\") + CCur(\"0.2\")\nPrint CCur(1.5)\nPrint CCur(\"1.2345678901234567890123456789\")\nPrint CCur(\"1.23456789012345678901234567895\")\nPrint CCur(\"79228162514264337593543950335\")\nPrint CCur(True)\nPrint CCur(False)\nPrint CCur(v)\nPrint CCur(\" 1.5e2 \")\nPrint CCur(\".5\")\nPrint CCur(\"-0.0000000000000000000000000001\")\nOn Error Resume Next\nPrint CCur(Null)\nPrint Err\nPrint CCur(Array(1))\nPrint Err\nPrint CCur(\"x\")\nPrint Err\nPrint CCur(\"1,5\")\nPrint Err\nPrint CCur(\"79228162514264337593543950336\")\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"0.3\n1.5\n1.2345678901234567890123456789\n1.234567890123456789012345679\n79228162514264337593543950335\n1\n0\n0\n150\n0.5\n-0.0000000000000000000000000001\n13\n13\n13\n13\n6\n");
}
#[test]
fn cdat_converts_serials_and_iso_text_and_rejects_invalid_dates(){
    for expression in ["CDat()", "CDat(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-cdat-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nDim arr(1) As Long\nPrint CDat(0)\nPrint CDat(1)\nPrint CDat(1.5)\nPrint CDat(-1.5)\nPrint CDat(\"2024-02-29\")\nPrint CDat(\"2024-02-29T12:34:56.123\")\nPrint CDat(\"2\")\nPrint CDat(v)\nPrint CDat(True)\nPrint CDat(False)\nPrint CDat(CCur(\"2.5\"))\nPrint DataType(CDat(0))\nOn Error Resume Next\nPrint CDat(Null)\nPrint Err\nPrint CDat(\"bad\")\nPrint Err\nPrint CDat(2958466)\nPrint Err\nPrint CDat(-657435)\nPrint Err\nPrint CDat(arr)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"1899-12-30 00:00:00\n1899-12-31 00:00:00\n1899-12-31 12:00:00\n1899-12-29 12:00:00\n2024-02-29 00:00:00\n2024-02-29 12:34:56.123\n1900-01-01 00:00:00\n1899-12-30 00:00:00\n1899-12-31 00:00:00\n1899-12-30 00:00:00\n1900-01-01 12:00:00\n7\n13\n13\n13\n13\n13\n");
}

#[test]
fn cdbl_converts_scalars_and_date_serials_and_rejects_non_finite(){
    for expression in ["CDbl()", "CDbl(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-cdbl-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nDim arr(1) As Long\nPrint CDbl(\" 3.5 \")\nPrint CDbl(\"-1.2e3\")\nPrint CDbl(True)\nPrint CDbl(False)\nPrint CDbl(v)\nPrint CDbl(CCur(\"1.25\"))\nPrint CDbl(CDate(1.5))\nPrint CDbl(CDate(-1.5))\nPrint DataType(CDbl(1))\nOn Error Resume Next\nPrint CDbl(Null)\nPrint Err\nPrint CDbl(\"1,5\")\nPrint Err\nPrint CDbl(\"inf\")\nPrint Err\nPrint CDbl(\"NaN\")\nPrint Err\nPrint CDbl(arr)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"3.5\n-1200\n-1\n0\n0\n1.25\n1.5\n-1.5\n5\n13\n13\n6\n6\n13\n");
}

#[test]
fn cint_rounds_ties_to_even_in_signed_32_bit_range(){
    for expression in ["CInt()", "CInt(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-cint-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nDim arr(1) As Long\nPrint CInt(2.5)\nPrint CInt(3.5)\nPrint CInt(-2.5)\nPrint CInt(-3.5)\nPrint CInt(\"2.5\")\nPrint CInt(\" 42 \")\nPrint CInt(True)\nPrint CInt(v)\nPrint CInt(CCur(\"2.5\"))\nPrint CInt(2147483647)\nPrint CInt(-2147483648)\nPrint DataType(CInt(1))\nOn Error Resume Next\nPrint CInt(2147483648)\nPrint Err\nPrint CInt(\"bad\")\nPrint Err\nPrint CInt(Null)\nPrint Err\nPrint CInt(CDate(0))\nPrint Err\nPrint CInt(arr)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"2\n4\n-2\n-4\n2\n42\n-1\n0\n2\n2147483647\n-2147483648\n2\n6\n13\n13\n13\n13\n");
}

#[test]
fn clng_converts_exact_signed_64_bit_range(){
    for expression in ["CLng()", "CLng(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-clng-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nDim arr(1) As Long\nPrint CLng(\"9223372036854775807\")\nPrint CLng(\"-9223372036854775808\")\nPrint CLng(2.5)\nPrint CLng(3.5)\nPrint CLng(\"2.5\")\nPrint CLng(True)\nPrint CLng(v)\nPrint DataType(CLng(1))\nOn Error Resume Next\nPrint CLng(\"9223372036854775808\")\nPrint Err\nPrint CLng(\"-9223372036854775809\")\nPrint Err\nPrint CLng(Null)\nPrint Err\nPrint CLng(\"bad\")\nPrint Err\nPrint CLng(arr)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"9223372036854775807\n-9223372036854775808\n2\n4\n2\n-1\n0\n3\n6\n6\n13\n13\n13\n");
}

#[test]
fn csng_converts_to_single_and_rejects_overflow(){
    for expression in ["CSng()", "CSng(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-csng-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nDim arr(1) As Long\nPrint CSng(1.25)\nPrint CSng(\"0.1\")\nPrint CSng(True)\nPrint CSng(v)\nPrint CSng(\"1e-50\")\nPrint CSng(CCur(\"1.25\"))\nPrint DataType(CSng(1))\nOn Error Resume Next\nPrint CSng(\"3.5e38\")\nPrint Err\nPrint CSng(Null)\nPrint Err\nPrint CSng(\"bad\")\nPrint Err\nPrint CSng(arr)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"1.25\n0.1\n-1\n0\n0\n1.25\n4\n6\n13\n13\n13\n");
}

#[test]
fn cstr_formats_scalars_invariantly_and_rejects_arrays(){
    for expression in ["CStr()", "CStr(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-cstr-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nDim arr(1) As Long\nPrint \"[\" & CStr(42) & \"]\"\nPrint \"[\" & CStr(-1.5) & \"]\"\nPrint \"[\" & CStr(True) & \"]\"\nPrint \"[\" & CStr(False) & \"]\"\nPrint \"[\" & CStr(v) & \"]\"\nPrint \"[\" & CStr(Null) & \"]\"\nPrint \"[\" & CStr(CCur(\"1.20\")) & \"]\"\nPrint \"[\" & CStr(CDate(1)) & \"]\"\nPrint \"[\" & CStr(CSng(1.1)) & \"]\"\nPrint DataType(CStr(1))\nOn Error Resume Next\nPrint CStr(arr)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"[42]\n[-1.5]\n[True]\n[False]\n[]\n[]\n[1.2]\n[1899-12-31 00:00:00]\n[1.1]\n8\n13\n");
}

#[test]
fn cvar_preserves_contained_runtime_type(){
    for expression in ["CVar()", "CVar(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-cvar-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nDim arr(1) As Long\nPrint TypeName(CVar(42))\nPrint TypeName(CVar(2147483648))\nPrint TypeName(CVar(\"x\"))\nPrint TypeName(CVar(True))\nPrint TypeName(CVar(v))\nPrint TypeName(CVar(Null))\nPrint TypeName(CVar(CCur(\"1.2\")))\nPrint TypeName(CVar(CDate(0)))\nPrint TypeName(CVar(arr))\nPrint DataType(CVar(Null))\nPrint IsEmpty(CVar(v))\nPrint IsNull(CVar(Null))\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"INTEGER\nLONG\nSTRING\nBOOLEAN\nEMPTY\nNULL\nCURRENCY\nDATE\nARRAY\n1\nTrue\nTrue\n");
}

#[test]
fn datatype_returns_xpscript_codes_for_all_value_kinds(){
    for expression in ["DataType()", "DataType(1, 2)"] {
        assert!(xpscriptext::compile(&format!("Sub Main()\nPrint {expression}\nEnd Sub\n")).is_err(), "{expression}");
    }
    let path=std::env::temp_dir().join(format!("xps-datatype-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nDim arr(1) As Long\nPrint DataType(v)\nPrint DataType(Null)\nPrint DataType(CByte(7))\nPrint DataType(7)\nPrint DataType(2147483648)\nPrint DataType(CSng(1))\nPrint DataType(1.5)\nPrint DataType(CCur(\"1\"))\nPrint DataType(CDate(0))\nPrint DataType(\"x\")\nPrint DataType(True)\nPrint DataType(arr)\nPrint TypeName(DataType(\"x\"))\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"0\n1\n17\n2\n3\n4\n5\n6\n7\n8\n11\n8192\nINTEGER\n");
}
#[test]
fn isarray_recognizes_arrays_only(){
    let path=std::env::temp_dir().join(format!("xps-isarray-{}.xps",std::process::id()));
    std::fs::write(&path,"Type Inner\n    number As Integer\nEnd Type\nClass Counter\n    Public Value As Long\nEnd Class\nSub Main()\n    Dim v As Variant\n    Dim fixed(1 To 2) As String\n    Dim dyn() As Long\n    Dim alias As Variant\n    Dim entries List As Variant\n    Dim item As Inner\n    Dim obj As Counter\n    alias = fixed\n    Print IsArray(fixed)\n    Print IsArray(dyn)\n    Print IsArray(alias)\n    Print IsArray(Array(1, 2))\n    Print IsArray(entries)\n    Print IsArray(item)\n    Print IsArray(obj)\n    Set obj = New Counter\n    Print IsArray(obj)\n    Print IsArray(42)\n    Print IsArray(\"x\")\n    Print IsArray(Null)\n    Print IsArray(v)\n    Print IsArray(CDate(\"2024-01-01\"))\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"True\nTrue\nTrue\nTrue\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\n");
}

#[test]
fn isdate_recognizes_date_values_and_iso_text(){
    let path=std::env::temp_dir().join(format!("xps-isdate-{}.xps",std::process::id()));
    std::fs::write(&path,"Class Counter\n    Public Value As Long\nEnd Class\nSub Main()\n    Dim v As Variant\n    Dim fixed(1) As String\n    Dim entries List As Variant\n    Dim obj As Counter\n    Print IsDate(CDate(\"2024-02-29\"))\n    Print IsDate(\"2024-02-29\")\n    Print IsDate(\"2023-02-29\")\n    Print IsDate(\"2024-01-01 12:30:00\")\n    Print IsDate(\"2024-13-01\")\n    Print IsDate(45292)\n    Print IsDate(\"45292\")\n    Print IsDate(True)\n    Print IsDate(Null)\n    Print IsDate(v)\n    Print IsDate(fixed)\n    Print IsDate(entries)\n    Print IsDate(obj)\n    Set obj = New Counter\n    Print IsDate(obj)\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"True\nTrue\nFalse\nTrue\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\n");
}

#[test]
fn isdefined_tests_platform_constant_names(){
    let path=std::env::temp_dir().join(format!("xps-isdefined-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\n    Dim v As Variant\n    Print IsDefined(\"SOME_UNKNOWN_XPSCRIPT_CONSTANT\")\n    Print IsDefined(\"UNIX\") <> IsDefined(\"WINDOWS\")\n    Print IsDefined(\" unix \") = IsDefined(\"UNIX\")\n    Print IsDefined(\"windows\") = IsDefined(\"WINDOWS\")\n    Print IsDefined(42)\n    Print IsDefined(Null)\n    Print IsDefined(v)\n    On Error Resume Next\n    Print IsDefined(Array(\"UNIX\"))\n    Print Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"False\nTrue\nTrue\nTrue\nFalse\nFalse\nFalse\n13\n");
}

#[test]
fn iselement_tests_list_tags_without_reading(){
    let path=std::env::temp_dir().join(format!("xps-iselement-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\n    Dim entries List As Variant\n    entries(\"a\") = 1\n    entries(\"empty\") = Empty\n    entries(\"null\") = Null\n    entries(\"7\") = 7\n    Print IsElement(entries(\"a\"))\n    Print IsElement(entries(\"A\"))\n    Print IsElement(entries(\"empty\"))\n    Print IsElement(entries(\"null\"))\n    Print IsElement(entries(\"missing\"))\n    Print IsElement(entries(7))\n    Print IsElement(entries(True))\n    Print IsElement(entries(Null))\n    Print IsElement(entries(\"\"))\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"True\nFalse\nTrue\nTrue\nFalse\nTrue\nFalse\nFalse\nFalse\n");
}

#[test]
fn isempty_tests_empty_variant_only(){
    let path=std::env::temp_dir().join(format!("xps-isempty-{}.xps",std::process::id()));
    std::fs::write(&path,"Class Counter\n    Public Value As Long\nEnd Class\nSub Main()\n    Dim v As Variant\n    Dim fixed(1) As String\n    Dim entries List As Variant\n    Dim obj As Counter\n    Print IsEmpty(v)\n    Print IsEmpty(Empty)\n    Print IsEmpty(Null)\n    Print IsEmpty(0)\n    Print IsEmpty(\"\")\n    Print IsEmpty(False)\n    Print IsEmpty(fixed)\n    Print IsEmpty(entries)\n    Print IsEmpty(obj)\n    Set obj = New Counter\n    Print IsEmpty(obj)\n    v = 0\n    Print IsEmpty(v)\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"True\nTrue\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\n");
}

#[test]
fn isnull_tests_null_only(){
    let path=std::env::temp_dir().join(format!("xps-isnull-{}.xps",std::process::id()));
    std::fs::write(&path,"Class Counter\n    Public Value As Long\nEnd Class\nSub Main()\n    Dim v As Variant\n    Dim fixed(1) As String\n    Dim entries List As Variant\n    Dim obj As Counter\n    Print IsNull(Null)\n    Print IsNull(v)\n    Print IsNull(Empty)\n    Print IsNull(0)\n    Print IsNull(\"\")\n    Print IsNull(fixed)\n    Print IsNull(entries)\n    Print IsNull(obj)\n    Set obj = New Counter\n    Print IsNull(obj)\n    v = Null\n    Print IsNull(v)\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"True\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nTrue\n");
}

#[test]
fn isnumeric_tests_numeric_values_and_invariant_text(){
    let path=std::env::temp_dir().join(format!("xps-isnumeric-{}.xps",std::process::id()));
    std::fs::write(&path,"Class Counter\n    Public Value As Long\nEnd Class\nSub Main()\n    Dim v As Variant\n    Dim fixed(1) As String\n    Dim entries List As Variant\n    Dim obj As Counter\n    Print IsNumeric(42)\n    Print IsNumeric(CByte(7))\n    Print IsNumeric(1.5)\n    Print IsNumeric(CCur(\"1.2\"))\n    Print IsNumeric(\" 1.25 \")\n    Print IsNumeric(\"1e3\")\n    Print IsNumeric(\".5\")\n    Print IsNumeric(\"1,000\")\n    Print IsNumeric(\"&H10\")\n    Print IsNumeric(\"12a\")\n    Print IsNumeric(\"\")\n    Print IsNumeric(\"NaN\")\n    Print IsNumeric(\"inf\")\n    Print IsNumeric(True)\n    Print IsNumeric(CDate(\"2024-01-01\"))\n    Print IsNumeric(Null)\n    Print IsNumeric(v)\n    Print IsNumeric(fixed)\n    Print IsNumeric(entries)\n    Print IsNumeric(obj)\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"True\nTrue\nTrue\nTrue\nTrue\nTrue\nTrue\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\n");
}

#[test]
fn isscalar_tests_scalar_values_only(){
    let path=std::env::temp_dir().join(format!("xps-isscalar-{}.xps",std::process::id()));
    std::fs::write(&path,"Type Inner\n    number As Integer\nEnd Type\nClass Counter\n    Public Value As Long\nEnd Class\nSub Main()\n    Dim v As Variant\n    Dim fixed(1) As String\n    Dim entries List As Variant\n    Dim item As Inner\n    Dim obj As Counter\n    Print IsScalar(42)\n    Print IsScalar(\"x\")\n    Print IsScalar(True)\n    Print IsScalar(v)\n    Print IsScalar(Empty)\n    Print IsScalar(Null)\n    Print IsScalar(CDate(\"2024-01-01\"))\n    Print IsScalar(CCur(\"1.2\"))\n    Print IsScalar(fixed)\n    Print IsScalar(entries)\n    Print IsScalar(item)\n    Print IsScalar(obj)\n    Set obj = New Counter\n    Print IsScalar(obj)\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"True\nTrue\nTrue\nTrue\nTrue\nFalse\nTrue\nTrue\nFalse\nFalse\nFalse\nFalse\nFalse\n");
}

#[test]
fn isunknown_tests_empty_compatibility_state(){
    let path=std::env::temp_dir().join(format!("xps-isunknown-{}.xps",std::process::id()));
    std::fs::write(&path,"Class Counter\n    Public Value As Long\nEnd Class\nSub Main()\n    Dim v As Variant\n    Dim fixed(1) As String\n    Dim entries List As Variant\n    Dim obj As Counter\n    Print IsUnknown(v)\n    Print IsUnknown(Empty)\n    Print IsUnknown(Null)\n    Print IsUnknown(0)\n    Print IsUnknown(\"\")\n    Print IsUnknown(fixed)\n    Print IsUnknown(entries)\n    Print IsUnknown(obj)\n    Set obj = New Counter\n    Print IsUnknown(obj)\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"True\nTrue\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\n");
}

#[test]
fn typename_returns_runtime_type_names(){
    let path=std::env::temp_dir().join(format!("xps-typename-{}.xps",std::process::id()));
    std::fs::write(&path,"Type Inner\n    number As Integer\nEnd Type\nClass Counter\n    Public Value As Long\nEnd Class\nSub Main()\n    Dim v As Variant\n    Dim fixed(1 To 2) As String\n    Dim names List As String\n    Dim entries List As Variant\n    Dim item As Inner\n    Dim obj As Counter\n    Print TypeName(CByte(7))\n    Print TypeName(7)\n    Print TypeName(2147483648)\n    Print TypeName(CSng(1.5))\n    Print TypeName(1.5)\n    Print TypeName(True)\n    Print TypeName(\"x\")\n    Print TypeName(v)\n    Print TypeName(Null)\n    Print TypeName(CCur(\"1.2\"))\n    Print TypeName(CDate(\"2024-01-01\"))\n    Print TypeName(fixed)\n    Print TypeName(names)\n    Print TypeName(entries)\n    Print TypeName(item)\n    Print TypeName(obj)\n    Set obj = New Counter\n    Print TypeName(obj)\n    v = 42\n    Print TypeName(v)\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"BYTE\nINTEGER\nLONG\nSINGLE\nDOUBLE\nBOOLEAN\nSTRING\nEMPTY\nNULL\nCURRENCY\nDATE\nARRAY\nSTRING LIST\nVARIANT LIST\nINNER\nOBJECT\nCOUNTER\nINTEGER\n");
}
#[test]
fn date_returns_local_midnight_and_matches_now_date(){
    let path=std::env::temp_dir().join(format!("xps-date-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim n As Variant\nDim d As Variant\nn = Now()\nd = Date()\nPrint TypeName(d)\nPrint Hour(d)\nPrint Minute(d)\nPrint CDbl(d) = CDbl(DateValue(d))\nPrint (CDbl(d) = CDbl(DateValue(n))) Or (CDbl(d) = CDbl(DateValue(n)) + 1)\nPrint TypeName(Date)\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"DATE\n0\n0\nTrue\nTrue\nDATE\n");
}

#[test]
fn datenumber_normalizes_offsets_and_validates_range(){
    let path=std::env::temp_dir().join(format!("xps-datenumber-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nPrint DateNumber(2024,2,29)\nPrint DateNumber(1900,2,29)\nPrint DateNumber(2000,2,29)\nPrint DateNumber(2024,13,32)\nPrint DateNumber(2024,0,0)\nPrint DateNumber(2024,-1,-1)\nPrint DateNumber(\"2024\",2.5,29.5)\nPrint DateNumber(99,1,1)\nPrint DateNumber(1,1,1)\nPrint DateNumber(9999,12,31)\nOn Error Resume Next\nPrint DateNumber(0,1,1)\nPrint Err\nPrint DateNumber(10000,1,1)\nPrint Err\nPrint DateNumber(2024,1,2147483648)\nPrint Err\nPrint DateNumber(Null,1,1)\nPrint Err\nPrint DateNumber(Array(2024),1,1)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"2024-02-29 00:00:00\n1900-03-01 00:00:00\n2000-02-29 00:00:00\n2025-02-01 00:00:00\n2023-11-30 00:00:00\n2023-10-30 00:00:00\n2024-03-01 00:00:00\n0099-01-01 00:00:00\n0001-01-01 00:00:00\n9999-12-31 00:00:00\n5\n5\n6\n13\n13\n");
}

#[test]
fn datevalue_extracts_midnight_from_iso_and_oa_serial(){
    let path=std::env::temp_dir().join(format!("xps-datevalue-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint DateValue(\"2024-02-29T23:59:58.123\")\nPrint DateValue(\"2024-02-29 23:59\")\nPrint DateValue(45658.75)\nPrint DateValue(\"45658.75\")\nPrint DateValue(0)\nPrint DateValue(-1.25)\nPrint DateValue(v)\nPrint DateValue(True)\nOn Error Resume Next\nPrint DateValue(\"2023-02-29\")\nPrint Err\nPrint DateValue(\"02/29/2024\")\nPrint Err\nPrint DateValue(Null)\nPrint Err\nPrint DateValue(Array(1))\nPrint Err\nPrint DateValue(2958466)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"2024-02-29 00:00:00\n2024-02-29 00:00:00\n2025-01-01 00:00:00\n2025-01-01 00:00:00\n1899-12-30 00:00:00\n1899-12-29 00:00:00\n1899-12-30 00:00:00\n1899-12-31 00:00:00\n13\n13\n13\n13\n13\n");
}

#[test]
fn day_returns_calendar_day_and_coerces_date_values(){
    let path=std::env::temp_dir().join(format!("xps-day-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint Day(\"2024-02-29\")\nPrint Day(DateNumber(2024,3,0))\nPrint Day(45658)\nPrint Day(v)\nPrint Day(True)\nPrint Day(0)\nOn Error Resume Next\nPrint Day(Null)\nPrint Err\nPrint Day(\"2023-02-29\")\nPrint Err\nPrint Day(Array(1))\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"29\n29\n1\n30\n31\n30\n13\n13\n13\n");
}

#[test]
fn hour_returns_hour_and_coerces_date_values(){
    let path=std::env::temp_dir().join(format!("xps-hour-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint Hour(\"2024-02-29T23:59:58\")\nPrint Hour(TimeNumber(12,34,56))\nPrint Hour(0.75)\nPrint Hour(-0.25)\nPrint Hour(v)\nPrint Hour(Date())\nOn Error Resume Next\nPrint Hour(Null)\nPrint Err\nPrint Hour(\"bad\")\nPrint Err\nPrint Hour(Array(1))\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"23\n12\n18\n6\n0\n0\n13\n13\n13\n");
}

#[test]
fn minute_returns_minute_and_coerces_date_values(){
    let path=std::env::temp_dir().join(format!("xps-minute-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint Minute(\"2024-02-29T23:59:58\")\nPrint Minute(TimeNumber(12,34,56))\nPrint Minute(0.999)\nPrint Minute(v)\nPrint Minute(Date())\nOn Error Resume Next\nPrint Minute(Null)\nPrint Err\nPrint Minute(\"bad\")\nPrint Err\nPrint Minute(Array(1))\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"59\n34\n58\n0\n0\n13\n13\n13\n");
}

#[test]
fn month_returns_calendar_month_and_coerces_date_values(){
    let path=std::env::temp_dir().join(format!("xps-month-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim v As Variant\nPrint Month(\"2024-02-29\")\nPrint Month(DateNumber(2024,13,1))\nPrint Month(0)\nPrint Month(v)\nPrint Month(True)\nOn Error Resume Next\nPrint Month(Null)\nPrint Err\nPrint Month(\"2023-02-29\")\nPrint Err\nPrint Month(Array(1))\nPrint Err\nPrint Month(2958466)\nPrint Err\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"2\n1\n12\n12\n12\n13\n13\n13\n13\n");
}

#[test]
fn now_returns_local_datetime_consistent_with_date(){
    let path=std::env::temp_dir().join(format!("xps-now-{}.xps",std::process::id()));
    std::fs::write(&path,"Sub Main()\nDim n As Variant\nDim d As Variant\nn = Now()\nd = Date()\nPrint TypeName(n)\nPrint TypeName(Now)\nPrint (CDbl(n) - CDbl(d) > -1) And (CDbl(n) - CDbl(d) < 1)\nPrint Hour(n) >= 0 And Hour(n) <= 23\nPrint Minute(n) >= 0 And Minute(n) <= 59\nPrint Month(n) >= 1 And Month(n) <= 12\nPrint Day(n) >= 1 And Day(n) <= 31\nEnd Sub\n").unwrap();
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(path);
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),"DATE\nDATE\nTrue\nTrue\nTrue\nTrue\nTrue\n");
}
