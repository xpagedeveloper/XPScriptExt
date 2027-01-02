# Built-in function reference

Current implemented functions and statements, with complete runnable programs and expected output. Full external reference parity is not implied.

## Conversion

| Member | Syntax | Return type | Description |
| --- | --- | --- | --- |
| [CBool](cbool.md) | `CBool(value)` | Boolean | Convert a scalar to Boolean. |
| [CByte](cbyte.md) | `CByte(value)` | Byte | Convert a scalar to Byte. |
| [CCur](ccur.md) | `CCur(value)` | Currency | Convert a scalar to checked decimal Currency. |
| [CDat](cdat.md) | `CDat(value)` | Date | Alias for CDate. |
| [CDate](cdate.md) | `CDate(value)` | Date | Convert a value to Date, including an OLE Automation serial. |
| [CDbl](cdbl.md) | `CDbl(value)` | Double | Convert a scalar to Double. |
| [CInt](cint.md) | `CInt(value)` | Integer | Convert a scalar to Integer. |
| [CLng](clng.md) | `CLng(value)` | Long | Convert a scalar to Long. |
| [CSng](csng.md) | `CSng(value)` | Single | Convert a scalar to Single. |
| [CStr](cstr.md) | `CStr(value)` | String | Convert a scalar to text. |
| [CVar](cvar.md) | `CVar(value)` | Variant | Preserve the runtime value and its type in a Variant. |
| [CVDate](cvdate.md) | `CVDate(value)` | Date | XPscript alias for CDate. |
| [DataType](datatype.md) | `DataType(value)` | Integer | Return the XPscript runtime type code. |
| [IsDate](isdate.md) | `IsDate(value)` | Boolean | Test for a Date or valid supported ISO date/time text. |
| [IsDefined](isdefined.md) | `IsDefined(name)` | Boolean | Test whether a name is a defined product or platform constant. |
| [IsEmpty](isempty.md) | `IsEmpty(value)` | Boolean | Test for an uninitialized or explicit Empty Variant. |
| [IsNull](isnull.md) | `IsNull(value)` | Boolean | Test for the explicit Null value. |
| [IsNumeric](isnumeric.md) | `IsNumeric(value)` | Boolean | Test whether a scalar is numeric or contains numeric text. |
| [IsObject](isobject.md) | `IsObject(value)` | Boolean | Test whether a value is an object. |
| [IsScalar](isscalar.md) | `IsScalar(value)` | Boolean | Test whether a value is a scalar. |
| [IsUnknown](isunknown.md) | `IsUnknown(value)` | Boolean | XPscript alias for IsEmpty. |
| [TypeName](typename.md) | `TypeName(value)` | String | Return the uppercase XPscript runtime type name. |

## Date

| Member | Syntax | Return type | Description |
| --- | --- | --- | --- |
| [Date](date.md) | `Date()` | Date | Alias for Today. |
| [DateAdd](dateadd.md) | `DateAdd(interval, number, date)` | Date | Add calendar or elapsed time units to a date. |
| [DateDiff](datediff.md) | `DateDiff(interval, first, second)` | Long | Return the signed difference in the specified date interval. |
| [DateNumber](datenumber.md) | `DateNumber(year, month, day)` | Date | Construct a date with normalized month and day offsets. |
| [DatePart](datepart.md) | `DatePart(interval, date)` | Integer | Return a calendar component; ww uses Sunday/FirstDay. |
| [DateValue](datevalue.md) | `DateValue(value)` | Date | Return the date component at midnight. |
| [Day](day.md) | `Day(value)` | Integer | Return the day component of a Date. |
| [Hour](hour.md) | `Hour(value)` | Integer | Return the hour component of a Date. |
| [Minute](minute.md) | `Minute(value)` | Integer | Return the minute component of a Date. |
| [Month](month.md) | `Month(value)` | Integer | Return the month component of a Date. |
| [MonthName](monthname.md) | `MonthName(month [, abbreviate])` | String | Return the English month name. |
| [Now](now.md) | `Now()` | Date | Return current host-local date and time. |
| [Second](second.md) | `Second(value)` | Integer | Return the second component of a Date. |
| [Time](time.md) | `Time()` | Date | Return host-local time on the OLE Automation epoch. |
| [TimeNumber](timenumber.md) | `TimeNumber(hour, minute, second)` | Date | Construct a time with normalized offsets from the OLE epoch. |
| [Timer](timer.md) | `Timer()` | Double | Return local seconds since midnight. |
| [TimeValue](timevalue.md) | `TimeValue(value)` | Date | Return the time component on the OLE epoch. |
| [Today](today.md) | `Today()` | Date | Return current host-local date at midnight. |
| [Week](week.md) | `Week(date)` | Integer | Return the ISO 8601 week number (1 through 53). |
| [Weekday](weekday.md) | `Weekday(date [, firstDayOfWeek])` | Integer | Return the weekday number; first day defaults to Sunday (1). |
| [WeekdayName](weekdayname.md) | `WeekdayName(weekday [, abbreviate [, firstDayOfWeek]])` | String | Return the English weekday name. |
| [WeekOfYear](weekofyear.md) | `WeekOfYear(date)` | Integer | Alias for Week; return the ISO 8601 week number. |
| [Year](year.md) | `Year(value)` | Integer | Return the year component of a Date. |

