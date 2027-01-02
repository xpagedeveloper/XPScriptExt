
// Scalar builtin implementations. The compiler validates names and arity before emission.
fn count(v: &V) -> usize {
    integer(v).max(0).try_into().unwrap_or(usize::MAX)
}
fn is_combining_mark(c: char) -> bool {
    // Unicode 15 general categories Mn, Mc and Me, plus grapheme extenders
    // outside those categories. This approximates .NET text elements
    // (base character plus combining marks), not full UAX #29 segmentation.
    const RANGES: &[(u32, u32)] = &[
        (0x300,0x36f), (0x483,0x489), (0x591,0x5bd), (0x5bf,0x5bf), (0x5c1,0x5c2), (0x5c4,0x5c5), (0x5c7,0x5c7), (0x610,0x61a),
        (0x64b,0x65f), (0x670,0x670), (0x6d6,0x6dc), (0x6df,0x6e4), (0x6e7,0x6e8), (0x6ea,0x6ed), (0x711,0x711), (0x730,0x74a),
        (0x7a6,0x7b0), (0x7eb,0x7f3), (0x7fd,0x7fd), (0x816,0x819), (0x81b,0x823), (0x825,0x827), (0x829,0x82d), (0x859,0x85b),
        (0x898,0x89f), (0x8ca,0x8e1), (0x8e3,0x903), (0x93a,0x93c), (0x93e,0x94f), (0x951,0x957), (0x962,0x963), (0x981,0x983),
        (0x9bc,0x9bc), (0x9be,0x9c4), (0x9c7,0x9c8), (0x9cb,0x9cd), (0x9d7,0x9d7), (0x9e2,0x9e3), (0x9fe,0x9fe), (0xa01,0xa03),
        (0xa3c,0xa3c), (0xa3e,0xa42), (0xa47,0xa48), (0xa4b,0xa4d), (0xa51,0xa51), (0xa70,0xa71), (0xa75,0xa75), (0xa81,0xa83),
        (0xabc,0xabc), (0xabe,0xac5), (0xac7,0xac9), (0xacb,0xacd), (0xae2,0xae3), (0xafa,0xaff), (0xb01,0xb03), (0xb3c,0xb3c),
        (0xb3e,0xb44), (0xb47,0xb48), (0xb4b,0xb4d), (0xb55,0xb57), (0xb62,0xb63), (0xb82,0xb82), (0xbbe,0xbc2), (0xbc6,0xbc8),
        (0xbca,0xbcd), (0xbd7,0xbd7), (0xc00,0xc04), (0xc3c,0xc3c), (0xc3e,0xc44), (0xc46,0xc48), (0xc4a,0xc4d), (0xc55,0xc56),
        (0xc62,0xc63), (0xc81,0xc83), (0xcbc,0xcbc), (0xcbe,0xcc4), (0xcc6,0xcc8), (0xcca,0xccd), (0xcd5,0xcd6), (0xce2,0xce3),
        (0xcf3,0xcf3), (0xd00,0xd03), (0xd3b,0xd3c), (0xd3e,0xd44), (0xd46,0xd48), (0xd4a,0xd4d), (0xd57,0xd57), (0xd62,0xd63),
        (0xd81,0xd83), (0xdca,0xdca), (0xdcf,0xdd4), (0xdd6,0xdd6), (0xdd8,0xddf), (0xdf2,0xdf3), (0xe31,0xe31), (0xe34,0xe3a),
        (0xe47,0xe4e), (0xeb1,0xeb1), (0xeb4,0xebc), (0xec8,0xece), (0xf18,0xf19), (0xf35,0xf35), (0xf37,0xf37), (0xf39,0xf39),
        (0xf3e,0xf3f), (0xf71,0xf84), (0xf86,0xf87), (0xf8d,0xf97), (0xf99,0xfbc), (0xfc6,0xfc6), (0x102b,0x103e), (0x1056,0x1059),
        (0x105e,0x1060), (0x1062,0x1064), (0x1067,0x106d), (0x1071,0x1074), (0x1082,0x108d), (0x108f,0x108f), (0x109a,0x109d), (0x135d,0x135f),
        (0x1712,0x1715), (0x1732,0x1734), (0x1752,0x1753), (0x1772,0x1773), (0x17b4,0x17d3), (0x17dd,0x17dd), (0x180b,0x180d), (0x180f,0x180f),
        (0x1885,0x1886), (0x18a9,0x18a9), (0x1920,0x192b), (0x1930,0x193b), (0x1a17,0x1a1b), (0x1a55,0x1a5e), (0x1a60,0x1a7c), (0x1a7f,0x1a7f),
        (0x1ab0,0x1ace), (0x1b00,0x1b04), (0x1b34,0x1b44), (0x1b6b,0x1b73), (0x1b80,0x1b82), (0x1ba1,0x1bad), (0x1be6,0x1bf3), (0x1c24,0x1c37),
        (0x1cd0,0x1cd2), (0x1cd4,0x1ce8), (0x1ced,0x1ced), (0x1cf4,0x1cf4), (0x1cf7,0x1cf9), (0x1dc0,0x1dff), (0x20d0,0x20f0), (0x2cef,0x2cf1),
        (0x2d7f,0x2d7f), (0x2de0,0x2dff), (0x302a,0x302f), (0x3099,0x309a), (0xa66f,0xa672), (0xa674,0xa67d), (0xa69e,0xa69f), (0xa6f0,0xa6f1),
        (0xa802,0xa802), (0xa806,0xa806), (0xa80b,0xa80b), (0xa823,0xa827), (0xa82c,0xa82c), (0xa880,0xa881), (0xa8b4,0xa8c5), (0xa8e0,0xa8f1),
        (0xa8ff,0xa8ff), (0xa926,0xa92d), (0xa947,0xa953), (0xa980,0xa983), (0xa9b3,0xa9c0), (0xa9e5,0xa9e5), (0xaa29,0xaa36), (0xaa43,0xaa43),
        (0xaa4c,0xaa4d), (0xaa7b,0xaa7d), (0xaab0,0xaab0), (0xaab2,0xaab4), (0xaab7,0xaab8), (0xaabe,0xaabf), (0xaac1,0xaac1), (0xaaeb,0xaaef),
        (0xaaf5,0xaaf6), (0xabe3,0xabea), (0xabec,0xabed), (0xfb1e,0xfb1e), (0xfe00,0xfe0f), (0xfe20,0xfe2f), (0x101fd,0x101fd), (0x102e0,0x102e0),
        (0x10376,0x1037a), (0x10a01,0x10a03), (0x10a05,0x10a06), (0x10a0c,0x10a0f), (0x10a38,0x10a3a), (0x10a3f,0x10a3f), (0x10ae5,0x10ae6), (0x10d24,0x10d27),
        (0x10eab,0x10eac), (0x10efd,0x10eff), (0x10f46,0x10f50), (0x10f82,0x10f85), (0x11000,0x11002), (0x11038,0x11046), (0x11070,0x11070), (0x11073,0x11074),
        (0x1107f,0x11082), (0x110b0,0x110ba), (0x110c2,0x110c2), (0x11100,0x11102), (0x11127,0x11134), (0x11145,0x11146), (0x11173,0x11173), (0x11180,0x11182),
        (0x111b3,0x111c0), (0x111c9,0x111cc), (0x111ce,0x111cf), (0x1122c,0x11237), (0x1123e,0x1123e), (0x11241,0x11241), (0x112df,0x112ea), (0x11300,0x11303),
        (0x1133b,0x1133c), (0x1133e,0x11344), (0x11347,0x11348), (0x1134b,0x1134d), (0x11357,0x11357), (0x11362,0x11363), (0x11366,0x1136c), (0x11370,0x11374),
        (0x11435,0x11446), (0x1145e,0x1145e), (0x114b0,0x114c3), (0x115af,0x115b5), (0x115b8,0x115c0), (0x115dc,0x115dd), (0x11630,0x11640), (0x116ab,0x116b7),
        (0x1171d,0x1172b), (0x1182c,0x1183a), (0x11930,0x11935), (0x11937,0x11938), (0x1193b,0x1193e), (0x11940,0x11940), (0x11942,0x11943), (0x119d1,0x119d7),
        (0x119da,0x119e0), (0x119e4,0x119e4), (0x11a01,0x11a0a), (0x11a33,0x11a39), (0x11a3b,0x11a3e), (0x11a47,0x11a47), (0x11a51,0x11a5b), (0x11a8a,0x11a99),
        (0x11c2f,0x11c36), (0x11c38,0x11c3f), (0x11c92,0x11ca7), (0x11ca9,0x11cb6), (0x11d31,0x11d36), (0x11d3a,0x11d3a), (0x11d3c,0x11d3d), (0x11d3f,0x11d45),
        (0x11d47,0x11d47), (0x11d8a,0x11d8e), (0x11d90,0x11d91), (0x11d93,0x11d97), (0x11ef3,0x11ef6), (0x11f00,0x11f01), (0x11f03,0x11f03), (0x11f34,0x11f3a),
        (0x11f3e,0x11f42), (0x13440,0x13440), (0x13447,0x13455), (0x16af0,0x16af4), (0x16b30,0x16b36), (0x16f4f,0x16f4f), (0x16f51,0x16f87), (0x16f8f,0x16f92),
        (0x16fe4,0x16fe4), (0x16ff0,0x16ff1), (0x1bc9d,0x1bc9e), (0x1cf00,0x1cf2d), (0x1cf30,0x1cf46), (0x1d165,0x1d169), (0x1d16d,0x1d172), (0x1d17b,0x1d182),
        (0x1d185,0x1d18b), (0x1d1aa,0x1d1ad), (0x1d242,0x1d244), (0x1da00,0x1da36), (0x1da3b,0x1da6c), (0x1da75,0x1da75), (0x1da84,0x1da84), (0x1da9b,0x1da9f),
        (0x1daa1,0x1daaf), (0x1e000,0x1e006), (0x1e008,0x1e018), (0x1e01b,0x1e021), (0x1e023,0x1e024), (0x1e026,0x1e02a), (0x1e08f,0x1e08f), (0x1e130,0x1e136),
        (0x1e2ae,0x1e2ae), (0x1e2ec,0x1e2ef), (0x1e4ec,0x1e4ef), (0x1e8d0,0x1e8d6), (0x1e944,0x1e94a), (0xe0100,0xe01ef),
    ];
    let n = c as u32;
    matches!(n, 0x200c | 0x200d | 0xff9e | 0xff9f | 0x1f3fb..=0x1f3ff | 0xe0020..=0xe007f)
        || RANGES.binary_search_by(|&(lo, hi)| if n < lo { std::cmp::Ordering::Greater } else if n > hi { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal }).is_ok()
}
fn column_starts(s: &str) -> Vec<usize> {
    // A leading combining mark forms its own column.
    s.char_indices().enumerate().filter(|(i, (_, c))| *i == 0 || !is_combining_mark(*c)).map(|(_, (i, _))| i).collect()
}

