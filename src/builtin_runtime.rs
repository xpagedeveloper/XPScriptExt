
// Scalar builtin implementations. The compiler validates names and arity before emission.
fn count(v: &V) -> usize {
    integer(v).max(0).try_into().unwrap_or(usize::MAX)
}
fn slice_text(s: &str, start: usize, n: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().collect();
    let start = start.min(units.len());
    let end = start.saturating_add(n).min(units.len());
    String::from_utf16_lossy(&units[start..end])
}
fn builtin(name: &str, args: Vec<V>) -> V {
    let a = &args[0];
    match name {
        "len" => V::Int(text(a).encode_utf16().count() as i64),
        "lenb" => V::Int(text(a).len() as i64),
        "left" => V::Str(slice_text(&text(a), 0, count(&args[1]))),
        "right" => {
            let s = text(a);
            let len = s.encode_utf16().count();
            V::Str(slice_text(&s, len.saturating_sub(count(&args[1])), usize::MAX))
        }
        "mid" => {
            let start = count(&args[1]).saturating_sub(1);
            let n = args.get(2).map(count).unwrap_or(usize::MAX);
            V::Str(slice_text(&text(a), start, n))
        }
        "lcase" => V::Str(text(a).to_lowercase()),
        "ucase" => V::Str(text(a).to_uppercase()),
        "ltrim" => V::Str(text(a).trim_start().to_owned()),
        "rtrim" => V::Str(text(a).trim_end().to_owned()),
        "trim" => V::Str(text(a).trim().to_owned()),
        "fulltrim" => V::Str(text(a).split_whitespace().collect::<Vec<_>>().join(" ")),
        "space" => {
            let n = count(a);
            assert!(n <= 16 * 1024 * 1024, "Space exceeds bootstrap allocation limit");
            V::Str(" ".repeat(n))
        }
        "strreverse" => V::Str(text(a).chars().rev().collect()),
        "sgn" => {
            let n = number(a);
            assert!(n.is_finite(), "invalid numeric argument");
            V::Int(if n < 0.0 {-1} else if n > 0.0 {1} else {0})
        }
        _ => {
            let n = number(a);
            let result = match name {
                "abs" => n.abs(), "int" => n.floor(), "fix" => n.trunc(),
                "sqr" => n.sqrt(), "sin" => n.sin(), "cos" => n.cos(),
                "tan" => n.tan(), "atn" => n.atan(), "atn2" => n.atan2(number(&args[1])),
                "asin" => n.asin(), "acos" => n.acos(), "exp" => n.exp(),
                "log" => n.ln(), "fraction" => n.fract(),
                _ => unreachable!("unregistered builtin"),
            };
            assert!(result.is_finite(), "invalid numeric result");
            V::Float(result)
        }
    }
}
