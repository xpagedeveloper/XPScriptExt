//! Compile-time scalar evaluation reuses the native runtime's checked operations.
#![allow(dead_code)]
use crate::ast::{Expr,Ty};
use std::collections::HashMap;
include!("../runtime_source.rs");
include!("../array_runtime.rs");
include!("../list_runtime.rs");
include!("../error_runtime.rs");
include!("../currency_runtime.rs");
include!("../date_runtime.rs");
include!("../operator_runtime.rs");
include!("../random_runtime.rs");
use crate::charset::*;
include!("../encoding_runtime.rs");
include!("../builtin_runtime.rs");
fn record_default(_:usize)->V{script_error(13,"Type constants are not supported")}
const RECORD_DEFAULT_WEIGHTS:&[usize]=&[];
const RECORD_NAMES:&[&str]=&[];
const SOURCE_FILES:&[(&str,usize,usize)]=&[];
const PROGRAM_CHARSET:Charset=Charset::Utf8;
const PROGRAM_COMPARE_NO_CASE:bool=false;
// Clock reads are never valid in a constant initializer.
fn local_now()->BasicDate{unreachable!("constant evaluator cannot read the clock")}

#[derive(Clone,Debug)]
pub(super) struct Value(V);
impl Value {
    pub(super) fn emit(&self)->String{
        match &self.0 {
            V::Byte(n)=>format!("V::Byte({n}u8)"),
            V::Integer(n)=>format!("V::Integer({n}i32)"),
            V::Long(n)=>format!("V::Long({n}i64)"),
            V::Single(n)=>format!("V::Single({n:?}f32)"),
            V::Double(n)=>format!("V::Double({n:?}f64)"),
            V::Bool(n)=>format!("V::Bool({n})"),
            V::Str(s)=>format!("V::Str({s:?}.to_owned())"),
            V::Currency(d)=>format!("V::Currency(Decimal{{coefficient:{}i128,scale:{}u32}})",d.coefficient,d.scale),
            V::Date(d)=>format!("V::Date(BasicDate({}i64))",d.0),
            _=>unreachable!("unsupported constant value"),
        }
    }
}
fn target(ty:Ty)->T{
    match ty{
        Ty::Byte=>T::Byte,Ty::Integer=>T::Integer,Ty::Long=>T::Long,
        Ty::Single=>T::Single,Ty::Double=>T::Double,Ty::Boolean=>T::Boolean,
        Ty::String=>T::String,Ty::Currency=>T::Currency,Ty::Date=>T::Date,
        Ty::Variant=>script_error(13,"Variant constants are not supported"),
        Ty::Record(_)=>script_error(13,"Type constants are not supported"),
    }
}
fn eval(e:&Expr,values:&HashMap<String,Value>,currency:bool)->V{
    match e{
        Expr::Int(n)=>int_literal(*n),
        Expr::Float(n,raw)=>if currency{V::Currency(Decimal::parse(raw))}else if n.is_finite(){V::Double(*n)}else{script_error(6,"invalid floating point literal")},
        Expr::Text(s)=>V::Str(s.clone()),
        Expr::Bool(b)=>V::Bool(*b),
        Expr::Var(n)=>values.get(n).map(|v|v.0.clone()).unwrap_or_else(||script_error(13,format!("not a constant: {n}"))),
        Expr::Unary(op,a)=>unary(op,eval(a,values,currency)),
        Expr::Binary(op,a,b)=>{
            let a=eval(a,values,currency);let b=eval(b,values,currency);
            if currency&&matches!(op.as_str(),"+"|"-"|"*"|"/"){currency_binary(op,a,b)}else{binary(op,a,b)}
        }
        _=>script_error(13,"constant initializer requires scalar literals, earlier constants or operators"),
    }
}
pub(super) fn evaluate(e:&Expr,ty:Option<Ty>,values:&HashMap<String,Value>)->Result<Value,String>{
    catch_script(||{
        let v=eval(e,values,ty==Some(Ty::Currency));
        Value(match ty{Some(t)=>assign_value(target(t),v),None=>v})
    }).map_err(|e|crate::debug::diagnostic(format!("constant initializer: {}",e.description)))
}

pub(super) fn array_bounds(bounds:&[(Expr,Expr)],values:&HashMap<String,Value>)->Result<String,String>{
    array_bounds_with_size(bounds,values).map(|(code,_)|code)
}
pub(super) fn array_bounds_with_size(bounds:&[(Expr,Expr)],values:&HashMap<String,Value>)->Result<(String,usize),String>{
    if bounds.is_empty(){return Ok(("vec![]".into(),0));}
    catch_script(||{
        let evaluated=bounds.iter().map(|(low,high)|(eval(low,values,false),eval(high,values,false))).collect();
        let (dimensions,total)=array_dimensions(evaluated);
        let code=dimensions.iter().map(|(low,high)|format!("(V::Integer({low}),V::Integer({high}))")).collect::<Vec<_>>().join(",");
        (format!("vec![{code}]"),total)
    }).map_err(|e|crate::debug::diagnostic(format!("persistent array bounds: {}",e.description)))
}