fn slice_text(s: &str, start: usize, n: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().collect();
    let start = start.min(units.len());
    let end = start.saturating_add(n).min(units.len());
    String::from_utf16_lossy(&units[start..end])
}

// XPscript uses UTF-16 offsets. For comparisons this bootstrap uses ordinal
// matching and ASCII case folding, not the host's locale collation.
fn compare_mode(v: Option<&V>) -> bool {
    match v.map(integer).unwrap_or(0) {
        0 => false, 1 => true, _ => script_error(5,"unsupported comparison mode"),
    }
}
fn fold_unit(c: u16, insensitive: bool) -> u16 {
    if insensitive && (65..=90).contains(&c) { c + 32 } else { c }
}
fn find_units(hay: &[u16], needle: &[u16], start: usize, insensitive: bool) -> Option<usize> {
    if start > hay.len() { return None; }
    if needle.is_empty() { return Some(start); }
    hay[start..].windows(needle.len()).position(|w| w.iter().zip(needle).all(|(&a,&b)| fold_unit(a,insensitive)==fold_unit(b,insensitive))).map(|i| start+i)
}
fn find_nth_units(hay: &[u16], needle: &[u16], insensitive: bool, occurrences: i64, back: bool) -> Option<usize> {
    // Non-overlapping matches, counted from the left, or from the right for
    // the Back variants (HCL compMethod/occurrences arguments).
    let mut matches = Vec::new();
    let mut pos = 0;
    while let Some(i) = find_units(hay, needle, pos, insensitive) {
        matches.push(i);
        pos = i + needle.len();
    }
    let n = usize::try_from(occurrences).ok()?;
    if back { matches.len().checked_sub(n).map(|i| matches[i]) } else { matches.get(n - 1).copied() }
}
fn repeat_char(ch: char, n: usize) -> String {
    if n>(16*1024*1024)/ch.len_utf8(){script_error(5,"String exceeds bootstrap allocation limit");}
    std::iter::repeat(ch).take(n).collect()
}
fn code_unit(n: i64) -> char {
    let n = u16::try_from(n).unwrap_or_else(|_|script_error(5,"invalid UTF-16 code"));
    char::from_u32(n as u32).unwrap_or(char::REPLACEMENT_CHARACTER)
}
fn decimal_prefix(s: &str) -> f64 {
    let s = s.trim_start();
    let b = s.as_bytes();
    let mut i = 0;
    if matches!(b.first(), Some(b'+' | b'-')) { i += 1; }
    let mut digits = 0;
    while i < b.len() && b[i].is_ascii_digit() { i+=1; digits+=1; }
    if b.get(i)==Some(&b'.') {
        i+=1;
        while i<b.len() && b[i].is_ascii_digit() { i+=1; digits+=1; }
    }
    if digits==0 { return 0.0; }
    let end=i;
    if matches!(b.get(i), Some(b'e' | b'E')) {
        i+=1;
        if matches!(b.get(i), Some(b'+' | b'-')) { i+=1; }
        let first=i;
        while i<b.len() && b[i].is_ascii_digit() { i+=1; }
        if i==first { i=end; }
    }
    s[..i].parse::<f64>().unwrap_or(0.0)
}
fn replace_text(args: &[V]) -> String {
    let s=text(&args[0]);
    let h:Vec<u16>=s.encode_utf16().collect();
    let n:Vec<u16>=text(&args[1]).encode_utf16().collect();
    let replacement:Vec<u16>=text(&args[2]).encode_utf16().collect();
    let start=args.get(3).map(count).unwrap_or(1).saturating_sub(1).min(h.len());
    let limit=args.get(4).map(integer).unwrap_or(-1);
    let insensitive=compare_mode(args.get(5));
    if n.is_empty() || limit==0 { return s; }
    let mut out=h[..start].to_vec();
    let mut pos=start;
    let mut done=0i64;
    while limit<0 || done<limit {
        let Some(i)=find_units(&h,&n,pos,insensitive) else { break; };
        out.extend_from_slice(&h[pos..i]);
        out.extend_from_slice(&replacement);
        if out.len()>16*1024*1024{script_error(5,"Replace exceeds bootstrap allocation limit");}
        pos=i+n.len();
        done+=1;
    }
    out.extend_from_slice(&h[pos..]);
    String::from_utf16_lossy(&out)
}


