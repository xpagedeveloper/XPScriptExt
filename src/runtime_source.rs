// Embedded native scalar runtime. Not a bytecode interpreter.
use std::{cell::RefCell, rc::Rc};
#[derive(Clone, Debug)]
enum V { Int(i64), Float(f64), Bool(bool), Str(String) }
#[derive(Clone, Copy)]
enum T { Byte, Integer, Long, Single, Double, Boolean, String }
type Slot = Rc<RefCell<V>>;
fn slot(v: V) -> Slot { Rc::new(RefCell::new(v)) }
fn get(s: &Slot) -> V { s.borrow().clone() }
fn put(s: &Slot, t: T, v: V) { *s.borrow_mut() = coerce(t, v); }
fn default_value(t: T) -> V {
    match t {
        T::Byte | T::Integer | T::Long => V::Int(0),
        T::Single | T::Double => V::Float(0.0),
        T::Boolean => V::Bool(false), T::String => V::Str(String::new()),
    }
}
fn text(v: &V) -> String {
    match v {
        V::Int(n) => n.to_string(), V::Float(n) => n.to_string(),
        V::Bool(b) => if *b {"True"} else {"False"}.into(), V::Str(s) => s.clone(),
    }
}
fn number(v: &V) -> f64 {
    match v {
        V::Int(n) => *n as f64, V::Float(n) => *n,
        V::Bool(b) => if *b {-1.0} else {0.0},
        V::Str(s) => s.trim().parse().expect("invalid numeric conversion"),
    }
}
fn integer(v: &V) -> i64 {
    if let V::Int(n) = v { return *n; }
    if let V::Str(s) = v { if let Ok(n) = s.trim().parse::<i64>() { return n; } }
    let n = number(v).round_ties_even();
    assert!(n.is_finite() && n >= i64::MIN as f64 && n < 9223372036854775808.0, "integer overflow");
    n as i64
}
fn coerce(t: T, v: V) -> V {
    match t {
        T::Byte => V::Int(u8::try_from(integer(&v)).expect("Byte overflow").into()),
        T::Integer => V::Int(i32::try_from(integer(&v)).expect("Integer overflow").into()),
        T::Long => V::Int(integer(&v)),
        T::Single => { let n = number(&v) as f32; assert!(n.is_finite(), "Single overflow"); V::Float(n as f64) }
        T::Double => { let n = number(&v); assert!(n.is_finite(), "Double overflow"); V::Float(n) }
        T::Boolean => V::Bool(match &v {
            V::Bool(b) => *b, V::Str(s) if s.eq_ignore_ascii_case("true") => true,
            V::Str(s) if s.eq_ignore_ascii_case("false") => false, _ => number(&v) != 0.0,
        }),
        T::String => V::Str(text(&v)),
    }
}
fn unary(op: &str, v: V) -> V {
    if op == "+" { return v; }
    match v { V::Int(n) => V::Int(n.checked_neg().expect("integer overflow")), _ => V::Float(-number(&v)) }
}
fn binary(op: &str, a: V, b: V) -> V {
    if op == "&" { return V::Str(text(&a) + &text(&b)); }
    if op == "+" && (matches!(&a, V::Str(_)) || matches!(&b, V::Str(_))) {
        let x = text(&a); let y = text(&b);
        if x.trim().parse::<f64>().is_err() || y.trim().parse::<f64>().is_err() { return V::Str(x + &y); }
    }
    if op == "\\" || op == "mod" {
        let (x, y) = (integer(&a), integer(&b));
        return V::Int(if op == "\\" {x.checked_div(y)} else {x.checked_rem(y)}.expect("invalid integer division"));
    }
    if let (V::Int(x), V::Int(y)) = (&a, &b) {
        let result = match op { "+" => x.checked_add(*y), "-" => x.checked_sub(*y), "*" => x.checked_mul(*y), _ => None };
        if op != "/" { return V::Int(result.expect("integer overflow")); }
    }
    let (x, y) = (number(&a), number(&b));
    let n = match op { "+" => x+y, "-" => x-y, "*" => x*y, "/" => x/y, _ => unreachable!() };
    assert!(n.is_finite(), "invalid floating point result");
    V::Float(n)
}