## Encoding

| Member | Syntax | Return type | Description |
| --- | --- | --- | --- |
| [Base64Decode](base64decode.md) | `Base64Decode(text [, charset])` | String | Decode standard Base64 to text. |
| [Base64Encode](base64encode.md) | `Base64Encode(text [, charset])` | String | Encode text as standard padded Base64. |
| [FromBase64](frombase64.md) | `FromBase64(text [, charset])` | String | Alias for Base64Decode. |
| [ToBase64](tobase64.md) | `ToBase64(text [, charset])` | String | Alias for Base64Encode. |
| [UrlDecode](urldecode.md) | `UrlDecode(text)` | String | Decode percent-encoded UTF-8 and plus signs. |
| [UrlEncode](urlencode.md) | `UrlEncode(text)` | String | Percent-encode UTF-8 text. |

## Error

| Member | Syntax | Return type | Description |
| --- | --- | --- | --- |
| [Erl](erl.md) | `Erl()` | Integer | Return the physical source line of the last captured error, or zero. |
| [Err](err.md) | `Err()` | Integer | Return the last captured script error number, or zero. |
| [ErrFile](errfile.md) | `ErrFile()` | String | Return the original failing source file name, or an empty string. |
| [ErrFunc](errfunc.md) | `ErrFunc()` | String | Return the original failing Function or Sub name, or an empty string. |
| [Error](error.md) | `Error([number])` | String | Return the current error description or look up a numbered default message. |
| [Error$](error-dollar.md) | `Error$([number])` | String | Alias for Error; return the current or numbered error description. |

## Numeric

| Member | Syntax | Return type | Description |
| --- | --- | --- | --- |
| [Abs](abs.md) | `Abs(number)` | Double | Return absolute value. |
| [ACos](acos.md) | `ACos(number)` | Double | Return arccosine in radians. |
| [ASin](asin.md) | `ASin(number)` | Double | Return arcsine in radians. |
| [ATn](atn.md) | `ATn(number)` | Double | Return arctangent in radians. |
| [ATn2](atn2.md) | `ATn2(y, x)` | Double | Return angle from two coordinates. |
| [Bin](bin.md) | `Bin(number)` | String | Return binary text. |
| [Cos](cos.md) | `Cos(number)` | Double | Return cosine in radians. |
| [Exp](exp.md) | `Exp(number)` | Double | Return exponential. |
| [Fix](fix.md) | `Fix(number)` | Double | Truncate toward zero. |
| [Fraction](fraction.md) | `Fraction(number)` | Double | Return signed fractional part. |
| [Hex](hex.md) | `Hex(number)` | String | Return uppercase hexadecimal text. |
| [Int](int.md) | `Int(number)` | Double | Round down toward negative infinity. |
| [Log](log.md) | `Log(number)` | Double | Return natural logarithm. |
| [Oct](oct.md) | `Oct(number)` | String | Return octal text. |
| [Randomize](randomize.md) | `Randomize [seed]` | Void | Reseed the non-cryptographic pseudorandom number generator. |
| [Rnd](rnd.md) | `Rnd([number])` | Double | Return a non-cryptographic pseudorandom number from zero inclusive to one exclusive. |
| [Round](round.md) | `Round(number [, digits])` | Double | Round to nearest, ties to even, with 0 to 15 digits. |
| [Sgn](sgn.md) | `Sgn(number)` | Integer | Return negative one, zero or positive one. |
| [Sin](sin.md) | `Sin(number)` | Double | Return sine in radians. |
| [Sqr](sqr.md) | `Sqr(number)` | Double | Return square root. |
| [Str](str.md) | `Str(value)` | String | Format numeric values with a leading space for nonnegative values. |
| [Tan](tan.md) | `Tan(number)` | Double | Return tangent in radians. |
| [Val](val.md) | `Val(text)` | Double | Parse a leading decimal number or return zero. |