// Byte-string operations use the compile-time program charset.
// Conversion counts in this API are signed 32-bit values.
fn byte_count(v: &V) -> usize {
    i32::try_from(integer(v)).unwrap_or_else(|_|script_error(6,"Integer overflow")).max(0) as usize
}
fn byte_slice(bytes: &[u8], start: usize, n: usize) -> String {
    let start = start.min(bytes.len());
    let end = start.saturating_add(n).min(bytes.len());
    decode_slice(&bytes[start..end],PROGRAM_CHARSET)
}
fn proper_case(s: &str) -> String {
    // Locale-independent approximation of XPscript's lower-then-title-case.
    // Apostrophes within words do not begin a new word.
    let mut at_start = true;
    let mut result = String::new();
    for c in s.to_lowercase().chars() {
        if c.is_alphabetic() {
            if at_start { result.extend(c.to_uppercase()); } else { result.push(c); }
            at_start = false;
        } else {
            result.push(c);
            if c != '\'' && c != '\u{2019}' && !c.is_numeric() { at_start = true; }
        }
    }
    result
}
fn align_text(s: &str, width: usize, right: bool) -> String {
    if width>16*1024*1024{script_error(5,"alignment exceeds bootstrap allocation limit");}
    let len = s.encode_utf16().count();
    if len >= width {
        return slice_text(s, if right {len-width} else {0}, width);
    }
    let padding = " ".repeat(width-len);
    if right { padding + s } else { s.to_owned() + &padding }
}

