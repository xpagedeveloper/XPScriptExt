
// Scalar builtin implementations. The compiler validates names and arity before emission.
fn count(v: &V) -> usize {
    integer(v).max(0).try_into().unwrap_or(usize::MAX)
}
fn is_column_start(c: char) -> bool {
    !matches!(c, '\u{0300}'..='\u{036f}' | '\u{0e31}' | '\u{0e34}'..='\u{0e3a}' | '\u{0e47}'..='\u{0e4e}')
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
    if matches!(name,"array"|"arrayappend"|"arraygetindex"|"arrayreplace"|"arrayunique"|"arrayslice"|"arraysplice"|"arraysort"|"join")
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
    if name == "join" { return join_array(&args); }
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
            let columns = text(a).chars().filter(|c| is_column_start(*c)).count();
            V::Integer(i32::try_from(columns).unwrap_or_else(|_| script_error(6, "Integer overflow")))
        }
        "lenb" => V::Integer(i32::try_from(encode_text(&text(a),PROGRAM_CHARSET).len()).unwrap_or_else(|_|script_error(6,"Integer overflow"))),
        "leftc" => {
            if matches!(a, V::Null) { script_error(94, "Invalid use of Null"); }
            let n = count(&args[1]);
            let s = text(a);
            if n == 0 { return V::Str(String::new()); }
            let end = s.char_indices().filter(|(_, c)| is_column_start(*c))
                .nth(n).map(|(i, _)| i).unwrap_or(s.len());
            V::Str(s[..end].to_owned())
        }
        "midc" => {
            if matches!(a, V::Null) { script_error(94, "Invalid use of Null"); }
            let start = count(&args[1]).saturating_sub(1);
            let s = text(a);
            let mut cols = s.char_indices().filter(|(_, c)| is_column_start(*c)).map(|(i, _)| i);
            let Some(start_byte) = cols.nth(start) else { return V::Str(String::new()); };
            let end_byte = match args.get(2).map(count) {
                None => s.len(),
                Some(0) => return V::Str(String::new()),
                Some(n) => cols.nth(n - 1).unwrap_or(s.len()),
            };
            V::Str(s[start_byte..end_byte].to_owned())
        }
        "rightc" => {
            if matches!(a, V::Null) { script_error(94, "Invalid use of Null"); }
            let n = count(&args[1]);
            if n == 0 { return V::Str(String::new()); }
            let s = text(a);
            let starts: Vec<usize> = s.char_indices().filter(|(_, c)| is_column_start(*c)).map(|(i, _)| i).collect();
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
            let s=text(a); let d=text(&args[1]); let i=integer(&args[2]);
            V::Str(if i<1 {String::new()} else if d.is_empty() {if i==1{s}else{String::new()}}
                else {usize::try_from(i-1).ok().and_then(|i|s.split(&d).nth(i)).unwrap_or("").to_owned()})
        }
        "strleft" | "strleftback" | "strright" | "strrightback" => {
            let s=text(a); let d=text(&args[1]);
            let left=name.starts_with("strleft");
            let index=if d.is_empty(){None}else if name.ends_with("back"){s.rfind(&d)}else{s.find(&d)};
            V::Str(match (left,index) {(true,Some(i))=>s[..i].to_owned(),(false,Some(i))=>s[i+d.len()..].to_owned(),(true,None)=>s,(false,None)=>String::new()})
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

        "typename" => V::Str(type_info(a).0.to_owned()),
        "datatype" => V::Integer(type_info(a).1),
        "isnumeric" => V::Bool(is_numeric(a)),
        "isdate" => V::Bool(is_date(a)),
        "isobject" => V::Bool(matches!(a,V::Record(..))),
        "isscalar" => V::Bool(!matches!(a,V::Array(_)|V::List(_)|V::Record(..))),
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
