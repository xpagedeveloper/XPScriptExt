#[derive(Clone, Debug, PartialEq)]
pub enum Kind { Word(String), Int(i64), Float(f64, String), Text(String), Sym(char), Rel(String), Newline, Eof }
#[derive(Clone, Debug)]
pub struct Token { pub kind: Kind, pub line: usize }

pub fn lex(source: &str) -> Result<Vec<Token>, String> {
    lex_text(source.strip_prefix('\u{feff}').unwrap_or(source))
}

pub(crate) fn lex_text(source: &str) -> Result<Vec<Token>, String> {
    let mut chars = source.chars().peekable();
    let mut tokens = Vec::new();
    let mut line = 1;
    while let Some(c) = chars.next() {
        let kind = match c {
            '\r' => continue,
            '\n' => Kind::Newline,
            c if c.is_whitespace() => continue,
            '\'' => { while chars.peek().is_some_and(|c| *c != '\n') { chars.next(); } continue; }
            '"' => {
                let mut s = String::new();
                loop {
                    match chars.next() {
                        Some('"') if chars.peek() == Some(&'"') => { chars.next(); s.push('"'); }
                        Some('"') => break,
                        None | Some('\n' | '\r') => return Err(format!("line {line}: unterminated string")),
                        Some(c) => s.push(c),
                    }
                }
                Kind::Text(s)
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let mut s = c.to_string();
                while chars.peek().is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_') {
                    s.push(chars.next().unwrap());
                }
                if s.eq_ignore_ascii_case("error") && chars.peek()==Some(&'
            }
            c if c.is_ascii_digit() => {
                let mut s = c.to_string();
                while chars.peek().is_some_and(|c| c.is_ascii_digit()) { s.push(chars.next().unwrap()); }
                if chars.peek() == Some(&'.') {
                    s.push(chars.next().unwrap());
                    while chars.peek().is_some_and(|c| c.is_ascii_digit()) { s.push(chars.next().unwrap()); }
                    let n: f64 = s.parse().map_err(|_| format!("line {line}: invalid number"))?;
                    if !n.is_finite() { return Err(format!("line {line}: non-finite number")); }
                    Kind::Float(n, s)
                } else {
                    Kind::Int(s.parse().map_err(|_| format!("line {line}: integer out of range"))?)
                }
            }
            '<' | '>' | '=' if chars.peek().is_some_and(|n| matches!((c,*n),('<','=')|('>','=')|('<','>')|('>','<')|('=','<')|('=','>'))) => {
                let next=chars.next().unwrap();
                Kind::Rel(match (c,next) {('<','=')|('=','<')=>"<=",('>','=')|('=','>')=>">=",_=>"<>"}.into())
            }
            '<' | '>' => Kind::Rel(c.to_string()),
            '(' | ')' | ',' | ':' | '=' | '+' | '-' | '*' | '/' | '\\' | '&' => Kind::Sym(c),
            _ => return Err(format!("line {line}: unsupported character {c:?}")),
        };
        let newline = kind == Kind::Newline;
        tokens.push(Token { kind, line });
        if newline { line += 1; }
    }
    tokens.push(Token { kind: Kind::Eof, line });
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn case_and_quotes() {
        let t = lex("DiM X As String ' comment\nPrint \"a\"\"b\"").unwrap();
        assert_eq!(t[0].kind, Kind::Word("dim".into()));
        assert!(t.iter().any(|t| t.kind == Kind::Text("a\"b".into())));
    }
    #[test] fn invalid_string() { assert!(lex("Print \"oops").is_err()); }
}
) {s.push(chars.next().unwrap());}
                Kind::Word(s.to_ascii_lowercase())
            }
            c if c.is_ascii_digit() => {
                let mut s = c.to_string();
                while chars.peek().is_some_and(|c| c.is_ascii_digit()) { s.push(chars.next().unwrap()); }
                if chars.peek() == Some(&'.') {
                    s.push(chars.next().unwrap());
                    while chars.peek().is_some_and(|c| c.is_ascii_digit()) { s.push(chars.next().unwrap()); }
                    let n: f64 = s.parse().map_err(|_| format!("line {line}: invalid number"))?;
                    if !n.is_finite() { return Err(format!("line {line}: non-finite number")); }
                    Kind::Float(n, s)
                } else {
                    Kind::Int(s.parse().map_err(|_| format!("line {line}: integer out of range"))?)
                }
            }
            '<' | '>' | '=' if chars.peek().is_some_and(|n| matches!((c,*n),('<','=')|('>','=')|('<','>')|('>','<')|('=','<')|('=','>'))) => {
                let next=chars.next().unwrap();
                Kind::Rel(match (c,next) {('<','=')|('=','<')=>"<=",('>','=')|('=','>')=>">=",_=>"<>"}.into())
            }
            '<' | '>' => Kind::Rel(c.to_string()),
            '(' | ')' | ',' | ':' | '=' | '+' | '-' | '*' | '/' | '\\' | '&' => Kind::Sym(c),
            _ => return Err(format!("line {line}: unsupported character {c:?}")),
        };
        let newline = kind == Kind::Newline;
        tokens.push(Token { kind, line });
        if newline { line += 1; }
    }
    tokens.push(Token { kind: Kind::Eof, line });
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn case_and_quotes() {
        let t = lex("DiM X As String ' comment\nPrint \"a\"\"b\"").unwrap();
        assert_eq!(t[0].kind, Kind::Word("dim".into()));
        assert!(t.iter().any(|t| t.kind == Kind::Text("a\"b".into())));
    }
    #[test] fn invalid_string() { assert!(lex("Print \"oops").is_err()); }
}
