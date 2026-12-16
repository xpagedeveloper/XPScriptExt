// Portable text codecs shared by the scalar encoding API and future file I/O.
// These helpers never depend on the host locale or filesystem.
fn charset(name: &str) -> Charset {
    if name.trim().is_empty() || name.trim().eq_ignore_ascii_case("default") {
        PROGRAM_CHARSET
    } else {
        Charset::parse(name).expect("unsupported charset")
    }
}
// Windows-1252 uses Latin-1 outside 0x80..0x9F. Undefined slots retain
// their C1 control code points so every byte round-trips deterministically.
const CP1252: [char;32] = [
    '€','\u{81}','‚','ƒ','„','…','†','‡','ˆ','‰','Š','‹','Œ','\u{8d}','Ž','\u{8f}',
    '\u{90}','‘','’','“','”','•','–','—','˜','™','š','›','œ','\u{9d}','ž','Ÿ',
];
const LATIN9: [(u8,char);8] = [
    (0xa4,'€'),(0xa6,'Š'),(0xa8,'š'),(0xb4,'Ž'),(0xb8,'ž'),(0xbc,'Œ'),(0xbd,'œ'),(0xbe,'Ÿ'),
];
fn single_byte(b: u8, c: Charset) -> char {
    match c {
        Charset::Windows1252 if (0x80..=0x9f).contains(&b) => CP1252[(b-0x80) as usize],
        Charset::Latin9 => LATIN9.iter().find(|&&(n,_)|n==b).map(|&(_,ch)|ch).unwrap_or(char::from(b)),
        Charset::Ascii if !b.is_ascii() => '?',
        _ => char::from(b),
    }
}
fn encode_single(ch: char, c: Charset) -> u8 {
    if let Ok(b)=u8::try_from(ch as u32) {
        if single_byte(b,c)==ch { return b; }
    }
    match c {
        Charset::Windows1252 => CP1252.iter().position(|&x|x==ch).map(|i|0x80+i as u8).unwrap_or(b'?'),
        Charset::Latin9 => LATIN9.iter().find(|&&(_,x)|x==ch).map(|&(b,_)|b).unwrap_or(b'?'),
        _ => b'?',
    }
}
fn encode_text(s: &str, c: Charset) -> Vec<u8> {
    match c {
        Charset::Utf8 => s.as_bytes().to_vec(),
        Charset::Latin1 | Charset::Latin9 | Charset::Windows1252 | Charset::Ascii => s.chars().map(|ch|encode_single(ch,c)).collect(),
        Charset::Utf16Le | Charset::Utf16Be => s.encode_utf16().flat_map(|u| {
            if matches!(c, Charset::Utf16Le) { u.to_le_bytes() } else { u.to_be_bytes() }
        }).collect(),
    }
}
fn decode_text(bytes: &[u8], c: Charset) -> String {
    match c {
        Charset::Utf8 => String::from_utf8(bytes.to_vec()).expect("invalid UTF-8"),
        Charset::Latin1 | Charset::Latin9 | Charset::Windows1252 | Charset::Ascii => bytes.iter().map(|&b|single_byte(b,c)).collect(),
        Charset::Utf16Le | Charset::Utf16Be => {
            assert!(bytes.len()%2==0,"invalid UTF-16 byte length");
            let units:Vec<u16>=bytes.chunks_exact(2).map(|p| {
                if matches!(c, Charset::Utf16Le) {u16::from_le_bytes([p[0],p[1]])} else {u16::from_be_bytes([p[0],p[1]])}
            }).collect();
            String::from_utf16(&units).expect("invalid UTF-16")
        }
    }
}
// Byte slicing can cut a multibyte character; unlike Base64 decode,
// it replaces incomplete code units instead of rejecting the whole slice.
fn decode_slice(bytes: &[u8], c: Charset) -> String {
    match c {
        Charset::Utf8 => String::from_utf8_lossy(bytes).into_owned(),
        Charset::Utf16Le | Charset::Utf16Be => {
            let units:Vec<u16>=bytes.chunks_exact(2).map(|p| {
                if matches!(c, Charset::Utf16Le) {u16::from_le_bytes([p[0],p[1]])} else {u16::from_be_bytes([p[0],p[1]])}
            }).collect();
            let mut s=String::from_utf16_lossy(&units);
            if bytes.len()%2!=0 {s.push(char::REPLACEMENT_CHARACTER);}
            s
        }
        _ => decode_text(bytes,c),
    }
}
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
            let c=args.get(1).map(|v|charset(&text(v))).unwrap_or(PROGRAM_CHARSET);
            if matches!(name,"base64encode"|"tobase64"){base64_encode(&encode_text(&s,c))}
            else{decode_text(&base64_decode(&s),c)}
        }
        "urlencode"=>url_encode(&s), "urldecode"=>url_decode(&s),
        _=>unreachable!("unknown encoding builtin"),
    })
}
