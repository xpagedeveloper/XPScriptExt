// Embedded native scalar runtime. Not a bytecode interpreter.
use std::{cell::RefCell, rc::Rc};
#[derive(Clone, Debug)]
enum V { Byte(u8), Integer(i32), Long(i64), Single(f32), Double(f64), Bool(bool), Str(String), Currency(Decimal), Date(BasicDate), Null, Empty, Array(Rc<RefCell<BasicArray>>), List(Rc<RefCell<BasicList>>), Record(usize,Vec<V>) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum T { Byte, Integer, Long, Single, Double, Boolean, String, Variant, Currency, Date, Record(usize) }
#[derive(Clone)]
enum Slot { Local(Rc<RefCell<V>>), Element(V,Vec<V>), ListElement(V,String), RecordField(Box<Slot>,Vec<usize>) }
fn slot(v: V) -> Slot { Slot::Local(Rc::new(RefCell::new(v))) }
// A whole Type read has value semantics. An array field read still aliases
// its descriptor, just like a declared array variable.
fn record_copy(value:&V)->V{
    match value{
        V::Record(id,fields)=>V::Record(*id,fields.iter().map(record_copy).collect()),
        V::Array(array)=>V::Array(Rc::new(RefCell::new(array.borrow().clone()))),
        scalar=>scalar.clone(),
    }
}
fn read_value(value:&V)->V{
    if matches!(value,V::Record(..)){record_copy(value)}else{value.clone()}
}
fn get(s: &Slot) -> V {
    match s {Slot::Local(v)=>read_value(&v.borrow()),Slot::Element(array,indices)=>array_get(array.clone(),indices.clone()),Slot::ListElement(list,tag)=>list_get_key(list,tag),
        Slot::RecordField(root,path)=>match root.as_ref(){
            Slot::Local(cell)=>read_value(record_at(&cell.borrow(),path)),
            Slot::Element(value,indices)=>{
                let array=array_ref(value);
                let borrowed=array.borrow();
                read_value(record_at(&borrowed.data[borrowed.offset(indices)],path))
            }
            Slot::ListElement(value,key)=>{
                let list=list_ref(value);
                let borrowed=list.borrow();
                let entry=borrowed.values.get(key).unwrap_or_else(||script_error(9,"list element does not exist"));
                read_value(record_at(entry,path))
            }
            _=>script_error(13,"invalid Type storage"),
        }}
}
// CFG frame values originate from the same internal local slot, not a script assignment.
// A record (or an as-yet uninitialized alias) must retain its exact saved value.
fn restore_local(s:&Slot,v:V){
    match s{Slot::Local(cell)=>*cell.borrow_mut()=v,_=>unreachable!("CFG frame requires a local slot")}
}
fn put(s: &Slot, t: T, v: V) {
    let v=assign_value(t,v);
    match s {Slot::Local(cell)=>*cell.borrow_mut()=v,Slot::Element(array,indices)=>array_set(array.clone(),indices.clone(),v),Slot::ListElement(list,tag)=>list_set(list.clone(),V::Str(tag.clone()),v),
        Slot::RecordField(root,path)=>{
            if matches!(&v,V::Array(_)|V::List(_)){script_error(13,"whole-array field assignment and collection-valued Variant fields are not supported");}
            match root.as_ref(){
                Slot::Local(cell)=>*record_at_mut(&mut cell.borrow_mut(),path)=v,
                Slot::Element(value,indices)=>{
                    let array=array_ref(value);
                    let mut borrowed=array.borrow_mut();
                    let offset=borrowed.offset(indices);
                    *record_at_mut(&mut borrowed.data[offset],path)=v;
                }
                Slot::ListElement(value,key)=>{
                    let list=list_ref(value);
                    let mut borrowed=list.borrow_mut();
                    let entry=borrowed.values.get_mut(key).unwrap_or_else(||script_error(9,"list element does not exist"));
                    *record_at_mut(entry,path)=v;
                }
                _=>script_error(13,"invalid Type storage"),
            }
        }}
}
fn record_at<'a>(mut value:&'a V,path:&[usize])->&'a V{
    for index in path{
        value=match value{
            V::Record(_,fields)=>&fields[*index],
            _=>script_error(13,"invalid Type field access"),
        };
    }
    value
}
fn record_at_mut<'a>(mut value:&'a mut V,path:&[usize])->&'a mut V{
    for index in path{
        value=match value{
            V::Record(_,fields)=>&mut fields[*index],
            _=>script_error(13,"invalid Type field access"),
        };
    }
    value
}
fn record_field(root:&Slot,path:&[usize])->Slot{
    match root{
        Slot::Local(_)|Slot::ListElement(..)|Slot::Element(..)=>Slot::RecordField(Box::new(root.clone()),path.to_vec()),
        Slot::RecordField(owner,parent)=>{
            let mut indices=parent.clone();
            indices.extend_from_slice(path);
            Slot::RecordField(owner.clone(),indices)
        }
    }
}
// Copy collection descriptors once. Whole Type reads already own their data.
fn copy_value(value:V)->V{
    match value{
        V::Array(array)=>{
            let array=array.borrow();
            let data=array.data.iter().map(read_value).collect();
            V::Array(Rc::new(RefCell::new(BasicArray{element:array.element,dynamic:array.dynamic,bounds:array.bounds.clone(),data})))
        },
        V::List(list)=>{
            let list=list.borrow();
            let values=list.values.iter().map(|(key,value)|(key.clone(),read_value(value))).collect();
            V::List(Rc::new(RefCell::new(BasicList{element:list.element,values,order:list.order.clone()})))
        },
        scalar=>scalar,
    }
}
fn int_literal(n: i64) -> V {
    match i32::try_from(n) { Ok(n) => V::Integer(n), Err(_) => V::Long(n) }
}
fn integral(v: &V) -> Option<i64> {
    match v { V::Byte(n) => Some(i64::from(*n)), V::Integer(n) => Some(i64::from(*n)), V::Long(n) => Some(*n), _ => None }
}
fn integral_result(n: i64, long: bool) -> V {
    if long { V::Long(n) } else { int_literal(n) }
}
fn default_value(t: T) -> V {
    match t {
        T::Byte => V::Byte(0), T::Integer => V::Integer(0), T::Long => V::Long(0),
        T::Single => V::Single(0.0), T::Double => V::Double(0.0),
        T::Boolean => V::Bool(false), T::String => V::Str(String::new()), T::Variant => V::Empty, T::Currency => V::Currency(Decimal::ZERO), T::Date => V::Date(BasicDate::MIN),
        T::Record(id)=>record_default(id),
    }
}
fn text(v: &V) -> String {
    match v {
        V::Byte(n) => n.to_string(), V::Integer(n) => n.to_string(), V::Long(n) => n.to_string(),
        V::Single(n) => n.to_string(), V::Double(n) => n.to_string(),
        V::Bool(b) => if *b {"True"} else {"False"}.into(), V::Str(s) => s.clone(), V::Null | V::Empty => String::new(), V::Currency(d) => d.render(), V::Date(d) => d.render(), V::Array(_)=>script_error(13,"array cannot be converted to String"), V::List(_)=>script_error(13,"list cannot be converted to String"), V::Record(..)=>script_error(13,"Type cannot be converted to String"),
    }
}
fn number(v: &V) -> f64 {
    match v {
        V::Byte(n) => f64::from(*n), V::Integer(n) => f64::from(*n), V::Long(n) => *n as f64,
        V::Single(n) => f64::from(*n), V::Double(n) => *n,
        V::Bool(b) => if *b {-1.0} else {0.0},
        V::Str(s) => s.trim().parse().unwrap_or_else(|_|script_error(13,"invalid numeric conversion")),
        V::Empty => 0.0, V::Null => script_error(13,"cannot convert Null to a number"),
        V::Currency(d) => d.render().parse().expect("invalid Currency"),
        V::Date(_) => script_error(13,"Date requires explicit CDbl conversion"),
        V::Array(_)=>script_error(13,"array cannot be converted to a number"), V::List(_)=>script_error(13,"list cannot be converted to a number"), V::Record(..)=>script_error(13,"Type cannot be converted to a number"),
    }
}
fn integer(v: &V) -> i64 {
    if let V::Currency(d)=v {return i64::try_from(Decimal::rounded(d.coefficient,Decimal::power(d.scale))).unwrap_or_else(|_|script_error(6,"integer overflow"));}
    if let Some(n) = integral(v) { return n; }
    if let V::Str(s) = v {
        if let Ok(n) = s.trim().parse::<i64>() { return n; }
        // Integral text beyond i64 must overflow, not round through f64 into range.
        if s.trim().parse::<i128>().is_ok() { script_error(6,"integer overflow"); }
    }
    let n = number(v).round_ties_even();
    if !n.is_finite() || n<i64::MIN as f64 || n>=9223372036854775808.0 {script_error(6,"integer overflow");}
    n as i64
}
fn coerce(t: T, v: V) -> V {
    if matches!(&v,V::Record(..))&&!matches!(t,T::Record(_)){script_error(13,"Type requires a matching Type target");}
    match t {
        T::Record(id)=>match v{V::Record(actual,_) if actual==id=>v,_=>script_error(13,"Type mismatch")},
        T::Byte => V::Byte(u8::try_from(integer(&v)).unwrap_or_else(|_|script_error(6,"Byte overflow"))),
        T::Integer => V::Integer(i32::try_from(integer(&v)).unwrap_or_else(|_|script_error(6,"Integer overflow"))),
        T::Long => V::Long(integer(&v)),
        T::Single => { let n = number(&v) as f32; if !n.is_finite(){script_error(6,"Single overflow");} V::Single(n) }
        T::Double => { let n = if let V::Date(d)=&v {d.to_oa()}else{number(&v)}; if !n.is_finite(){script_error(6,"Double overflow");} V::Double(n) }
        T::Boolean => V::Bool(match &v {
            V::Bool(b) => *b, V::Str(s) if s.trim().eq_ignore_ascii_case("true") => true,
            V::Str(s) if s.trim().eq_ignore_ascii_case("false") => false, _ => number(&v) != 0.0,
        }),
        T::String => V::Str(text(&v)), T::Variant => v, T::Currency => V::Currency(decimal(&v)), T::Date => V::Date(date_value(&v)),
    }
}
fn assign_value(t: T, v: V) -> V {
    if matches!(&v,V::Null) && !matches!(t,T::Variant){script_error(13,"Null requires a Variant target");}
    coerce(t,v)
}
// XPscript's scalar type codes, not legacy LotusScript storage widths.
fn type_info(v: &V) -> (String, i32) {
    let (name,code)=match v {
        V::Byte(_) => ("BYTE",17), V::Integer(_) => ("INTEGER",2), V::Long(_) => ("LONG",3),
        V::Single(_) => ("SINGLE",4), V::Double(_) => ("DOUBLE",5),
        V::Bool(_) => ("BOOLEAN",11), V::Str(_) => ("STRING",8),
        V::Empty => ("EMPTY",0), V::Null => ("NULL",1), V::Currency(_) => ("CURRENCY",6), V::Date(_) => ("DATE",7), V::Array(_)=>("ARRAY",8192),
        V::List(list)=>{
            let element=match list.borrow().element {
                T::Record(id)=>RECORD_NAMES[id].to_owned(),
                ty=>format!("{ty:?}").to_ascii_uppercase(),
            };
            return (format!("{element} LIST"),2048);
        },
        V::Record(id,_)=>return (RECORD_NAMES[*id].to_owned(),34),
    };
    (name.to_owned(),code)
}
fn is_numeric(v: &V) -> bool {
    match v {
        V::Bool(_) | V::Empty | V::Null | V::Date(_) | V::Array(_) | V::List(_) | V::Record(..) => false,
        // Invariant decimal syntax; culture-specific NumberStyles.Any forms are pending.
        V::Str(s) => s.trim().parse::<f64>().is_ok_and(|n|n.is_finite()),
        _ => true,
    }
}
fn unary(op: &str, v: V) -> V {
    if matches!(&v,V::Array(_)|V::List(_)|V::Record(..)){script_error(13,"scalar operator requires a scalar");}
    if op=="not" {return logical_not(v);}
    if matches!(&v,V::Null) { return V::Null; }
    if matches!(&v,V::Empty) { return V::Double(0.0); }
    if matches!(&v,V::Currency(_)) {return currency_unary(op,v);}
    if op == "+" { return v; }
    if let Some(n) = integral(&v) {
        return integral_result(n.checked_neg().unwrap_or_else(||script_error(6,"integer overflow")), matches!(v,V::Long(_)));
    }
    match v { V::Single(n) => V::Single(-n), _ => V::Double(-number(&v)) }
}
fn binary(op: &str, a: V, b: V) -> V {
    if matches!(&a,V::Array(_)|V::List(_)|V::Record(..))||matches!(&b,V::Array(_)|V::List(_)|V::Record(..)){script_error(13,"scalar operator requires scalars");}
    if relational(op) {return relate(op,a,b,false);}
    if logical(op) {return logic(op,a,b);}
    if op == "&" {
        if matches!(&a,V::Null) && matches!(&b,V::Null) { return V::Null; }
        return V::Str(text(&a) + &text(&b));
    }
    if matches!(&a,V::Null) || matches!(&b,V::Null) { return V::Null; }
    if matches!(op,"+"|"-"|"*"|"/") && (matches!(&a,V::Currency(_)) || matches!(&b,V::Currency(_))) {return currency_binary(op,a,b);}
    if op == "+" && (matches!(&a,V::Empty) || matches!(&b,V::Empty)) { return V::Empty; }
    if op == "+" && (matches!(&a, V::Str(_)) || matches!(&b, V::Str(_))) {
        let x = text(&a); let y = text(&b);
        if x.trim().parse::<f64>().is_err() || y.trim().parse::<f64>().is_err() { return V::Str(x + &y); }
    }
    let long = matches!(&a,V::Long(_)) || matches!(&b,V::Long(_));
    if op == "\\" || op == "mod" {
        let (x, y) = (integer(&a), integer(&b));
        return integral_result(checked_integer_division(op,x,y),long);
    }
    if let (Some(x), Some(y)) = (integral(&a), integral(&b)) {
        let result = match op { "+" => x.checked_add(y), "-" => x.checked_sub(y), "*" => x.checked_mul(y), _ => None };
        if op != "/" { return integral_result(result.unwrap_or_else(||script_error(6,"integer overflow")),long); }
    }
    let (x, y) = (number(&a), number(&b));
    if op=="/" && y==0.0 {script_error(11,"Division by zero");}
    let n = match op { "+" => x+y, "-" => x-y, "*" => x*y, "/" => x/y, _ => unreachable!() };
    if !n.is_finite(){script_error(6,"invalid floating point result");}
    V::Double(n)
}

