// Portable text codecs shared by the scalar encoding API and future file I/O.
// These helpers never depend on the host locale or filesystem.
#[derive(Clone, Copy)]
enum Charset { Utf8, Utf16Le, Utf16Be, Latin1, Ascii }
fn charset(name: &str) -> Charset {
    match name.trim().to_ascii_lowercase().replace('_', "-").as_str() {
        "utf8" | "utf-8" | "utf8-bom" | "utf-8-bom" => Charset::Utf8,
        "unicode" | "utf16" | "utf-16" | "utf-16le" | "utf16le-nobom" | "utf-16le-nobom" => Charset::Utf16Le,
        "utf-16be" | "utf16be-nobom" | "utf-16be-nobom" => Charset::Utf16Be,
        "" | "default" | "ansi" | "latin1" | "latin-1" | "iso-8859-1" => Charset::Latin1,
        "ascii" | "us-ascii" => Charset::Ascii,
        _ => panic!("unsupported charset"),
    }
}
fn encode_text(s: &str, c: Charset) -> Vec<u8> {
    match c {
        Charset::Utf8 => s.as_bytes().to_vec(),
        Charset::Latin1 => s.chars().map(|c| u8::try_from(c as u32).unwrap_or(b'?')).collect(),
        Charset::Ascii => s.chars().map(|c| if c.is_ascii() { c as u8 } else { b'?' }).collect(),
        Charset::Utf16Le | Charset::Utf16Be => s.encode_utf16().flat_map(|u| {
            if matches!(c, Charset::Utf16Le) { u.to_le_bytes() } else { u.to_be_bytes() }
        }).collect(),
    }
}
fn decode_text(bytes: &[u8], c: Charset) -> String {
    match c {
        Charset::Utf8 => String::from_utf8(bytes.to_vec()).expect("invalid UTF-8"),
        Charset::Latin1 => bytes.iter().map(|&b| char::from(b)).collect(),
        Charset::Ascii => bytes.iter().map(|&b| if b.is_ascii() {char::from(b)} else {'?'}).collect(),
        Charset::Utf16Le | Charset::Utf16Be => {
            assert!(bytes.len()%2==0,"invalid UTF-16 byte length");
            let units:Vec<u16>=bytes.chunks_exact(2).map(|p| {
                if matches!(c, Charset::Utf16Le) {u16::from_le_bytes([p[0],p[1]])} else {u16::from_be_bytes([p[0],p[1]])}
            }).collect();
            String::from_utf16(&units).expect("invalid UTF-16")
        }
    }
}
fn legacy_bytes(s: &str) -> Vec<u8> { encode_text(s,Charset::Latin1) }
const B64_ALPHABET: &[u8;64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
fn base64_encode(bytes: &[u8]) -> String {
    let mut out=String::with_capacity(bytes.len().div_ceil(3)*4);
    for chunk in bytes.chunks(3) {
        let a=chunk[0]; let b=*chunk.get(1).unwrap_or(&0); let c=*chunk.get(2).unwrap_or(&0);
        out.push(B64_ALPHABET[(a>>2) as usize] as char);
        out.push(B64_ALPHABET[(((a&3)<<4)|(b>>4)) as usize] as char);
        out.push(if chunk.len()>1 {B64_ALPHABET[(((b&15)<<2)|(c>>6)) as usize] as char} else {'='});
        out.push(if chunk.len()>2 {B64_ALPHABET[(c&63) as usize] as char} else {'='});
    }
    out
}
fn base64_digit(b:u8)->u8 {
    match b {b'A'..=b'Z'=>b-b'A',b'a'..=b'z'=>b-b'a'+26,b'0'..=b'9'=>b-b'0'+52,b'+'=>62,b'/'=>63,_=>panic!("invalid Base64 character")}
}
fn base64_decode(s: &str) -> Vec<u8> {
    let raw:Vec<u8>=s.trim().bytes().filter(|b| !matches!(b,b' '|b'\t'|b'\r'|b'\n')).collect();
    assert!(raw.len()%4==0,"invalid Base64 length");
    let mut out=Vec::with_capacity(raw.len()/4*3);
    for (i,p) in raw.chunks_exact(4).enumerate() {
        let last=i+1==raw.len()/4;
        let a=base64_digit(p[0]); let b=base64_digit(p[1]);
        out.push((a<<2)|(b>>4));
        if p[2]==b'=' {assert!(last&&p[3]==b'=',"invalid Base64 padding");continue;}
        let c=base64_digit(p[2]); out.push((b<<4)|(c>>2));
        if p[3]==b'=' {assert!(last,"invalid Base64 padding");continue;}
        out.push((c<<6)|base64_digit(p[3]));
    }
    out
}
fn url_encode(s: &str) -> String {
    use std::fmt::Write as _;
    let mut out=String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b,b'-'|b'_'|b'.'|b'~') {out.push(b as char);}
        else {write!(out,"%{b:02X}").unwrap();}
    }
    out
}
fn hex_digit(b:u8)->Option<u8> {
    match b {b'0'..=b'9'=>Some(b-b'0'),b'a'..=b'f'=>Some(b-b'a'+10),b'A'..=b'F'=>Some(b-b'A'+10),_=>None}
}
fn escaped_byte(s:&[u8],i:usize)->Option<u8>{
    if s.get(i)!=Some(&b'%'){return None;}
    Some(hex_digit(*s.get(i+1)?)?*16+hex_digit(*s.get(i+2)?)?)
}
fn url_decode(s: &str) -> String {
    let b=s.as_bytes();let mut out=String::new();let mut i=0;
    while i<b.len(){
        if b[i]==b'+' {out.push(' ');i+=1;continue;}
        if let Some(first)=escaped_byte(b,i) {
            let width=match first {0..=127=>1,194..=223=>2,224..=239=>3,240..=244=>4,_=>0};
            let mut raw=[0u8;4];raw[0]=first;
            if width>0 && (1..width).all(|j|match escaped_byte(b,i+j*3){Some(v)=>{raw[j]=v;true},None=>false}){
                if let Ok(value)=std::str::from_utf8(&raw[..width]){out.push_str(value);i+=width*3;continue;}
            }
            // Preserve invalid percent-encoded UTF-8 rather than corrupting text.
            out.push_str(&s[i..i+3]);i+=3;continue;
        }
        let ch=s[i..].chars().next().unwrap();out.push(ch);i+=ch.len_utf8();
    }
    out
}
fn encoding_builtin(name: &str, args: &[V]) -> V {
    let s=text(&args[0]);
    V::Str(match name {
        "base64encode" | "tobase64" | "base64decode" | "frombase64" => {
            let c=args.get(1).map(|v|charset(&text(v))).unwrap_or(Charset::Utf8);
            if matches!(name,"base64encode"|"tobase64"){base64_encode(&encode_text(&s,c))}
            else{decode_text(&base64_decode(&s),c)}
        }
        "urlencode"=>url_encode(&s), "urldecode"=>url_decode(&s),
        _=>unreachable!("unknown encoding builtin"),
    })
}
