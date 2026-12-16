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