## String

| Member | Syntax | Return type | Description |
| --- | --- | --- | --- |
| [Asc](asc.md) | `Asc(text)` | Integer | Return first UTF-16 code unit or zero for empty text. |
| [Chr](chr.md) | `Chr(code)` | String | Convert a UTF-16 code unit to text. |
| [FullTrim](fulltrim.md) | `FullTrim(text)` | String | Collapse spaces, tabs and newlines in scalar text. |
| [InStr](instr.md) | `InStr([start,] text, find [, compare])` | Integer | Return a one-based match position or zero. |
| [InStrB](instrb.md) | `InStrB([start,] text, find)` | Integer | Return a one-based byte match position in the program charset or zero. |
| [InStrBP](instrbp.md) | `InStrBP([start,] text, find)` | Integer | Search from a character position and return a one-based byte match position in the program charset. |
| [InStrC](instrc.md) | `InStrC(start, text, find)` | Integer | Search from a one-based Unicode character position and return a one-based match position. |
| [LCase](lcase.md) | `LCase(text)` | String | Convert text to lowercase. |
| [Left](left.md) | `Left(text, count)` | String | Return leading text. |
| [LeftC](leftc.md) | `LeftC(text, count)` | String | Return leading logical character columns. |
| [LeftB](leftb.md) | `LeftB(text, count)` | String | Return leading bytes in the program charset decoded as text. |
| [LeftBP](leftbp.md) | `LeftBP(text, count)` | String | Return leading complete characters within a byte count in the program charset. |
| [Len](len.md) | `Len(text)` | Integer | Count UTF-16 code units in scalar text. |
| [LenB](lenb.md) | `LenB(text)` | Integer | Count bytes in the program charset in scalar text. |
| [LenBP](lenbp.md) | `LenBP(value)` | Integer | Return the byte length of text or the storage width of a scalar. |
| [LenC](lenc.md) | `LenC(stringExpr)` | Integer | Return the number of character columns in text. |
| [LSet](lset.md) | `LSet(text, width)` | String | Pad or truncate text on the right to a UTF-16 width. |
| [LTrim](ltrim.md) | `LTrim(text)` | String | Remove leading whitespace. |
| [Mid](mid.md) | `Mid(text, start [, count])` | String | Return text from a one-based position. |
| [MidB](midb.md) | `MidB(text, start [, count])` | String | Return text from a one-based byte offset in the program charset. |
| [MidBP](midbp.md) | `MidBP(text, start [, count])` | String | Return complete characters from a one-based byte offset within an optional byte count in the program charset. |
| [MidC](midc.md) | `MidC(text, start [, count])` | String | Return logical character columns from a one-based column offset. |
| [Replace](replace.md) | `Replace(text, find, replacement [, start [, count [, compare]]])` | String | Replace matching scalar text, retaining the prefix. |
| [Right](right.md) | `Right(text, count)` | String | Return trailing text. |
| [RightB](rightb.md) | `RightB(text, count)` | String | Return trailing bytes in the program charset decoded as text. |
| [RightBP](rightbp.md) | `RightBP(text, count)` | String | Return trailing complete characters within a byte count in the program charset. |
| [RightC](rightc.md) | `RightC(text, count)` | String | Return trailing logical character columns. |
| [RSet](rset.md) | `RSet(text, width)` | String | Pad or truncate text on the left to a UTF-16 width. |
| [RTrim](rtrim.md) | `RTrim(text)` | String | Remove trailing whitespace. |
| [Space](space.md) | `Space(count)` | String | Return repeated spaces. |
| [StrComp](strcomp.md) | `StrComp(left, right [, compare])` | Integer | Alias for scalar string comparison. |
| [StrCompare](strcompare.md) | `StrCompare(left, right [, compare])` | Integer | Compare two strings; return -1, 0 or 1. |
| [StrConv](strconv.md) | `StrConv(text, conversion)` | String | Convert text to upper, lower or proper case. |
| [String](string.md) | `String(count, character)` | String | Repeat the first character or integer character code. |
| [StrLeft](strleft.md) | `StrLeft(text, delimiter)` | String | Return text before the first delimiter. |
| [StrLeftBack](strleftback.md) | `StrLeftBack(text, delimiter)` | String | Return text before the last delimiter. |
| [StrReverse](strreverse.md) | `StrReverse(text)` | String | Reverse text by Unicode scalar. |
| [StrRight](strright.md) | `StrRight(text, delimiter)` | String | Return text after the first delimiter. |
| [StrRightBack](strrightback.md) | `StrRightBack(text, delimiter)` | String | Return text after the last delimiter. |
| [StrToken](strtoken.md) | `StrToken(text, delimiter, index)` | String | Return a one-based token, preserving empty tokens. |
| [Trim](trim.md) | `Trim(text)` | String | Remove surrounding whitespace. |
| [UCase](ucase.md) | `UCase(text)` | String | Convert text to uppercase. |
| [UChr](uchr.md) | `UChr(codePoint)` | String | Convert a Unicode scalar to text. |
| [Uni](uni.md) | `Uni(text)` | Integer | Return first Unicode scalar or zero. |
| [UString](ustring.md) | `UString(count, character)` | String | Repeat the first Unicode scalar or integer Unicode code point. |

