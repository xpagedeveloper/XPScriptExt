// Comparison and logical operators share the scalar runtime in typed and Variant expressions.
use std::cmp::Ordering;
fn relational(op:&str)->bool {matches!(op,"="|"<>"|"<"|"<="|">"|">=")}
fn logical(op:&str)->bool {matches!(op,"and"|"or"|"xor"|"eqv"|"imp")}
fn decimal_order(a:Decimal,b:Decimal)->Ordering {
    // Scale only the remainder: it always fits even at the full 28-place precision.
    let ap=Decimal::power(a.scale);let bp=Decimal::power(b.scale);
    (a.coefficient/ap).cmp(&(b.coefficient/bp)).then_with(||{
        ((a.coefficient%ap)*Decimal::power(28-a.scale))
            .cmp(&((b.coefficient%bp)*Decimal::power(28-b.scale)))
    })
}
fn numeric_order(a:&V,b:&V)->Ordering {
    if let (Some(a),Some(b))=(integral(a),integral(b)){return a.cmp(&b);}
    if (matches!(a,V::Currency(_))||matches!(b,V::Currency(_)))
        && !matches!(a,V::Single(_)|V::Double(_)) && !matches!(b,V::Single(_)|V::Double(_)) {
        return decimal_order(decimal(a),decimal(b));
    }
    // Preserve integer precision when comparing a floating value with a Long.
    fn compare_int_float(i:i64,f:f64)->Ordering {
        if !f.is_finite(){script_error(13,"invalid numeric comparison");}
        if f>=9223372036854775808.0{return Ordering::Less;}
        if f<i64::MIN as f64{return Ordering::Greater;}
        i.cmp(&(f as i64)).then_with(||0.0f64.partial_cmp(&f.fract()).unwrap())
    }
    if let Some(i)=integral(a) {
        if matches!(b,V::Single(_)|V::Double(_)){return compare_int_float(i,number(b));}
    }
    if let Some(i)=integral(b) {
        if matches!(a,V::Single(_)|V::Double(_)){return compare_int_float(i,number(a)).reverse();}
    }
    number(a).partial_cmp(&number(b)).unwrap_or_else(||script_error(13,"invalid numeric comparison"))
}
fn relate(op:&str,a:V,b:V,dynamic:bool)->V {
    if matches!(&a,V::Null)||matches!(&b,V::Null){return V::Null;}
    let order=if matches!(&a,V::Date(_))||matches!(&b,V::Date(_)) {
        if matches!(&a,V::Bool(_))||matches!(&b,V::Bool(_)){script_error(13,"Date cannot be compared with Boolean");}
        date_value(&a).cmp(&date_value(&b))
    } else if let (V::Bool(a),V::Bool(b))=(&a,&b) {
        a.cmp(b)
    } else if (dynamic || !matches!((&a,&b),(V::Str(_),V::Str(_))))
        && (is_numeric(&a)||matches!(&a,V::Empty))
        && (is_numeric(&b)||matches!(&b,V::Empty)) {
        numeric_order(&a,&b)
    } else {
        // shortcut: ordinal UTF-16 comparison until locale/Option Compare support.
        text(&a).encode_utf16().cmp(text(&b).encode_utf16())
    };
    V::Bool(match op {"="=>order==Ordering::Equal,"<>"=>order!=Ordering::Equal,
        "<"=>order==Ordering::Less,"<="=>order!=Ordering::Greater,
        ">"=>order==Ordering::Greater,">="=>order!=Ordering::Less,_=>unreachable!()})
}
fn logical_integer(v:&V)->i64 {
    // XPscript's mixed Boolean/integer operators use Convert.ToInt64 (True = 1).
    if let V::Bool(b)=v {i64::from(*b)} else {integer(v)}
}
fn logical_not(v:V)->V {
    match v {V::Empty=>V::Empty,V::Bool(b)=>V::Bool(!b),_=>V::Long(!logical_integer(&v))}
}
fn logic(op:&str,a:V,b:V)->V {
    if matches!(&a,V::Empty)||matches!(&b,V::Empty){return V::Empty;}
    if let (V::Bool(a),V::Bool(b))=(&a,&b){
        return V::Bool(match op {"and"=>*a&&*b,"or"=>*a||*b,"xor"=>*a^*b,"eqv"=>a==b,"imp"=>!*a||*b,_=>unreachable!()});
    }
    let a=logical_integer(&a);let b=logical_integer(&b);
    V::Long(match op {"and"=>a&b,"or"=>a|b,"xor"=>a^b,"eqv"=>!(a^b),"imp"=>!a|b,_=>unreachable!()})
}


fn condition_value(v:&V)->bool {
    match v {
        V::Null|V::Empty=>false,
        V::Bool(b)=>*b,
        V::Str(s) if s.trim().eq_ignore_ascii_case("true")=>true,
        V::Str(s) if s.trim().eq_ignore_ascii_case("false")=>false,
        V::Str(_)|V::Date(_)=>script_error(13,"invalid Boolean condition"),
        _=>number(v)!=0.0,
    }
}


// Select Case uses the reference's case-comparison rules, not Variant arithmetic.
// Empty is CLR-null-like; numeric text participates in numeric matching.
fn select_order(a:&V,b:&V)->Ordering{
    match (a,b){
        (V::Empty,V::Empty)=>return Ordering::Equal,
        (V::Empty,_)=>return Ordering::Less,
        (_,V::Empty)=>return Ordering::Greater,
        _=>{}
    }
    if is_numeric(a)&&is_numeric(b){
        // Keep exact comparisons for supported native integral/decimal values.
        return numeric_order(a,b);
    }
    if matches!(a,V::Date(_))||matches!(b,V::Date(_)){
        return date_value(a).cmp(&date_value(b));
    }
    // shortcut: ordinal UTF-16 until locale/Option Compare support.
    text(a).encode_utf16().cmp(text(b).encode_utf16())
}
fn select_compare(value:&V,op:&str,other:V)->bool{
    let order=select_order(value,&other);
    match op{
        "="=>order==Ordering::Equal,"<>"=>order!=Ordering::Equal,
        "<"=>order==Ordering::Less,"<="=>order!=Ordering::Greater,
        ">"=>order==Ordering::Greater,">="=>order!=Ordering::Less,
        _=>unreachable!("invalid Case Is comparison"),
    }
}
fn select_between(value:&V,low:V,high:V)->bool{
    select_order(value,&low)!=Ordering::Less && select_order(value,&high)!=Ordering::Greater
}