fn lenbp_size(value: &V, variant: bool, member: bool) -> usize {
    match value {
        V::Null => script_error(94, "Invalid use of Null"),
        V::Empty => 0,
        V::Record(_, fields) if !variant => fields.iter().map(|field| lenbp_size(field, false, true)).try_fold(0usize, usize::checked_add).unwrap_or_else(|| script_error(6, "Integer overflow")),
        V::Array(array) if member => array.borrow().data.iter().map(|field| lenbp_size(field, false, true)).try_fold(0usize, usize::checked_add).unwrap_or_else(|| script_error(6, "Integer overflow")),
        V::Array(_) | V::List(_) | V::Record(..) => script_error(13, "LenBP requires a scalar or Type value"),
        _ if variant => encode_text(&text(value), PROGRAM_CHARSET).len(),
        V::Str(s) => encode_text(s, PROGRAM_CHARSET).len(),
        V::Byte(_) => 1,
        V::Integer(_) | V::Single(_) => 4,
        V::Long(_) | V::Double(_) | V::Date(_) => 8,
        V::Bool(_) => 2,
        V::Currency(_) => 16,
    }
}

fn lenbp(value: &V, variant: bool) -> V {
    V::Integer(i32::try_from(lenbp_size(value, variant, false)).unwrap_or_else(|_| script_error(6, "Integer overflow")))
}