// Dynamic arithmetic follows the Variant result rules, rather than a typed target.
fn variant_unary(op: &str, v: V) -> V {
    if matches!(&v,V::Array(_)|V::List(_)|V::Record(..)){script_error(13,"scalar operator requires a scalar");}
    if op=="not" {return logical_not(v);}
    if matches!(&v,V::Null) { return V::Null; }
    V::Double(if op=="+" { number(&v) } else { -number(&v) })
}
fn variant_binary(op: &str, a: V, b: V) -> V {
    if matches!(&a,V::Array(_)|V::List(_)|V::Record(..))||matches!(&b,V::Array(_)|V::List(_)|V::Record(..)){script_error(13,"scalar operator requires scalars");}
    if relational(op) {return relate(op,a,b,true);}
    if logical(op) {return logic(op,a,b);}
    if op=="&" || matches!(&a,V::Null) || matches!(&b,V::Null) {
        return binary(op,a,b);
    }
    if op=="+" {
        if matches!(&a,V::Empty) || matches!(&b,V::Empty) { return V::Empty; }
        if matches!(&a,V::Str(_)) || (matches!(&b,V::Str(_)) && !is_numeric(&b)) {
            return V::Str(text(&a)+&text(&b));
        }
    }
    if op=="\\" || op=="mod" {
        let (x,y)=(integer(&a),integer(&b));
        return V::Long(checked_integer_division(op,x,y));
    }
    let (x,y)=(number(&a),number(&b));
    if op=="/" && y==0.0 {script_error(11,"Division by zero");}
    let n=match op {"+"=>x+y,"-"=>x-y,"*"=>x*y,"/"=>x/y,_=>unreachable!()};
    if !n.is_finite(){script_error(6,"invalid floating point result");}
    V::Double(n)
}


// Bounds and step are evaluated once, as in XPscript's Range.
// checked_add terminates a range at the signed 64-bit boundary without wrapping.
#[derive(Clone,Copy)]
struct ForRange {next:Option<i64>,end:i64,step:i64}
impl Iterator for ForRange {
    type Item=i64;
    fn next(&mut self)->Option<i64> {
        let n=self.next?;
        if (self.step>0 && n>self.end)||(self.step<0 && n<self.end) {
            self.next=None;return None;
        }
        self.next=n.checked_add(self.step);
        Some(n)
    }
}
fn for_range(start:V,end:V,step:V)->ForRange {
    let (start,end,step)=(integer(&start),integer(&end),integer(&step));
    if step==0{script_error(5,"For Step cannot be zero");}
    ForRange{next:Some(start),end,step}
}

fn checked_integer_division(op:&str,x:i64,y:i64)->i64 {
    if y==0 {script_error(11,"Division by zero");}
    (if op=="\\" {x.checked_div(y)}else{x.checked_rem(y)})
        .unwrap_or_else(||script_error(6,"integer overflow"))
}