[Include](../source-includes.md) | [Option Charset](../text-encoding.md) | [API JSON](../api.json)

[Select Case language reference](../select-case.md)

## Array

| Member | Syntax | Return type | Description |
| --- | --- | --- | --- |
| [LBound](lbound.md) | `LBound(array [, dimension])` | Integer | Return the lower bound of an allocated array dimension. |
| [UBound](ubound.md) | `UBound(array [, dimension])` | Integer | Return the upper bound of an allocated array dimension. |
| [IsArray](isarray.md) | `IsArray(value)` | Boolean | Test whether a value contains an array. |
| [IsList](islist.md) | `IsList(value)` | Boolean | Test whether a value is a list. |
| [IsElement](iselement.md) | `IsElement(list(tag))` | Boolean | Test whether a list contains a tag without reading its value. |
| [ListTag](listtag.md) | `ListTag(item)` | String | Return the string tag of an active list ForAll alias. |
| [ListCount](listcount.md) | `ListCount(list)` | Long | Return the number of entries in a list. |
| [Split](split.md) | `Split(text [, delimiter [, count [, compare]]])` | String array | Split text into an allocated string array. |
| [Join](join.md) | `Join(values [, delimiter])` | String | Join array elements using a delimiter. |
| [Implode](implode.md) | `Implode(values [, delimiter])` | String | Alias for Join; join array elements using a delimiter. |
| [Array](array.md) | `Array(value1, value2, ...)` | Variant | Create an allocated Variant array from values. |
| [ArrayAppend](arrayappend.md) | `ArrayAppend(array, value)` | Variant | Return a Variant array with appended values. |
| [ArrayGetIndex](arraygetindex.md) | `ArrayGetIndex(array, value [, compare])` | Variant | Return the first matching array index or Null. |
| [ArrayReplace](arrayreplace.md) | `ArrayReplace(source, compare, replacement)` | Variant | Return an array with matching elements replaced. |
| [ArrayUnique](arrayunique.md) | `ArrayUnique(array [, compare])` | Variant | Return distinct array elements in their original order. |
| [ArraySlice](arrayslice.md) | `ArraySlice(array [, start [, end]])` | Variant | Return a zero-based array containing the selected range. |
| [ArraySplice](arraysplice.md) | `ArraySplice(array, start [, count [, values...]])` | Variant | Modify an array and return the removed elements. |
| [ArraySort](arraysort.md) | `ArraySort(array)` | Variant | Return an ascending sorted copy of a typed array. |

[Array language reference](../arrays.md)
