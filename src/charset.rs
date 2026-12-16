// Shared by the parser and the generated runtime so names cannot drift.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Charset { Utf8, Utf16Le, Utf16Be, Latin1, Latin9, Windows1252, Ascii }
impl Charset {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name.trim().to_ascii_lowercase().replace('_', "-").as_str() {
            "" | "default" | "utf8" | "utf-8" | "utf8-bom" | "utf-8-bom" => Self::Utf8,
            "unicode" | "utf16" | "utf-16" | "utf-16le" | "utf16le-nobom" | "utf-16le-nobom" => Self::Utf16Le,
            "utf-16be" | "utf16be-nobom" | "utf-16be-nobom" => Self::Utf16Be,
            "ansi" | "latin1" | "latin-1" | "iso8859-1" | "iso-8859-1" => Self::Latin1,
            "latin9" | "latin-9" | "iso8859-15" | "iso-8859-15" => Self::Latin9,
            "windows-1252" | "windows1252" | "cp1252" | "1252" => Self::Windows1252,
            "ascii" | "us-ascii" => Self::Ascii,
            _ => return None,
        })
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
pub fn encode_text(s: &str, c: Charset) -> Vec<u8> {
    match c {
        Charset::Utf8 => s.as_bytes().to_vec(),
        Charset::Latin1 | Charset::Latin9 | Charset::Windows1252 | Charset::Ascii => s.chars().map(|ch|encode_single(ch,c)).collect(),
        Charset::Utf16Le | Charset::Utf16Be => s.encode_utf16().flat_map(|u| {
            if matches!(c, Charset::Utf16Le) { u.to_le_bytes() } else { u.to_be_bytes() }
        }).collect(),
    }
}
pub fn decode_bytes(bytes: &[u8], c: Charset) -> Result<String, String> {
    match c {
        Charset::Utf8 => String::from_utf8(bytes.to_vec()).map_err(|_|"invalid UTF-8".into()),
        Charset::Latin1 | Charset::Latin9 | Charset::Windows1252 | Charset::Ascii => Ok(bytes.iter().map(|&b|single_byte(b,c)).collect()),
        Charset::Utf16Le | Charset::Utf16Be => {
            if bytes.len()%2!=0 {return Err("invalid UTF-16 byte length".into());}
            let units:Vec<u16>=bytes.chunks_exact(2).map(|p| {
                if matches!(c, Charset::Utf16Le) {u16::from_le_bytes([p[0],p[1]])} else {u16::from_be_bytes([p[0],p[1]])}
            }).collect();
            String::from_utf16(&units).map_err(|_|"invalid UTF-16".into())
        }
    }
}

// Detect a preamble only at the start of a complete text input.
// The BOM overrides the fallback charset; never call this on binary payloads.
pub fn decode_text_input(bytes: &[u8], fallback: Charset) -> Result<String, String> {
    // Check UTF-32 before UTF-16 because the LE signatures overlap.
    if bytes.starts_with(&[0xff,0xfe,0,0]) || bytes.starts_with(&[0,0,0xfe,0xff]) {
        return Err("unsupported UTF-32 BOM".into());
    }
    let (body,charset)=if let Some(body)=bytes.strip_prefix(&[0xef,0xbb,0xbf]) {
        (body,Charset::Utf8)
    } else if let Some(body)=bytes.strip_prefix(&[0xff,0xfe]) {
        (body,Charset::Utf16Le)
    } else if let Some(body)=bytes.strip_prefix(&[0xfe,0xff]) {
        (body,Charset::Utf16Be)
    } else {
        (bytes,fallback)
    };
    decode_bytes(body,charset)
}