fn builtin(name: &str, args: Vec<V>) -> V {
    if matches!(name,"array"|"arrayappend"|"arraygetindex"|"arrayreplace"|"arrayunique"|"arrayslice"|"arraysplice"|"arraysort"|"join"|"implode")
        && args.iter().any(|value|match value{
            V::Record(..)=>true,
            V::Array(array)=>matches!(array.borrow().element,T::Record(_)),
            _=>false,
        }){
        script_error(13,"scalar array functions do not support Type values");
    }
    if name == "rnd" { return rnd(&args); }
    if name == "array" { return array_result(T::Variant,0,args); }
    if name == "arrayappend" { return array_append(&args); }
    if name == "arraygetindex" { return array_get_index(&args); }
    if name == "arrayreplace" { return array_replace(&args); }
    if name == "arrayunique" { return array_unique(&args); }
    if name == "arrayslice" { return array_slice(&args); }
    if name == "arraysplice" { return array_splice(&args); }
    if name == "arraysort" { return array_sort(&args); }
    if name == "split" { return split_array(&args); }
    if matches!(name,"join"|"implode") { return join_array(&args); }
    if matches!(name,"err"|"erl"|"error"|"error$"|"errfunc"|"errfile"){return error_builtin(name,&args);}
    if matches!(name,"week"|"weekofyear"|"weekday"|"weekdayname"|"monthname"|"dateadd"|"datediff"|"datepart"|"timer") {
        return calendar_builtin(name,&args);
    }
    if matches!(name,"now"|"today"|"date"|"time"|"datenumber"|"timenumber"|"datevalue"|"timevalue"|"year"|"month"|"day"|"hour"|"minute"|"second") {
        return date_builtin(name,&args);
    }
    let a = &args[0];
    match name {
        "len" => V::Integer(i32::try_from(text(a).encode_utf16().count()).unwrap_or_else(|_|script_error(6,"Integer overflow"))),
        "lenc" => {
            if matches!(a, V::Null) { script_error(94, "Invalid use of Null"); }
            let columns = column_starts(&text(a)).len();
            V::Integer(i32::try_from(columns).unwrap_or_else(|_| script_error(6, "Integer overflow")))
        }
        "lenb" => V::Integer(i32::try_from(encode_text(&text(a),PROGRAM_CHARSET).len()).unwrap_or_else(|_|script_error(6,"Integer overflow"))),
        "leftc" => {
            // XPscript propagates Null instead of raising error 94 as LenC does.
            if matches!(a, V::Null) { return V::Null; }
            let n = count(&args[1]);
            let s = text(a);
            if n == 0 { return V::Str(String::new()); }
            let end = column_starts(&s).get(n).copied().unwrap_or(s.len());
            V::Str(s[..end].to_owned())
        }
        "midc" => {
            if matches!(a, V::Null) { script_error(94, "Invalid use of Null"); }
            let start = count(&args[1]).saturating_sub(1);
            let s = text(a);
            let starts = column_starts(&s);
            let Some(&start_byte) = starts.get(start) else { return V::Str(String::new()); };
            let end_byte = match args.get(2).map(count) {
                None => s.len(),
                Some(0) => return V::Str(String::new()),
                Some(n) => start.checked_add(n).and_then(|i| starts.get(i)).copied().unwrap_or(s.len()),
            };
            V::Str(s[start_byte..end_byte].to_owned())
        }
        "rightc" => {
            if matches!(a, V::Null) { script_error(94, "Invalid use of Null"); }
            let n = count(&args[1]);
            if n == 0 { return V::Str(String::new()); }
            let s = text(a);
            let starts = column_starts(&s);
            let start = starts.len().checked_sub(n).map(|idx| starts[idx]).unwrap_or(0);
            V::Str(s[start..].to_owned())
        }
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
        "fulltrim" => V::Str(text(a).split(|c: char| matches!(c, ' ' | '\t' | '\r' | '\n')).filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" ")),
        "space" => {
            let n = count(a);
            if n>16*1024*1024{script_error(5,"Space exceeds bootstrap allocation limit");}
            V::Str(" ".repeat(n))
        }
        "strreverse" => V::Str(text(a).chars().rev().collect()),

        "asc" => V::Integer(i32::from(text(a).encode_utf16().next().unwrap_or(0))),
        "chr" => V::Str(code_unit(integer(a)).to_string()),
        "uni" => V::Integer(text(a).chars().next().map(|c| c as i32).unwrap_or(0)),
        "uchr" => V::Str(char::from_u32(u32::try_from(integer(a)).unwrap_or_else(|_|script_error(5,"invalid Unicode scalar"))).unwrap_or_else(||script_error(5,"invalid Unicode scalar")).to_string()),
        "string" => {
            let ch = match &args[1] {
                v if integral(v).is_some() => code_unit(integer(v)),
                v => text(v).encode_utf16().next().map(|c| code_unit(c as i64)).unwrap_or('\0'),
            };
            V::Str(repeat_char(ch,count(a)))
        }
        "ustring" => {
            let ch = match &args[1] {
                v if integral(v).is_some() => char::from_u32(u32::try_from(integer(v)).unwrap_or_else(|_|script_error(5,"invalid Unicode scalar"))).unwrap_or_else(||script_error(5,"invalid Unicode scalar")),
                v => text(v).chars().next().unwrap_or('\0'),
            };
            V::Str(repeat_char(ch,count(a)))
        }
        "replace" => V::Str(replace_text(&args)),
        "instr" => {
            // XPscript supports 2 arguments, or explicit start with 3/4.
            let (begin, source, needle, mode) = if args.len()==2 {(1,&args[0],&args[1],None)}
                else {(integer(a),&args[1],&args[2],args.get(3))};
            if begin<1 {script_error(5,"InStr start must be positive");}
            let h:Vec<u16>=text(source).encode_utf16().collect();
            let n:Vec<u16>=text(needle).encode_utf16().collect();
            let start=usize::try_from(begin-1).unwrap_or(usize::MAX);
            if h.is_empty() || start>=h.len() {return V::Integer(0);}
            V::Integer(find_units(&h,&n,start,compare_mode(mode)).map(|i|i32::try_from(i+1).unwrap_or_else(|_|script_error(6,"Integer overflow"))).unwrap_or(0))
        }
        "instrc" => {
            let start=byte_count(a).saturating_sub(1);
            let hay=text(&args[1]).chars().collect::<Vec<_>>();
            let needle=text(&args[2]).chars().collect::<Vec<_>>();
            if start>=hay.len(){return V::Integer(0);}
            if needle.is_empty(){return V::Integer(i32::try_from(start+1).unwrap_or_else(|_|script_error(6,"Integer overflow")));}
            V::Integer(hay[start..].windows(needle.len()).position(|w|w==needle.as_slice()).map(|p|i32::try_from(start+p+1).unwrap_or_else(|_|script_error(6,"Integer overflow"))).unwrap_or(0))
        }
        "strcompare" | "strcomp" => {
            let ci=compare_mode(args.get(2));
            let x=text(a); let y=text(&args[1]);
            let ordering=x.encode_utf16().map(|c|fold_unit(c,ci)).cmp(y.encode_utf16().map(|c|fold_unit(c,ci)));
            V::Integer(match ordering { std::cmp::Ordering::Less=>-1,std::cmp::Ordering::Equal=>0,std::cmp::Ordering::Greater=>1 })
        }
        "strtoken" => {
            let s=text(a); let d=text(&args[1]);
            // HCL: wordNumber 0 means the first word; negative counts back
            // from the last word. Optional compMethod as in StrLeft.
            let i=match integer(&args[2]) {0=>1,n=>n};
            let insensitive=compare_mode(args.get(3));
            let h:Vec<u16>=s.encode_utf16().collect();
            let n:Vec<u16>=d.encode_utf16().collect();
            let mut tokens=Vec::new();
            if n.is_empty() {tokens.push(&h[..]);}
            else {
                let mut pos=0;
                while let Some(m)=find_units(&h,&n,pos,insensitive) {
                    tokens.push(&h[pos..m]);
                    pos=m+n.len();
                }
                tokens.push(&h[pos..]);
            }
            let index=if i>0 {usize::try_from(i-1).ok()} else {tokens.len().checked_sub(usize::try_from(-i).unwrap_or(usize::MAX))};
            V::Str(index.and_then(|i|tokens.get(i)).map(|t|String::from_utf16_lossy(t)).unwrap_or_default())
        }
        "strleft" | "strleftback" | "strright" | "strrightback" => {
            let s=text(a); let d=text(&args[1]);
            let insensitive=compare_mode(args.get(2));
            let occurrences=args.get(3).map(integer).unwrap_or(1);
            if occurrences<1 {script_error(5,"occurrences must be positive");}
            let left=name.starts_with("strleft");
            let h:Vec<u16>=s.encode_utf16().collect();
            let n:Vec<u16>=d.encode_utf16().collect();
            let index=if n.is_empty(){None}else{find_nth_units(&h,&n,insensitive,occurrences,name.ends_with("back"))};
            V::Str(match (left,index) {
                (true,Some(i))=>String::from_utf16_lossy(&h[..i]),
                (false,Some(i))=>String::from_utf16_lossy(&h[i+n.len()..]),
                (true,None)=>s,(false,None)=>String::new()})
        }
        "val" => V::Double(decimal_prefix(&text(a))),
        "str" => {
            if matches!(a,V::Empty) {return V::Str("0".into());}
            let s=text(a);
            let numeric=if is_numeric(a) {Some(number(a))}else{None};
            V::Str(if numeric.is_some_and(|n|n>=0.0) {format!(" {s}")}else{s})
        }
        "hex" => V::Str(format!("{:X}",integer(a) as u64)),
        "bin" => V::Str(format!("{:b}",integer(a) as u64)),
        "oct" => V::Str(format!("{:o}",integer(a) as u64)),
        "round" => {
            let n=number(a); let digits=args.get(1).map(integer).unwrap_or(0);
            if !(0..=15).contains(&digits){script_error(5,"Round digits out of range");}
            if !n.is_finite(){script_error(5,"invalid Round input");}
            let scale=10f64.powi(digits as i32);
            V::Double(if n.abs()>=1e16 {n}else{(n*scale).round_ties_even()/scale})
        }


        "leftb" => V::Str(byte_slice(&encode_text(&text(a),PROGRAM_CHARSET), 0, byte_count(&args[1]))),
        "leftbp" => V::Str(byte_prefix(&encode_text(&text(a),PROGRAM_CHARSET),PROGRAM_CHARSET,byte_count(&args[1]))),
        "rightb" => {
            let bytes=encode_text(&text(a),PROGRAM_CHARSET);
            let start=bytes.len().saturating_sub(byte_count(&args[1]));
            V::Str(byte_slice(&bytes,start,usize::MAX))
        }
        "rightbp" => {
            let bytes=encode_text(&text(a),PROGRAM_CHARSET);
            let start=bytes.len().saturating_sub(byte_count(&args[1]));
            V::Str(byte_mid_prefix(&bytes,PROGRAM_CHARSET,start,usize::MAX))
        }
        "midb" => {
            let start=byte_count(&args[1]).saturating_sub(1);
            let n=args.get(2).map(byte_count).unwrap_or(usize::MAX);
            V::Str(byte_slice(&encode_text(&text(a),PROGRAM_CHARSET),start,n))
        }
        "midbp" => {
            let start=byte_count(&args[1]).saturating_sub(1);
            let n=args.get(2).map(byte_count).unwrap_or(usize::MAX);
            V::Str(byte_mid_prefix(&encode_text(&text(a),PROGRAM_CHARSET),PROGRAM_CHARSET,start,n))
        }
        "instrb" => {
            let (begin,s,n)=if args.len()==2 {(1,text(a),text(&args[1]))}
                else {(integer(a),text(&args[1]),text(&args[2]))};
            if begin<1 {script_error(5,"InStrB start must be positive");}
            let hay=encode_text(&s,PROGRAM_CHARSET); let needle=encode_text(&n,PROGRAM_CHARSET);
            let start=usize::try_from(begin-1).unwrap_or(usize::MAX);
            if hay.is_empty() || start>=hay.len() {return V::Integer(0);}
            let found=if needle.is_empty() {Some(start)}
                else {hay[start..].windows(needle.len()).position(|w|w==needle.as_slice()).map(|p|start+p)};
            V::Integer(found.map(|p|i32::try_from(p+1).unwrap_or_else(|_|script_error(6,"Integer overflow"))).unwrap_or(0))
        }
        "instrbp" => {
            let (start,s,n)=if args.len()==2 {(0,text(a),text(&args[1]))}
                else {(byte_count(a).saturating_sub(1),text(&args[1]),text(&args[2]))};
            let Some((char_start,_))=s.char_indices().nth(start) else {return V::Integer(0)};
            let hay=encode_text(&s,PROGRAM_CHARSET); let needle=encode_text(&n,PROGRAM_CHARSET);
            let byte_start=encode_text(&s[..char_start],PROGRAM_CHARSET).len();
            if needle.is_empty(){return V::Integer(i32::try_from(start+1).unwrap_or_else(|_|script_error(6,"Integer overflow")));}
            let found=hay[byte_start..].windows(needle.len()).position(|w|w==needle.as_slice()).map(|p|byte_start+p);
            V::Integer(found.map(|p|i32::try_from(p+1).unwrap_or_else(|_|script_error(6,"Integer overflow"))).unwrap_or(0))
        }
        "strconv" => {
            let s=text(a);
            let mode=match &args[1] {
                V::Str(name)=>match name.trim().to_ascii_lowercase().as_str() {
                    "upper"|"uppercase"=>1, "lower"|"lowercase"=>2, "proper"|"propercase"=>3,
                    _=>script_error(5,"unsupported StrConv conversion"),
                },
                v=>integer(v),
            };
            V::Str(match mode {1=>s.to_uppercase(),2=>s.to_lowercase(),3=>proper_case(&s),
                _=>script_error(5,"unsupported StrConv conversion")})
        }
        "lset" | "rset" => V::Str(align_text(&text(a),byte_count(&args[1]),name=="rset")),

        "typename" => V::Str(type_info(a).0),
        "datatype" => V::Integer(type_info(a).1),
        "isnumeric" => V::Bool(is_numeric(a)),
        "isdate" => V::Bool(is_date(a)),
        "isdefined" => V::Bool({
            // XPscript platform constants; product constants of a host product are not defined here.
            let name=text(a);
            let name=name.trim().to_ascii_uppercase();
            if cfg!(windows) { matches!(name.as_str(),"WINDOWS"|"WIN32"|"OLE") }
            else if cfg!(target_os="linux") { matches!(name.as_str(),"UNIX"|"LINUX") }
            else if cfg!(target_os="macos") { matches!(name.as_str(),"UNIX"|"MAC") }
            else { name=="UNIX" }
        }),
        "isobject" => V::Bool(matches!(a,V::Record(..))),
        "isscalar" => V::Bool(!matches!(a,V::Null|V::Array(_)|V::List(_)|V::Record(..))),
        "isarray" => V::Bool(matches!(a,V::Array(_))),
        "islist" => V::Bool(false),
        "lbound"|"ubound"=>V::Integer(array_bound(a,args.get(1),name=="ubound")),
        "isnull" => V::Bool(matches!(a,V::Null)),
        "isempty" | "isunknown" => V::Bool(matches!(a,V::Empty)),
        "base64encode" | "base64decode" | "tobase64" | "frombase64" | "urlencode" | "urldecode" => encoding_builtin(name,&args),
        "sgn" => {
            let n = number(a);
            if !n.is_finite(){script_error(5,"invalid numeric argument");}
            V::Integer(if n < 0.0 {-1} else if n > 0.0 {1} else {0})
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
            if !result.is_finite(){script_error(if result.is_nan()||name=="log"{5}else{6},"invalid numeric result");}
            V::Double(result)
        }
    }
}
