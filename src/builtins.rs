use crate::ast::Ty;
pub struct Builtin {
    pub name: &'static str,
    pub min: usize,
    pub max: usize,
    pub parameters: &'static str,
    pub returns: &'static str,
    pub description: &'static str,
    pub section: &'static str,
    pub conversion: Option<Ty>,
}
pub const BUILTINS: &[Builtin] = &[
    Builtin { name: "CBool", min: 1, max: 1, parameters: "value", returns: "Boolean", description: "Convert a scalar to Boolean.", section: "conversion", conversion: Some(Ty::Boolean) },
    Builtin { name: "CByte", min: 1, max: 1, parameters: "value", returns: "Byte", description: "Convert a scalar to Byte.", section: "conversion", conversion: Some(Ty::Byte) },
    Builtin { name: "CDbl", min: 1, max: 1, parameters: "value", returns: "Double", description: "Convert a scalar to Double.", section: "conversion", conversion: Some(Ty::Double) },
    Builtin { name: "CInt", min: 1, max: 1, parameters: "value", returns: "Integer", description: "Convert a scalar to Integer.", section: "conversion", conversion: Some(Ty::Integer) },
    Builtin { name: "CLng", min: 1, max: 1, parameters: "value", returns: "Long", description: "Convert a scalar to Long.", section: "conversion", conversion: Some(Ty::Long) },
    Builtin { name: "CSng", min: 1, max: 1, parameters: "value", returns: "Single", description: "Convert a scalar to Single.", section: "conversion", conversion: Some(Ty::Single) },
    Builtin { name: "CStr", min: 1, max: 1, parameters: "value", returns: "String", description: "Convert a scalar to text.", section: "conversion", conversion: Some(Ty::String) },
    Builtin { name: "Len", min: 1, max: 1, parameters: "text", returns: "Long", description: "Count UTF-16 code units in scalar text.", section: "string", conversion: None },
    Builtin { name: "LenB", min: 1, max: 1, parameters: "text", returns: "Long", description: "Count UTF-8 bytes in scalar text.", section: "string", conversion: None },
    Builtin { name: "Left", min: 2, max: 2, parameters: "text, count", returns: "String", description: "Return leading text.", section: "string", conversion: None },
    Builtin { name: "Right", min: 2, max: 2, parameters: "text, count", returns: "String", description: "Return trailing text.", section: "string", conversion: None },
    Builtin { name: "Mid", min: 2, max: 3, parameters: "text, start [, count]", returns: "String", description: "Return text from a one-based position.", section: "string", conversion: None },
    Builtin { name: "LCase", min: 1, max: 1, parameters: "text", returns: "String", description: "Convert text to lowercase.", section: "string", conversion: None },
    Builtin { name: "UCase", min: 1, max: 1, parameters: "text", returns: "String", description: "Convert text to uppercase.", section: "string", conversion: None },
    Builtin { name: "LTrim", min: 1, max: 1, parameters: "text", returns: "String", description: "Remove leading whitespace.", section: "string", conversion: None },
    Builtin { name: "RTrim", min: 1, max: 1, parameters: "text", returns: "String", description: "Remove trailing whitespace.", section: "string", conversion: None },
    Builtin { name: "Trim", min: 1, max: 1, parameters: "text", returns: "String", description: "Remove surrounding whitespace.", section: "string", conversion: None },
    Builtin { name: "FullTrim", min: 1, max: 1, parameters: "text", returns: "String", description: "Collapse whitespace in scalar text.", section: "string", conversion: None },
    Builtin { name: "Space", min: 1, max: 1, parameters: "count", returns: "String", description: "Return repeated spaces.", section: "string", conversion: None },
    Builtin { name: "StrReverse", min: 1, max: 1, parameters: "text", returns: "String", description: "Reverse text by Unicode scalar.", section: "string", conversion: None },
    Builtin { name: "Abs", min: 1, max: 1, parameters: "number", returns: "Double", description: "Return absolute value.", section: "numeric", conversion: None },
    Builtin { name: "Int", min: 1, max: 1, parameters: "number", returns: "Double", description: "Round down toward negative infinity.", section: "numeric", conversion: None },
    Builtin { name: "Fix", min: 1, max: 1, parameters: "number", returns: "Double", description: "Truncate toward zero.", section: "numeric", conversion: None },
    Builtin { name: "Sgn", min: 1, max: 1, parameters: "number", returns: "Integer", description: "Return negative one, zero or positive one.", section: "numeric", conversion: None },
    Builtin { name: "Sqr", min: 1, max: 1, parameters: "number", returns: "Double", description: "Return square root.", section: "numeric", conversion: None },
    Builtin { name: "Sin", min: 1, max: 1, parameters: "number", returns: "Double", description: "Return sine in radians.", section: "numeric", conversion: None },
    Builtin { name: "Cos", min: 1, max: 1, parameters: "number", returns: "Double", description: "Return cosine in radians.", section: "numeric", conversion: None },
    Builtin { name: "Tan", min: 1, max: 1, parameters: "number", returns: "Double", description: "Return tangent in radians.", section: "numeric", conversion: None },
    Builtin { name: "ATn", min: 1, max: 1, parameters: "number", returns: "Double", description: "Return arctangent in radians.", section: "numeric", conversion: None },
    Builtin { name: "ATn2", min: 2, max: 2, parameters: "y, x", returns: "Double", description: "Return angle from two coordinates.", section: "numeric", conversion: None },
    Builtin { name: "ASin", min: 1, max: 1, parameters: "number", returns: "Double", description: "Return arcsine in radians.", section: "numeric", conversion: None },
    Builtin { name: "ACos", min: 1, max: 1, parameters: "number", returns: "Double", description: "Return arccosine in radians.", section: "numeric", conversion: None },
    Builtin { name: "Exp", min: 1, max: 1, parameters: "number", returns: "Double", description: "Return exponential.", section: "numeric", conversion: None },
    Builtin { name: "Log", min: 1, max: 1, parameters: "number", returns: "Double", description: "Return natural logarithm.", section: "numeric", conversion: None },
    Builtin { name: "Fraction", min: 1, max: 1, parameters: "number", returns: "Double", description: "Return signed fractional part.", section: "numeric", conversion: None },
];
pub fn find(name: &str) -> Option<&'static Builtin> {
    BUILTINS.iter().find(|b| b.name.eq_ignore_ascii_case(name))
}
// Metadata is restricted to printable ASCII strings in this catalog.
fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t"))
}
pub fn json(search: &str) -> String {
    let rows = BUILTINS.iter().filter(|b| b.name.to_ascii_lowercase().contains(&search.to_ascii_lowercase())).map(|b| {
        let syntax = format!("{}({})", b.name, b.parameters);
        format!(r#"{{"name":{},"qualifiedName":{},"kind":"function","syntax":{},"parameters":{},"description":{},"returnType":{},"writable":false,"source":"src/builtins.rs","section":{},"minArgs":{},"maxArgs":{},"status":"initial"}}"#,
            quote(b.name), quote(b.name), quote(&syntax), quote(b.parameters), quote(b.description), quote(b.returns), quote(b.section), b.min, b.max)
    }).collect::<Vec<_>>();
    format!("[{}]", rows.join(","))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn unique_and_valid() {
        let mut names = std::collections::HashSet::new();
        for b in BUILTINS {
            assert!(names.insert(b.name.to_ascii_lowercase()));
            assert!(b.min <= b.max);
            assert!(!b.description.is_empty());
        }
    }
}
