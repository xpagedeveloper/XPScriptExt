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
    Builtin { name: "Len", min: 1, max: 1, parameters: "text", returns: "Integer", description: "Count UTF-16 code units in scalar text.", section: "string", conversion: None },
    Builtin { name: "LenB", min: 1, max: 1, parameters: "text", returns: "Integer", description: "Count bytes in the program charset in scalar text.", section: "string", conversion: None },
    Builtin { name: "LenBP", min: 1, max: 1, parameters: "value", returns: "Integer", description: "Return the byte length of text or the storage width of a scalar.", section: "string", conversion: None },
    Builtin { name: "LenC", min: 1, max: 1, parameters: "stringExpr", returns: "Integer", description: "Return the number of character columns in text.", section: "string", conversion: None },
    Builtin { name: "Left", min: 2, max: 2, parameters: "text, count", returns: "String", description: "Return leading text.", section: "string", conversion: None },
    Builtin { name: "Right", min: 2, max: 2, parameters: "text, count", returns: "String", description: "Return trailing text.", section: "string", conversion: None },
    Builtin { name: "Mid", min: 2, max: 3, parameters: "text, start [, count]", returns: "String", description: "Return text from a one-based position.", section: "string", conversion: None },
    Builtin { name: "LCase", min: 1, max: 1, parameters: "text", returns: "String", description: "Convert text to lowercase.", section: "string", conversion: None },
    Builtin { name: "UCase", min: 1, max: 1, parameters: "text", returns: "String", description: "Convert text to uppercase.", section: "string", conversion: None },
    Builtin { name: "LTrim", min: 1, max: 1, parameters: "text", returns: "String", description: "Remove leading whitespace.", section: "string", conversion: None },
    Builtin { name: "RTrim", min: 1, max: 1, parameters: "text", returns: "String", description: "Remove trailing whitespace.", section: "string", conversion: None },
    Builtin { name: "Trim", min: 1, max: 1, parameters: "text", returns: "String", description: "Remove surrounding whitespace.", section: "string", conversion: None },
    Builtin { name: "FullTrim", min: 1, max: 1, parameters: "text", returns: "String", description: "Collapse spaces, tabs and newlines in scalar text.", section: "string", conversion: None },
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
    Builtin { name: "Asc", min: 1, max: 1, parameters: "text", returns: "Integer", description: "Return first UTF-16 code unit or zero for empty text.", section: "string", conversion: None },
    Builtin { name: "Chr", min: 1, max: 1, parameters: "code", returns: "String", description: "Convert a UTF-16 code unit to text.", section: "string", conversion: None },
    Builtin { name: "UChr", min: 1, max: 1, parameters: "codePoint", returns: "String", description: "Convert a Unicode scalar to text.", section: "string", conversion: None },
    Builtin { name: "Uni", min: 1, max: 1, parameters: "text", returns: "Integer", description: "Return first Unicode scalar or zero.", section: "string", conversion: None },
    Builtin { name: "String", min: 2, max: 2, parameters: "count, character", returns: "String", description: "Repeat the first character or integer character code.", section: "string", conversion: None },
    Builtin { name: "UString", min: 2, max: 2, parameters: "count, character", returns: "String", description: "Repeat the first Unicode scalar or integer Unicode code point.", section: "string", conversion: None },
    Builtin { name: "Replace", min: 3, max: 6, parameters: "text, find, replacement [, start [, count [, compare]]]", returns: "String", description: "Replace matching scalar text, retaining the prefix.", section: "string", conversion: None },
    Builtin { name: "InStr", min: 2, max: 4, parameters: "[start,] text, find [, compare]", returns: "Integer", description: "Return a one-based match position or zero.", section: "string", conversion: None },
    Builtin { name: "StrCompare", min: 2, max: 3, parameters: "left, right [, compare]", returns: "Integer", description: "Compare two strings; return -1, 0 or 1.", section: "string", conversion: None },
    Builtin { name: "StrComp", min: 2, max: 3, parameters: "left, right [, compare]", returns: "Integer", description: "Alias for scalar string comparison.", section: "string", conversion: None },
    Builtin { name: "StrToken", min: 3, max: 4, parameters: "text, delimiter, index [, compMethod]", returns: "String", description: "Return a one-based token, preserving empty tokens.", section: "string", conversion: None },
    Builtin { name: "StrLeft", min: 2, max: 4, parameters: "text, delimiter [, compMethod [, occurrences]]", returns: "String", description: "Return text before the first delimiter.", section: "string", conversion: None },
    Builtin { name: "StrLeftBack", min: 2, max: 4, parameters: "text, delimiter [, compMethod [, occurrences]]", returns: "String", description: "Return text before the last delimiter.", section: "string", conversion: None },
    Builtin { name: "StrRight", min: 2, max: 4, parameters: "text, delimiter [, compMethod [, occurrences]]", returns: "String", description: "Return text after the first delimiter.", section: "string", conversion: None },
    Builtin { name: "StrRightBack", min: 2, max: 4, parameters: "text, delimiter [, compMethod [, occurrences]]", returns: "String", description: "Return text after the last delimiter.", section: "string", conversion: None },
    Builtin { name: "Val", min: 1, max: 1, parameters: "text", returns: "Double", description: "Parse a leading decimal number or return zero.", section: "numeric", conversion: None },
    Builtin { name: "Str", min: 1, max: 1, parameters: "value", returns: "String", description: "Format numeric values with a leading space for nonnegative values.", section: "numeric", conversion: None },
    Builtin { name: "Hex", min: 1, max: 1, parameters: "number", returns: "String", description: "Return uppercase hexadecimal text.", section: "numeric", conversion: None },
    Builtin { name: "Bin", min: 1, max: 1, parameters: "number", returns: "String", description: "Return binary text.", section: "numeric", conversion: None },
    Builtin { name: "Oct", min: 1, max: 1, parameters: "number", returns: "String", description: "Return octal text.", section: "numeric", conversion: None },
    Builtin { name: "Round", min: 1, max: 2, parameters: "number [, digits]", returns: "Double", description: "Round to nearest, ties to even, with 0 to 15 digits.", section: "numeric", conversion: None },
    Builtin { name: "LeftC", min: 2, max: 2, parameters: "text, count", returns: "String", description: "Return leading logical character columns.", section: "string", conversion: None },
    Builtin { name: "LeftB", min: 2, max: 2, parameters: "text, count", returns: "String", description: "Return leading bytes in the program charset decoded as text.", section: "string", conversion: None },
    Builtin { name: "LeftBP", min: 2, max: 2, parameters: "text, count", returns: "String", description: "Return leading complete characters within a byte count in the program charset.", section: "string", conversion: None },
    Builtin { name: "RightB", min: 2, max: 2, parameters: "text, count", returns: "String", description: "Return trailing bytes in the program charset decoded as text.", section: "string", conversion: None },
    Builtin { name: "RightBP", min: 2, max: 2, parameters: "text, count", returns: "String", description: "Return trailing complete characters within a byte count in the program charset.", section: "string", conversion: None },
    Builtin { name: "RightC", min: 2, max: 2, parameters: "text, count", returns: "String", description: "Return trailing logical character columns.", section: "string", conversion: None },
    Builtin { name: "MidB", min: 2, max: 3, parameters: "text, start [, count]", returns: "String", description: "Return text from a one-based byte offset in the program charset.", section: "string", conversion: None },
    Builtin { name: "MidBP", min: 2, max: 3, parameters: "text, start [, count]", returns: "String", description: "Return complete characters from a one-based byte offset within an optional byte count in the program charset.", section: "string", conversion: None },
    Builtin { name: "MidC", min: 2, max: 3, parameters: "text, start [, count]", returns: "String", description: "Return logical character columns from a one-based column offset.", section: "string", conversion: None },
    Builtin { name: "InStrB", min: 2, max: 3, parameters: "[start,] text, find", returns: "Integer", description: "Return a one-based byte match position in the program charset or zero.", section: "string", conversion: None },
    Builtin { name: "InStrBP", min: 2, max: 3, parameters: "[start,] text, find", returns: "Integer", description: "Return a one-based byte match position in the program charset, starting at a character position.", section: "string", conversion: None },
    Builtin { name: "InStrC", min: 3, max: 3, parameters: "start, text, find", returns: "Integer", description: "Return a one-based Unicode character match position from a one-based start.", section: "string", conversion: None },
    Builtin { name: "StrConv", min: 2, max: 2, parameters: "text, conversion", returns: "String", description: "Convert text to upper, lower or proper case.", section: "string", conversion: None },
    Builtin { name: "LSet", min: 2, max: 2, parameters: "text, width", returns: "String", description: "Pad or truncate text on the right to a UTF-16 width.", section: "string", conversion: None },
    Builtin { name: "RSet", min: 2, max: 2, parameters: "text, width", returns: "String", description: "Pad or truncate text on the left to a UTF-16 width.", section: "string", conversion: None },
    Builtin { name: "TypeName", min: 1, max: 1, parameters: "value", returns: "String", description: "Return the uppercase XPscript runtime type name.", section: "conversion", conversion: None },
    Builtin { name: "DataType", min: 1, max: 1, parameters: "value", returns: "Integer", description: "Return the XPscript runtime type code.", section: "conversion", conversion: None },
    Builtin { name: "IsNumeric", min: 1, max: 1, parameters: "value", returns: "Boolean", description: "Test whether a scalar is numeric or contains numeric text.", section: "conversion", conversion: None },
    Builtin { name: "IsObject", min: 1, max: 1, parameters: "value", returns: "Boolean", description: "Test whether a value is an object.", section: "conversion", conversion: None },
    Builtin { name: "IsScalar", min: 1, max: 1, parameters: "value", returns: "Boolean", description: "Test whether a value is a scalar.", section: "conversion", conversion: None },
    Builtin { name: "Rnd", min: 0, max: 1, parameters: "[number]", returns: "Double", description: "Return a non-cryptographic pseudorandom number from zero inclusive to one exclusive.", section: "numeric", conversion: None },
    Builtin { name: "Randomize", min: 0, max: 1, parameters: "[seed]", returns: "Void", description: "Reseed the non-cryptographic pseudorandom number generator.", section: "numeric", conversion: None },
    Builtin { name: "Base64Encode", min: 1, max: 2, parameters: "text [, charset]", returns: "String", description: "Encode text as standard padded Base64.", section: "encoding", conversion: None },
    Builtin { name: "Base64Decode", min: 1, max: 2, parameters: "text [, charset]", returns: "String", description: "Decode standard Base64 to text.", section: "encoding", conversion: None },
    Builtin { name: "ToBase64", min: 1, max: 2, parameters: "text [, charset]", returns: "String", description: "Alias for Base64Encode.", section: "encoding", conversion: None },
    Builtin { name: "FromBase64", min: 1, max: 2, parameters: "text [, charset]", returns: "String", description: "Alias for Base64Decode.", section: "encoding", conversion: None },
    Builtin { name: "UrlEncode", min: 1, max: 1, parameters: "text", returns: "String", description: "Percent-encode UTF-8 text.", section: "encoding", conversion: None },
    Builtin { name: "UrlDecode", min: 1, max: 1, parameters: "text", returns: "String", description: "Decode percent-encoded UTF-8 and plus signs.", section: "encoding", conversion: None },
    Builtin { name: "CVar", min: 1, max: 1, parameters: "value", returns: "Variant", description: "Preserve the runtime value and its type in a Variant.", section: "conversion", conversion: Some(Ty::Variant) },
    Builtin { name: "IsNull", min: 1, max: 1, parameters: "value", returns: "Boolean", description: "Test for the explicit Null value.", section: "conversion", conversion: None },
    Builtin { name: "IsEmpty", min: 1, max: 1, parameters: "value", returns: "Boolean", description: "Test for an uninitialized or explicit Empty Variant.", section: "conversion", conversion: None },
    Builtin { name: "IsUnknown", min: 1, max: 1, parameters: "value", returns: "Boolean", description: "XPscript alias for IsEmpty.", section: "conversion", conversion: None },
    Builtin { name: "CCur", min: 1, max: 1, parameters: "value", returns: "Currency", description: "Convert a scalar to checked decimal Currency.", section: "conversion", conversion: Some(Ty::Currency) },
    Builtin { name: "CDate", min: 1, max: 1, parameters: "value", returns: "Date", description: "Convert a value to Date, including an OLE Automation serial.", section: "conversion", conversion: Some(Ty::Date) },
    Builtin { name: "CDat", min: 1, max: 1, parameters: "value", returns: "Date", description: "Alias for CDate.", section: "conversion", conversion: Some(Ty::Date) },
    Builtin { name: "CVDate", min: 1, max: 1, parameters: "value", returns: "Date", description: "XPscript alias for CDate.", section: "conversion", conversion: Some(Ty::Date) },
    Builtin { name: "IsDefined", min: 1, max: 1, parameters: "name", returns: "Boolean", description: "Test whether a name is a defined product or platform constant.", section: "conversion", conversion: None },
    Builtin { name: "IsDate", min: 1, max: 1, parameters: "value", returns: "Boolean", description: "Test for a Date or valid supported ISO date/time text.", section: "conversion", conversion: None },
    Builtin { name: "Now", min: 0, max: 0, parameters: "", returns: "Date", description: "Return current host-local date and time.", section: "date", conversion: None },
    Builtin { name: "Today", min: 0, max: 0, parameters: "", returns: "Date", description: "Return current host-local date at midnight.", section: "date", conversion: None },
    Builtin { name: "Date", min: 0, max: 0, parameters: "", returns: "Date", description: "Alias for Today.", section: "date", conversion: None },
    Builtin { name: "Time", min: 0, max: 0, parameters: "", returns: "Date", description: "Return host-local time on the OLE Automation epoch.", section: "date", conversion: None },
    Builtin { name: "DateNumber", min: 3, max: 3, parameters: "year, month, day", returns: "Date", description: "Construct a date with normalized month and day offsets.", section: "date", conversion: None },
    Builtin { name: "TimeNumber", min: 3, max: 3, parameters: "hour, minute, second", returns: "Date", description: "Construct a time with normalized offsets from the OLE epoch.", section: "date", conversion: None },
    Builtin { name: "DateValue", min: 1, max: 1, parameters: "value", returns: "Date", description: "Return the date component at midnight.", section: "date", conversion: None },
    Builtin { name: "TimeValue", min: 1, max: 1, parameters: "value", returns: "Date", description: "Return the time component on the OLE epoch.", section: "date", conversion: None },
    Builtin { name: "Year", min: 1, max: 1, parameters: "value", returns: "Integer", description: "Return the year component of a Date.", section: "date", conversion: None },
    Builtin { name: "Month", min: 1, max: 1, parameters: "value", returns: "Integer", description: "Return the month component of a Date.", section: "date", conversion: None },
    Builtin { name: "Day", min: 1, max: 1, parameters: "value", returns: "Integer", description: "Return the day component of a Date.", section: "date", conversion: None },
    Builtin { name: "Hour", min: 1, max: 1, parameters: "value", returns: "Integer", description: "Return the hour component of a Date.", section: "date", conversion: None },
    Builtin { name: "Minute", min: 1, max: 1, parameters: "value", returns: "Integer", description: "Return the minute component of a Date.", section: "date", conversion: None },
    Builtin { name: "Second", min: 1, max: 1, parameters: "value", returns: "Integer", description: "Return the second component of a Date.", section: "date", conversion: None },
    Builtin { name: "Week", min: 1, max: 1, parameters: "date", returns: "Integer", description: "Return the ISO 8601 week number (1 through 53).", section: "date", conversion: None },
    Builtin { name: "WeekOfYear", min: 1, max: 1, parameters: "date", returns: "Integer", description: "Alias for Week; return the ISO 8601 week number.", section: "date", conversion: None },
    Builtin { name: "Weekday", min: 1, max: 2, parameters: "date [, firstDayOfWeek]", returns: "Integer", description: "Return the weekday number; first day defaults to Sunday (1).", section: "date", conversion: None },
    Builtin { name: "WeekdayName", min: 1, max: 3, parameters: "weekday [, abbreviate [, firstDayOfWeek]]", returns: "String", description: "Return the English weekday name.", section: "date", conversion: None },
    Builtin { name: "MonthName", min: 1, max: 2, parameters: "month [, abbreviate]", returns: "String", description: "Return the English month name.", section: "date", conversion: None },
    Builtin { name: "DateAdd", min: 3, max: 3, parameters: "interval, number, date", returns: "Date", description: "Add calendar or elapsed time units to a date.", section: "date", conversion: None },
    Builtin { name: "DateDiff", min: 3, max: 3, parameters: "interval, first, second", returns: "Long", description: "Return the signed difference in the specified date interval.", section: "date", conversion: None },
    Builtin { name: "DatePart", min: 2, max: 2, parameters: "interval, date", returns: "Integer", description: "Return a calendar component; ww uses Sunday/FirstDay.", section: "date", conversion: None },
    Builtin { name: "Timer", min: 0, max: 0, parameters: "", returns: "Double", description: "Return local seconds since midnight.", section: "date", conversion: None },
    Builtin { name: "Err", min: 0, max: 0, parameters: "", returns: "Integer", description: "Return the last captured script error number, or zero.", section: "error", conversion: None },
    Builtin { name: "Erl", min: 0, max: 0, parameters: "", returns: "Integer", description: "Return the physical source line of the last captured error, or zero.", section: "error", conversion: None },
    Builtin { name: "Error", min: 0, max: 1, parameters: "[number]", returns: "String", description: "Return the current error description or look up a numbered default message.", section: "error", conversion: None },
    Builtin { name: "Error$", min: 0, max: 1, parameters: "[number]", returns: "String", description: "Alias for Error; return the current or numbered error description.", section: "error", conversion: None },
    Builtin { name: "ErrFunc", min: 0, max: 0, parameters: "", returns: "String", description: "Return the original failing Function or Sub name, or an empty string.", section: "error", conversion: None },
    Builtin { name: "ErrFile", min: 0, max: 0, parameters: "", returns: "String", description: "Return the original failing source file name, or an empty string.", section: "error", conversion: None },
    Builtin { name: "LBound", min: 1, max: 2, parameters: "array [, dimension]", returns: "Integer", description: "Return the lower bound of an allocated array dimension.", section: "array", conversion: None },
    Builtin { name: "UBound", min: 1, max: 2, parameters: "array [, dimension]", returns: "Integer", description: "Return the upper bound of an allocated array dimension.", section: "array", conversion: None },
    Builtin { name: "IsArray", min: 1, max: 1, parameters: "value", returns: "Boolean", description: "Test whether a value contains an array.", section: "array", conversion: None },
    Builtin { name: "IsList", min: 1, max: 1, parameters: "value", returns: "Boolean", description: "Test whether a value is a list.", section: "conversion", conversion: None },
    Builtin { name: "IsElement", min: 1, max: 1, parameters: "list(tag)", returns: "Boolean", description: "Test whether a list contains a tag without reading its value.", section: "list", conversion: None },
    Builtin { name: "ListTag", min: 1, max: 1, parameters: "item", returns: "String", description: "Return the string tag of an active list ForAll alias.", section: "list", conversion: None },
    Builtin { name: "ListCount", min: 1, max: 1, parameters: "list", returns: "Long", description: "Return the number of entries in a list.", section: "list", conversion: None },
    Builtin { name: "Split", min: 1, max: 4, parameters: "text [, delimiter [, count [, compare]]]", returns: "String array", description: "Split text into an allocated string array.", section: "array", conversion: None },
    Builtin { name: "Join", min: 1, max: 2, parameters: "values [, delimiter]", returns: "String", description: "Join array elements using a delimiter.", section: "array", conversion: None },
    Builtin { name: "Implode", min: 1, max: 2, parameters: "values [, delimiter]", returns: "String", description: "Alias for Join; join array elements using a delimiter.", section: "array", conversion: None },
    Builtin { name: "Array", min: 0, max: 32768, parameters: "value1, value2, ...", returns: "Variant", description: "Create an allocated Variant array from values.", section: "array", conversion: None },
    Builtin { name: "ArrayAppend", min: 2, max: 2, parameters: "array, value", returns: "Variant", description: "Return a Variant array with appended values.", section: "array", conversion: None },
    Builtin { name: "ArrayGetIndex", min: 2, max: 3, parameters: "array, value [, compare]", returns: "Variant", description: "Return the first matching array index or Null.", section: "array", conversion: None },
    Builtin { name: "ArrayReplace", min: 3, max: 3, parameters: "source, compare, replacement", returns: "Variant", description: "Return an array with matching elements replaced.", section: "array", conversion: None },
    Builtin { name: "ArrayUnique", min: 1, max: 2, parameters: "array [, compare]", returns: "Variant", description: "Return distinct array elements in their original order.", section: "array", conversion: None },
    Builtin { name: "ArraySlice", min: 1, max: 3, parameters: "array [, start [, end]]", returns: "Variant", description: "Return a zero-based array containing the selected range.", section: "array", conversion: None },
    Builtin { name: "ArraySplice", min: 2, max: 32768, parameters: "array, start [, count [, values...]]", returns: "Variant", description: "Modify an array and return the removed elements.", section: "array", conversion: None },
    Builtin { name: "ArraySort", min: 1, max: 1, parameters: "array", returns: "Variant", description: "Return an ascending sorted copy of a typed array.", section: "array", conversion: None },
];
pub fn find(name: &str) -> Option<&'static Builtin> {
    BUILTINS.iter().find(|b| b.name.eq_ignore_ascii_case(name))
}
// Metadata is restricted to printable ASCII strings in this catalog.
fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t"))
}
pub const INCLUDE_DIRECTIVE:&str="Include";
pub const INCLUDE_SYNTAX:&str="Include \"file.xps\"";
pub const INCLUDE_DESCRIPTION:&str="Include a source file at compile time, relative to the declaring file or by absolute path.";
pub const CHARSET_DIRECTIVE: &str = "Option Charset";
pub const CHARSET_SYNTAX: &str = "Option Charset \"charset\"";
pub const CHARSET_DESCRIPTION: &str = "Select the program text charset; default UTF-8.";
pub fn documentation_path(name:&str)->String {
    let slug=if name.eq_ignore_ascii_case("Error$"){"error-dollar".to_owned()}else{name.to_ascii_lowercase()};
    format!("docs/functions/{slug}.md")
}
pub const SELECT_SYMBOLS:&[(&str,&str,&str,&str,usize)]=&[
    ("Select Case","Select Case expression","expression","Evaluate a selector once and execute the first matching Case arm.",1),
    ("Case","Case conditionList","conditionList","Match a value, inclusive range, relational condition or comma-separated conditions.",1),
    ("Case Else","Case Else","","Execute when no earlier Case matches.",0),
    ("End Select","End Select","","Terminate a Select Case block.",0),
];
pub const ARRAY_SYMBOLS:&[(&str,&str,&str,&str,usize,&str)]=&[
    ("ForAll","ForAll item In collection","item, collection","Iterate one-dimensional array values or list elements using a block-local alias.",2,"keyword"),
    ("End ForAll","End ForAll","","Terminate a ForAll loop.",0,"keyword"),
    ("Exit ForAll","Exit ForAll","","Exit the nearest enclosing ForAll loop.",0,"keyword"),
    ("Dim","Dim name(bounds) As type","declaration","Declare a local or module scalar, Type value or array with up to eight dimensions; locals may shadow module symbols.",1,"keyword"),
    ("ReDim","ReDim name(bounds) [As type]","declaration","Allocate or resize a declared array.",1,"keyword"),
    ("ReDim Preserve","ReDim Preserve name(bounds)","declaration","Resize the final upper bound while retaining existing elements.",1,"keyword"),
    ("Erase","Erase array or list[(tag)]","collection","Reset fixed-array elements, deallocate a dynamic array, clear a list or remove a list tag.",1,"keyword"),
    ("Option Base","Option Base 0 or 1","base","Set the implicit array lower bound to 0 or 1.",1,"directive"),
];
pub fn json(search: &str) -> String {
    let mut rows = BUILTINS.iter().filter(|b| b.name.to_ascii_lowercase().contains(&search.to_ascii_lowercase())).map(|b| {
        let syntax = if b.returns == "Void" { format!("{} {}", b.name, b.parameters) } else { format!("{}({})", b.name, b.parameters) };
        let kind = if b.returns == "Void" { "keyword" } else { "function" };
        format!(r#"{{"name":{},"qualifiedName":{},"kind":{},"syntax":{},"parameters":{},"description":{},"returnType":{},"writable":false,"source":"src/builtins.rs","section":{},"minArgs":{},"maxArgs":{},"status":"initial","documentation":{}}}"#,
            quote(b.name), quote(b.name), quote(kind), quote(&syntax), quote(b.parameters), quote(b.description), quote(b.returns), quote(b.section), b.min, b.max, quote(&documentation_path(b.name)))
    }).collect::<Vec<_>>();
    if CHARSET_DIRECTIVE.to_ascii_lowercase().contains(&search.to_ascii_lowercase()) {
        rows.push(format!(r#"{{"name":{},"qualifiedName":{},"kind":"directive","syntax":{},"parameters":"charset","description":{},"returnType":"Void","writable":false,"source":"src/parser.rs","section":"encoding","minArgs":1,"maxArgs":1,"status":"initial","documentation":"docs/text-encoding.md"}}"#,
            quote(CHARSET_DIRECTIVE),quote(CHARSET_DIRECTIVE),quote(CHARSET_SYNTAX),quote(CHARSET_DESCRIPTION)));
    }
    if INCLUDE_DIRECTIVE.to_ascii_lowercase().contains(&search.to_ascii_lowercase()) {
        rows.push(format!(r#"{{"name":{},"qualifiedName":{},"kind":"directive","syntax":{},"parameters":"path","description":{},"returnType":"Void","writable":false,"source":"src/source.rs","section":"source","minArgs":1,"maxArgs":1,"status":"initial","documentation":"docs/source-includes.md"}}"#,quote(INCLUDE_DIRECTIVE),quote(INCLUDE_DIRECTIVE),quote(INCLUDE_SYNTAX),quote(INCLUDE_DESCRIPTION)));
    }
    for &(name,syntax,parameters,description,arity) in SELECT_SYMBOLS {
        if name.to_ascii_lowercase().contains(&search.to_ascii_lowercase()){
            rows.push(format!(r#"{{"name":{},"qualifiedName":{},"kind":"keyword","syntax":{},"parameters":{},"description":{},"returnType":"Void","writable":false,"source":"src/parser.rs","section":"control-flow","minArgs":{},"maxArgs":{},"status":"initial","documentation":"docs/select-case.md"}}"#,quote(name),quote(name),quote(syntax),quote(parameters),quote(description),arity,arity));
        }
    }
    for &(name,syntax,parameters,description,arity,kind) in ARRAY_SYMBOLS {
        if name.to_ascii_lowercase().contains(&search.to_ascii_lowercase()){
            rows.push(format!(r#"{{"name":{},"qualifiedName":{},"kind":{},"syntax":{},"parameters":{},"description":{},"returnType":"Void","writable":false,"source":"src/parser.rs","section":"array","minArgs":{},"maxArgs":{},"status":"initial","documentation":"docs/arrays.md"}}"#,quote(name),quote(name),quote(kind),quote(syntax),quote(parameters),quote(description),arity,arity));
        }
    }
    if "const".contains(&search.to_ascii_lowercase()) {
        rows.push(r#"{"name":"Const","qualifiedName":"Const","kind":"keyword","syntax":"Const name [As type] = expression","parameters":"declaration","description":"Declare an immutable module or procedure-local scalar constant; local declarations may shadow module symbols.","returnType":"Void","writable":false,"source":"src/parser.rs","section":"language","minArgs":1,"maxArgs":1,"status":"initial","documentation":"docs/constants.md"}"#.into());
    }
    if "static".contains(&search.to_ascii_lowercase()) {
        rows.push(r#"{"name":"Static","qualifiedName":"Static","kind":"keyword","syntax":"Static name[(bounds) or List] As type","parameters":"declaration","description":"Declare a procedure-scoped persistent scalar, array or list that may shadow module symbols; fixed array bounds may use earlier constants.","returnType":"Void","writable":false,"source":"src/parser.rs","section":"language","minArgs":1,"maxArgs":1,"status":"initial","documentation":"docs/static-variables.md"}"#.into());
    }
    if "static sub".contains(&search.to_ascii_lowercase()) {
        rows.push(r#"{"name":"Static Sub","qualifiedName":"Static Sub","kind":"keyword","syntax":"Static Sub name(parameters)","parameters":"declaration","description":"Retain procedure-local Dim variables between calls, including nested declarations.","returnType":"Void","writable":false,"source":"src/parser.rs","section":"language","minArgs":1,"maxArgs":1,"status":"initial","documentation":"docs/static-variables.md"}"#.into());
    }
    if "static function".contains(&search.to_ascii_lowercase()) {
        rows.push(r#"{"name":"Static Function","qualifiedName":"Static Function","kind":"keyword","syntax":"Static Function name(parameters) As type","parameters":"declaration","description":"Retain procedure-local Dim variables between calls, including nested declarations.","returnType":"Void","writable":false,"source":"src/parser.rs","section":"language","minArgs":1,"maxArgs":1,"status":"initial","documentation":"docs/static-variables.md"}"#.into());
    }
    if "public".contains(&search.to_ascii_lowercase()) {
        rows.push(r#"{"name":"Public","qualifiedName":"Public","kind":"keyword","syntax":"Public name[(bounds) or List] As type","parameters":"declaration","description":"Declare a public module-level scalar, array or list in the single-module native program.","returnType":"Void","writable":false,"source":"src/parser.rs","section":"language","minArgs":1,"maxArgs":1,"status":"initial","documentation":"docs/module-state.md"}"#.into());
    }
    if "private".contains(&search.to_ascii_lowercase()) {
        rows.push(r#"{"name":"Private","qualifiedName":"Private","kind":"keyword","syntax":"Private name[(bounds) or List] As type","parameters":"declaration","description":"Declare a private module-level scalar, array or list in the single-module native program.","returnType":"Void","writable":false,"source":"src/parser.rs","section":"language","minArgs":1,"maxArgs":1,"status":"initial","documentation":"docs/module-state.md"}"#.into());
    }
    if "dim list".contains(&search.to_ascii_lowercase()) {
        rows.push(r#"{"name":"Dim List","qualifiedName":"Dim List","kind":"keyword","syntax":"Dim name List As type","parameters":"declaration","description":"Declare a typed list with string tags and scalar or Type values at procedure or module scope; local Dim lists in static procedures persist between calls.","returnType":"Void","writable":false,"source":"src/parser.rs","section":"language","minArgs":1,"maxArgs":1,"status":"initial","documentation":"docs/lists.md"}"#.into());
    }
    if "byval".contains(&search.to_ascii_lowercase()) {
        rows.push(r#"{"name":"ByVal","qualifiedName":"ByVal","kind":"keyword","syntax":"ByVal(expression)","parameters":"expression","description":"Copy a procedure argument once, overriding default ByRef; explicit ByVal parameters use the same copy semantics.","returnType":"Void","writable":false,"source":"src/codegen.rs","section":"language","minArgs":1,"maxArgs":1,"status":"initial","documentation":"docs/parameter-copy.md"}"#.into());
    }
    if "type".contains(&search.to_ascii_lowercase()) {
        rows.push(r#"{"name":"Type","qualifiedName":"Type","kind":"keyword","syntax":"[Public|Private] Type name ... End Type","parameters":"declaration","description":"Declare a named value type with scalar, nested Type or scalar array fields, default initialization and independent recursive assignment copies.","returnType":"Void","writable":false,"source":"src/parser.rs","section":"language","minArgs":1,"maxArgs":1,"status":"initial","documentation":"docs/types.md"}"#.into());
    }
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
