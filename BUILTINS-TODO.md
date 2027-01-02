# Built-in functions implementation TODO

XPscript reference commit: `394720a6a7fd7ee3c9be1dba78d051682758306f`. See its `COMPATIBILITY.md`, `docs/language-reference.md`, `docs/commands.md`, `docs/file-io-reference.md`, `docs/hash-functions.md` and `src/XPScript.Compiler/XPScriptRuntimeSource.cs`. XPscript and its editor extension are read-only.

Each entry requires a verified signature, implementation, positive and negative regression tests, and documented deviations. Initial scalar support does not imply full LotusScript parity. XPscript uses 32-bit Integer and 64-bit Long (confirmed in CInt/CLng); retain these widths. Statements and directives remain in the main TODO.

## String and encoding

- [x] `Asc` — initial UTF-16 code-unit result implementation with positive and empty-input tests and docs; supplementary characters return the leading surrogate, while `Uni` returns a Unicode scalar. Full LotusScript parity remains pending.
- [x] `Chr` — UTF-16 code-unit conversion with replacement for isolated surrogates, range-error behavior, and positive/negative tests and docs; full LotusScript parity remains pending.
- [x] `FullTrim` — scalar LotusScript whitespace rules for spaces, tabs and newlines, with positive and Unicode-whitespace boundary tests and docs. LotusScript array overload remains pending.
- [x] `InStr` — one-based UTF-16 search with LotusScript empty-input and start-range rules, and positive/negative tests and docs. HCL pitch-insensitive modes, non-ASCII case folding and Option Compare remain pending.
- [x] `InStrB` — one-based byte start and byte result in the program charset, positive-start and empty-input rules, and regression tests/docs. HCL character-based start and comparison modes remain pending.
- [x] `InStrBP` — initial character-start and byte-result implementation with positive/negative tests and docs. Uses the selected program charset rather than a host platform encoding; full parity remains pending.
- [x] `InStrC` — initial Unicode scalar search with positive/negative tests and docs; HCL column/grapheme parity remains pending.
- [x] `LCase` — locale-independent Unicode lowercase with scalar coercion, empty/Null and array-error regression tests and docs. Intentionally differs from XPscript current-culture lowercase; HCL NULL propagation and full parity remain pending.
- [x] `Left` — UTF-16 code-unit prefix with clamped count, scalar coercion, empty/Null and error regression tests and docs. Split surrogate pairs return U+FFFD; HCL NULL propagation and full parity remain pending.
- [x] `LeftB` — raw byte prefix in the program charset with clamped signed 32-bit count, partial-character U+FFFD replacement, scalar coercion, and positive/negative tests and docs. Intentionally uses the program charset rather than XPscript host/Latin-1 encoding; HCL NULL propagation and full parity remain pending.
- [x] `LeftBP` — initial complete-character byte-prefix behavior with positive/negative UTF-8 and UTF-16 tests and docs. Uses the selected program charset rather than host encoding; full parity remains pending.
- [x] `LeftC` — logical columns are a base character plus following Unicode combining marks (Mn/Mc/Me, variation selectors, emoji modifiers), with clamped count, scalar coercion, Null propagation and positive/negative regression tests and docs. Full UAX #29 grapheme segmentation and exact HCL parity remain pending.
- [x] `Len` — UTF-16 code-unit count of scalar text with supplementary/combining, scalar-coercion, empty/Null and array/Type-error regression tests and docs. Follows XPscript scalar-text semantics; HCL numeric storage size, NULL error and full parity remain pending.
- [x] `LenB` — program-charset byte count of scalar text with empty, multibyte, charset, coercion and error regression tests and docs. Intentionally not HCL internal-Unicode/storage sizing (see `LenBP`) or XPscript host/Latin-1 encoding; HCL NULL propagation and full parity remain pending.
- [x] `LenBP` — scalar and logical Type sizing implemented; targeted native regression tests passed. Reference Type layout parity remains unverified.
- [x] `LenC` — logical columns are a base character plus following Unicode combining marks (Mn/Mc/Me, variation selectors, emoji modifiers), with scalar coercion, Empty 0, Null error 94 and positive/negative regression tests and docs. Full UAX #29 grapheme segmentation and exact HCL parity remain pending.
- [x] `LTrim` — leading Unicode-whitespace removal (space, tab, CR, LF, NBSP and other Unicode whitespace) with positive/negative tests and docs. Owner-approved deviation from HCL spaces-only LTrim, matching XPscript TrimStart; Trim whitespace behavior regression-pinned, its full verification remains pending. HCL NULL propagation and full parity remain pending.
- [x] `Mid` — UTF-16 slice with clamped one-based start and count, scalar coercion, and positive/negative regression tests and docs. Split surrogate pairs return U+FFFD; HCL NULL propagation, the Mid statement and full parity remain pending.
- [x] `MidB` — raw byte slice in the program charset with clamped one-based start/count, partial-character U+FFFD replacement, scalar coercion, and positive/negative tests and docs. Intentionally uses the program charset rather than XPscript host/Latin-1 encoding or HCL internal Unicode; HCL NULL propagation and full parity remain pending.
- [x] `MidBP` — initial complete-character byte-slice implementation with positive/negative UTF-8 and UTF-16LE tests and docs; full reference parity pending.
- [x] `MidC` — initial logical column implementation; targeted regression tests passed; reference parity pending.
- [x] `Replace` — scalar UTF-16 replacement with retained prefix, clamped start, count and compare modes, non-overlapping matches, empty/coercion and positive/negative regression tests and docs. ASCII-only compare 1; HCL array overload, pitch modes, Option Compare, NULL propagation and full parity remain pending.
- [x] `Right` — UTF-16 code-unit suffix with clamped count, scalar coercion, empty/Null and error regression tests and docs. Split surrogate pairs return U+FFFD; HCL NULL propagation and full parity remain pending.
- [x] `RightB` — raw byte suffix in the program charset with clamped signed 32-bit count, partial-character U+FFFD replacement, scalar coercion, and positive/negative tests and docs. Intentionally uses the program charset rather than XPscript host/Latin-1 encoding or HCL internal Unicode; HCL NULL propagation and full parity remain pending.
- [x] `RightBP` — complete-character byte suffix in the program charset with clamped signed 32-bit count, partial leading character omitted (unlike RightB U+FFFD), scalar coercion, and positive/negative UTF-8/UTF-16LE/ISO-8859-1 tests and docs. Intentionally uses the program charset rather than HCL platform charset or XPscript host/Latin-1 encoding; HCL NULL propagation and full parity remain pending.
- [x] `RightC` — initial logical column implementation; targeted regression tests passed; reference parity pending.
- [x] `RTrim` — trailing Unicode-whitespace removal (space, tab, CR, LF, NBSP and other Unicode whitespace) with scalar-coercion, empty/Null and array-error regression tests and docs. Owner-approved deviation from HCL spaces-only RTrim, matching XPscript TrimEnd; HCL NULL propagation and full parity remain pending.
- [x] `Space` — repeated U+0020 with ties-to-even fractional rounding, nonpositive clamping, scalar coercion, 16 MiB allocation cap (error 5) and positive/negative tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Str` — invariant numeric formatting with leading space for nonnegative values, decimal/Long/Currency, numeric-string and scalar coercion, Empty/Null and array-error regression tests and docs. No exponent notation or locale formatting; exact floating-point and full parity remain pending.
- [x] `StrCompare` — ordinal UTF-16 comparison returning -1/0/1, ASCII-only case folding for mode 1, StrComp alias, scalar coercion and positive/negative tests and docs. Intentionally differs from XPscript current-culture and HCL collation; platform mode 2, pitch modes 4/5, Option Compare, NULL propagation and full parity remain pending.
- [x] `StrConv` — modes 1/2/3 and text aliases with locale-independent Unicode casing, proper-case word rules, scalar coercion and positive/negative tests and docs. Other conversion flags, locale casing and HCL NULL propagation remain pending.
- [x] `StrLeft` — literal delimiter search with HCL compMethod 0/1 and occurrences, not-found/empty returns whole text, scalar coercion and positive/negative tests and docs. Pitch modes, Option Compare and HCL NULL propagation remain pending.
- [x] `StrLeftBack` — literal delimiter search from the right with HCL compMethod 0/1 and occurrences counted from the right, not-found/empty returns whole text, scalar coercion and positive/negative tests and docs. Pitch modes, Option Compare and HCL NULL propagation remain pending.
- [x] `StrRight` — literal delimiter search with HCL compMethod 0/1 and occurrences, not-found/empty returns empty text, scalar coercion and positive/negative tests and docs. Pitch modes, Option Compare and HCL NULL propagation remain pending.
- [x] `StrRightBack` — literal delimiter search from the right with HCL compMethod 0/1 and occurrences counted from the right, not-found/empty returns empty text, scalar coercion and positive/negative tests and docs. Pitch modes, Option Compare and HCL NULL propagation remain pending.
- [x] `StrToken` — literal multi-character delimiter, empty tokens preserved, HCL index 0/negative-from-end and compMethod 0/1, scalar coercion and positive/negative tests and docs. Pitch modes, Option Compare and HCL NULL propagation remain pending.
- [x] `String` — UTF-16 code-unit repeat from integral code or first text unit, clamped/rounded count, 16 MiB allocation cap, scalar coercion and positive/negative tests and docs. Isolated surrogates become U+FFFD; HCL locale ASCII code, NULL propagation and full parity remain pending.
- [x] `Trim` — surrounding Unicode-whitespace removal (space, tab, CR, LF, NBSP and other Unicode whitespace) preserving interior whitespace, with coercion and positive/negative tests and docs. Owner-approved deviation from HCL spaces-only Trim, matching XPscript Trim; HCL NULL propagation and full parity remain pending.
- [x] `UCase` — locale-independent Unicode uppercase (including ß to SS) with scalar coercion and positive/negative tests and docs, mirroring LCase instead of XPscript current-culture casing. HCL NULL propagation and full parity remain pending.
- [x] `UChr` — Unicode scalar conversion including supplementary characters, ties-to-even/numeric-text coercion, and error 5/13 positive/negative tests and docs. Extends HCL 0..65535 range following XPscript Rune validation; full parity remains pending.
- [x] `Uni` — first Unicode scalar value including supplementary characters, zero for empty/Empty/Null, scalar coercion and positive/negative tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `UString` — initial Unicode scalar repeat implementation with positive/negative tests and docs; full reference parity pending.
- [x] `Val` — invariant decimal-prefix parsing with sign, fraction and exponent, stop-at-invalid-character, scalar coercion and positive/negative tests and docs, matching XPscript. HCL radix prefixes, D exponents, type suffixes, internal-whitespace stripping, NULL propagation and full parity remain pending.

## Numeric

- [x] `Abs` — Double absolute value with Integer/Long-minimum widening, scalar coercion and error 13 regression tests and docs. Follows XPscript Math.Abs(Convert.ToDouble); HCL same-type return, NULL propagation and full parity remain pending.
- [x] `ACos` — arccosine in radians over [-1, 1] with endpoint, coercion, domain error 5 and error 13 regression tests and docs. Rejects out-of-domain input instead of XPscript NaN; HCL NULL propagation and full parity remain pending.
- [x] `ASin` — arcsine in radians over [-1, 1] with endpoint, coercion, domain error 5 and error 13 regression tests and docs. Rejects out-of-domain input instead of XPscript NaN; HCL NULL propagation and full parity remain pending.
- [x] `ATn` — arctangent in radians with large-input asymptote, scalar coercion and error 13 regression tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `ATn2` — polar angle in radians with y-then-x argument order, quadrant/axis/origin, coercion and error 13 regression tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Bin` — signed 64-bit Long binary text with negative two's-complement width, ties-to-even rounding, coercion and error 13/6 regression tests and docs. Follows XPscript Convert.ToString(value, 2); HCL NULL propagation and full parity remain pending.
- [x] `Cos` — cosine in radians with even-function, scalar coercion and error 13 regression tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Exp` — exponential with underflow-to-zero, overflow error 6, scalar coercion and error 13 regression tests and docs. Rejects overflow instead of XPscript Infinity; HCL NULL propagation and full parity remain pending.
- [x] `Fix` — truncation toward zero (unlike Int for negatives) with scalar coercion and positive/negative tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Fraction` — signed fractional part (Fix + Fraction reconstructs the value) with scalar coercion and positive/negative tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Hex` — uppercase hexadecimal text, ties-to-even rounding, signed 64-bit two's-complement negatives, scalar coercion and positive/negative tests and docs. Wider than HCL/VB 32-bit form; NULL propagation and full parity remain pending.
- [x] `Int` — rounding toward negative infinity (unlike Fix for negatives) with scalar coercion and positive/negative tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Log` — natural logarithm with positive-domain error 5, scalar coercion and positive/negative tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Oct` — octal text, ties-to-even rounding, signed 64-bit two's-complement negatives, scalar coercion and positive/negative tests and docs. Wider than HCL/VB 32-bit form; NULL propagation and full parity remain pending.
- [x] `Rnd` — seeded deterministic [0,1) generator, argument validated but always advances (XPscript behavior), range/coercion/error tests and docs. Exact HCL platform sequence and full parity remain pending.
- [x] `Round` — ties-to-even rounding with 0–15 digits, scalar coercion and positive/negative regression tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Sgn` — sign result with scalar coercion and positive/negative regression tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Sin` — sine in radians with scalar coercion and positive/negative regression tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Sqr` — square root with negative-domain error 5, scalar coercion and positive/negative regression tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Tan` — tangent in radians with scalar coercion and positive/negative regression tests and docs. HCL NULL propagation and full parity remain pending.

## Conversion and type inspection

- [x] `CBool` — numeric and whitespace-trimmed Boolean-text conversion with positive/negative regression tests and docs. HCL NULL propagation and locale text remain pending.
- [x] `CByte` — ties-to-even rounding with 0–255 overflow checks and positive/negative regression tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `CCur` — checked 96-bit decimal Currency with up to 28 places, ties-to-even excess-scale rounding and positive/negative regression tests and docs. HCL four-place scale, locale text and NULL propagation remain pending.
- [x] `CDat` — OLE Automation serial and invariant ISO date/time conversion with Empty/Boolean/Currency coercion and positive/negative tests and docs. Locale-dependent HCL date text and full parity remain pending.
- [x] `CDbl` — invariant numeric text, Boolean/Empty/Currency coercion, Date OLE Automation serials and positive/negative tests and docs. Locale numeric parsing and full parity remain pending.
- [x] `CInt` — signed 32-bit XPscript Integer with ties-to-even rounding, coercion, overflow/type errors and positive/negative tests and docs. HCL 16-bit width intentionally not retained; full parity remains pending.
- [x] `CLng` — signed 64-bit XPscript Long with exact integral-text endpoints, ties-to-even rounding, coercion, overflow/type errors and tests and docs. HCL 32-bit width intentionally not retained; full parity remains pending.
- [x] `CSng` — 32-bit Single rounding/underflow, invariant text, coercion, overflow/type errors and positive/negative tests and docs. Locale numeric parsing and full parity remain pending.
- [x] `CStr` — invariant scalar formatting, Empty/Null to empty text, Currency/Date rendering, array error and positive/negative tests and docs. HCL locale formatting and full parity remain pending.
- [x] `CVar` — contained-type preservation for scalars, Empty/Null, Currency, Date and arrays with positive tests and docs. Object/List Variant parity remains pending.
- [x] `DataType` — XPscript codes for Empty/Null/Byte/Integer/Long/Single/Double/Currency/Date/String/Boolean/Array plus Class/Nothing, with tests and docs. HCL element/list code sums remain pending.
- [x] `IsArray` — array descriptor inspection across fixed/dynamic/Variant arrays, lists, Type and Class/Nothing values with positive/negative tests and docs; full reference parity pending.
- [x] `IsDate` — Date and ISO date/time text inspection; numeric serials and non-date values return False, with positive/negative tests and docs. Locale parsing and full reference parity pending.
- [x] `IsDefined` — implemented platform-constant name test (WINDOWS/WIN32/OLE, UNIX/LINUX, UNIX/MAC) with case/space normalization, coercion, positive/negative tests and docs; host-product constants and full reference parity pending.
- [x] `IsElement` — list tag membership without element read, Empty/Null values, tag coercion and default case sensitivity with positive/negative tests and docs; Option Compare and full reference parity pending.
- [x] `IsEmpty` — Empty Variant inspection distinct from Null/zero/empty text, arrays, lists and Class/Nothing with positive/negative tests and docs; full reference parity pending.
- [x] `IsList` — initial list inspection implementation with positive/negative tests and docs; full reference parity pending.
- [x] `IsNull` — Null inspection distinct from Empty, arrays, lists and Class/Nothing with positive/negative tests and docs; full reference parity pending.
- [x] `IsNumeric` — numeric scalar and invariant finite decimal text inspection; Boolean/Date/Empty/Null/collections/Class return False, with positive/negative tests and docs. Culture-sensitive text and full reference parity pending.
- [x] `IsObject` — implemented for Class variables and Type records; approved indexed Type-array difference verified in Linux CI 50012361727, PR #56
- [x] `IsScalar` — scalar inspection including Empty/Date/Currency; Null, arrays, lists, Type and Class/Nothing return False, with positive/negative tests and docs; full reference parity pending.
- [x] `IsUnknown` — XPscript Empty-alias inspection distinct from Null/collections/Class with positive/negative tests and docs; HCL OLE IUNKNOWN and full reference parity pending.
- [x] `TypeName` — uppercase scalar, ARRAY, element LIST, Type and Class/Nothing names with positive/negative tests and docs; full reference parity pending.

## Arrays and lists

- [x] `ArrayAppend` — initial implementation; Linux verified; full reference parity pending
- [x] `ArrayGetIndex` — initial implementation; Linux verified; full reference parity pending
- [x] `ArrayReplace` — initial implementation; Linux verified; full reference parity pending
- [x] `ArrayUnique` — initial implementation; Linux verified; full reference parity pending
- [x] `Implode` — Join alias with default/explicit/empty/scalar delimiters, Variant element text conversion, empty and multi-dimensional arrays, scalar extension, unallocated error 9 and arity tests and docs. HCL Null-element/delimiter and non-array type-mismatch parity remain pending.
- [x] `Join` — initial implementation; Linux verified; full reference parity pending
- [x] `LBound` — allocated fixed/dynamic/Variant-alias bounds, multi-dimensional and negative bounds, Option Base, empty array, dimension coercion, unallocated/invalid-dimension error 9, non-array error 13 and arity tests and docs. Full reference parity remains pending.
- [x] `ListTag` — list ForAll alias tags in insertion order, case-sensitive and numeric-text tags, nested aliases, alias assignment, empty list, invalid-form and arity compile errors, with tests and docs. Full reference parity remains pending.
- [x] `ListCount` — XPScriptExt extension; constant-time Long entry count for empty, case-distinct, numeric-text, Null/Empty, updated, erased, reinserted and parameter lists, with positive/negative tests and docs.
- [x] `Split` — initial implementation; Linux verified; full reference parity pending
- [x] `UBound` — allocated fixed/dynamic/Variant-alias bounds, multi-dimensional and negative bounds, Option Base, empty array -1, ReDim Preserve, dimension coercion, unallocated/invalid-dimension error 9, non-array error 13 and arity tests and docs. Full reference parity remains pending.

## Date and time

- [x] `Date` — host-local current date at midnight, `Date`/`Date()` forms and consistency with `Now`/`DateValue`, positive/negative tests and docs. HCL `Date$` and locale rendering remain pending.
- [x] `DateNumber` — Gregorian construction with normalized month/day offsets, leap years, literal years 1..9999, coercion and error 5/6/13 tests and docs. HCL two-digit-year mapping intentionally not applied.
- [x] `DateValue` — midnight extraction from Date, OLE Automation serial and invariant ISO text, Empty/Boolean coercion and error 13 tests and docs. Locale text parsing remains pending.
- [x] `Day` — day-of-month extraction from Date/OLE serial/ISO text with Empty/Boolean coercion and error 13 tests and docs. Locale parsing remains pending.
- [x] `Hour` — hour extraction from Date/OLE serial/ISO text including negative-fraction convention, Empty coercion and error 13 tests and docs. Locale parsing remains pending.
- [x] `Minute` — minute extraction without rounding from Date/OLE serial/ISO text, Empty coercion and error 13 tests and docs. Locale parsing remains pending.
- [x] `Month` — month extraction from Date/OLE serial/ISO text with Empty/Boolean coercion and error 13 tests and docs. Locale parsing remains pending.
- [x] `Now` — host-local current date/time, `Now`/`Now()` forms, consistency with `Date` and component ranges, positive/negative tests and docs. Native Windows/macOS clock verification remains pending.
- [x] `Second` — second component (0-59) of Date/OA-serial/ISO-text values with fractional truncation, scalar coercion and error 13 for Null/invalid/array, with positive/negative tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Time` — host-local time of day on the OLE epoch date (1899-12-30), serial in [0,1) consistent with Timer, with deterministic clock tests and docs. Time statement form and full parity remain pending.
- [x] `TimeNumber` — normalized hour/minute/second offsets from the OLE epoch across day boundaries, ties-to-even rounding, numeric-text coercion and error 6/13 boundaries, with positive/negative tests and docs. Full parity remains pending.
- [x] `Timer` — host-local seconds since midnight including fractional seconds, range/type/monotonicity and consistency with Time, with deterministic clock tests and docs. Full parity remains pending.
- [x] `TimeValue` — time-of-day extraction onto the OLE epoch date from Date/OA-serial (incl. negative)/ISO date-time and time-only text, with error 13 boundaries, positive/negative tests and docs. Culture-specific parsing, HCL NULL propagation and full parity remain pending.
- [x] `Today` — host-local calendar date at midnight, whole-day serial and consistency with DateValue(Now()), with deterministic clock tests and docs. Full parity remains pending.
- [x] `Weekday` — weekday 1-7 with Sunday default and validated firstDayOfWeek (error 5 outside 1-7, unlike XPscript wrapping), OA-serial/ISO coercion and error 13 for Null/invalid, with positive/negative tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Year` — year component (1-9999) of Date/OA-serial/ISO-text values incl. epoch and negative serials, scalar coercion and error 13 for Null/invalid/array, with positive/negative tests and docs. HCL NULL propagation and full parity remain pending.

## File and environment

- [ ] `Command` — pending
- [ ] `CurDir` — pending
- [ ] `CurDrive` — pending
- [ ] `Dir` — pending
- [ ] `Environ` — pending
- [ ] `EOF` — pending
- [ ] `FileAttr` — pending
- [ ] `FileDateTime` — pending
- [ ] `FileLen` — pending
- [ ] `FreeFile` — pending
- [ ] `GetFileAttr` — pending
- [ ] `Input` — pending
- [ ] `InputB` — pending
- [ ] `InputBP` — pending
- [ ] `Loc` — pending
- [ ] `LOF` — pending
- [ ] `Seek` — pending

## Formatting and user interface

- [ ] `Format` — pending
- [ ] `InputBox` — pending
- [ ] `MessageBox` — pending
- [ ] `Spc` — pending
- [ ] `Tab` — pending

## Host/platform-dependent

- [ ] `CodeLock` — pending
- [ ] `CodeLockCheck` — pending
- [ ] `CodeUnlock` — pending
- [ ] `CreateLock` — pending
- [ ] `CreateObject` — pending
- [ ] `DestroyLock` — pending
- [ ] `Erl` — initial implementation; reference parity pending
- [ ] `Err` — initial implementation; reference parity pending
- [ ] `Error` — initial implementation; reference parity pending
- [ ] `Evaluate` — pending
- [ ] `Execute` — pending
- [ ] `GetObject` — pending
- [ ] `GetThreadInfo` — pending
- [ ] `IMESetMode` — pending
- [ ] `IMEStatus` — pending
- [ ] `Shell` — pending
- [ ] `Shellid` — pending
- [ ] `Yield` — pending

## XPscript extensions: String, encoding, regex

- [ ] `StrReverse` — initial implementation; parity verification pending
- [ ] `StrComp` — initial implementation; parity verification pending
- [ ] `Base64Encode` — initial implementation; parity verification pending
- [ ] `Base64Decode` — initial implementation; parity verification pending
- [ ] `Base64DecodeBinary` — pending
- [ ] `ToBase64` — initial implementation; parity verification pending
- [ ] `FromBase64` — initial implementation; parity verification pending
- [ ] `UrlEncode` — initial implementation; parity verification pending
- [ ] `UrlDecode` — initial implementation; parity verification pending
- [ ] `RegexValidate` — pending
- [ ] `RegexMatch` — pending
- [ ] `LSet` — initial implementation; parity verification pending
- [ ] `RSet` — initial implementation; parity verification pending

## XPscript extensions: Conversion and arrays

- [ ] `CDate` — initial implementation; parity verification pending
- [ ] `CVDate` — initial implementation; parity verification pending
- [ ] `CType` — pending
- [x] `Array` — initial implementation; Linux verified; full reference parity pending
- [ ] `Explode` — pending
- [x] `ArraySlice` — initial implementation; Linux verified; full reference parity pending
- [x] `ArraySplice` — initial implementation; Linux verified; full reference parity pending

## XPscript extensions: Date extensions

- [ ] `WeekdayName` — initial implementation; parity verification pending
- [ ] `MonthName` — initial implementation; parity verification pending
- [ ] `DateAdd` — initial implementation; parity verification pending
- [ ] `DateDiff` — initial implementation; parity verification pending
- [ ] `DatePart` — initial implementation; parity verification pending

## XPscript extensions: Filesystem

- [ ] `FileExists` — pending
- [ ] `DirExists` — pending
- [ ] `IsFile` — pending
- [ ] `IsDir` — pending
- [ ] `FileInfo` — pending
- [ ] `FileHash` — pending
- [ ] `FileEquals` — pending
- [ ] `Files` — pending
- [ ] `Directories` — pending
- [ ] `ReadFile` — pending
- [ ] `ReadLines` — pending
- [ ] `ReadBytes` — pending

## XPscript extensions: Process and platform

- [ ] `Platform` — pending
- [ ] `ShellArgs` — pending
- [ ] `ShellExecute` — pending
- [ ] `MsgBox` — pending

## XPscript extensions: JSON and CSV

- [ ] `JsonParse` — pending
- [ ] `JsonStringify` — pending
- [ ] `CsvParse` — pending
- [ ] `CsvParseBytes` — pending
- [ ] `CsvStringify` — pending
- [ ] `CsvEscape` — pending
- [ ] `CsvSave` — pending
- [ ] `CsvWriteFile` — pending

## XPscript extensions: Hashing

- [ ] `MD5` — pending
- [ ] `SHA1` — pending
- [ ] `SHA256` — pending
- [ ] `SHA384` — pending
- [ ] `SHA512` — pending
- [ ] `HMACSHA256` — pending
- [ ] `HMACSHA384` — pending
- [ ] `HMACSHA512` — pending

## Additional editor catalog candidates

These unqualified function entries are not in the lists above. Verify each against XPscript runtime and docs before implementing; editor metadata may contain aliases or misclassified symbols.

- [ ] `Alias` — docs/native-interop-reference.md
- [ ] `And` — docs/language-reference.md
- [ ] `Anonymous` — docs/api-reference.md
- [ ] `arithmetic` — docs/language-reference.md
- [x] `ArraySort` — initial implementation; Linux verified; full reference parity pending
- [ ] `Authenticated` — docs/api-reference.md
- [ ] `ByRef` — docs/commands.md
- [ ] `ByVal` — docs/commands.md
- [ ] `Case` — docs/language-reference.md
- [ ] `Class` — [declarations and fields](docs/classes.md) and local instances implemented, methods pending
- [ ] `comparisons` — docs/language-reference.md
- [ ] `Cors` — docs/api-reference.md
- [ ] `DefInt` — docs/commands.md
- [ ] `Delete` — docs/commands.md
- [ ] `Email` — docs/api-reference.md
- [ ] `Enum` — docs/commands.md
- [ ] `Eqv` — docs/language-reference.md
- [ ] `Error# Built-in functions implementation TODO

XPscript reference commit: `394720a6a7fd7ee3c9be1dba78d051682758306f`. See its `COMPATIBILITY.md`, `docs/language-reference.md`, `docs/commands.md`, `docs/file-io-reference.md`, `docs/hash-functions.md` and `src/XPScript.Compiler/XPScriptRuntimeSource.cs`. XPscript and its editor extension are read-only.

Each entry requires a verified signature, implementation, positive and negative regression tests, and documented deviations. Initial scalar support does not imply full LotusScript parity. XPscript uses 32-bit Integer and 64-bit Long (confirmed in CInt/CLng); retain these widths. Statements and directives remain in the main TODO.

## String and encoding

- [x] `Asc` — initial UTF-16 code-unit result implementation with positive and empty-input tests and docs; supplementary characters return the leading surrogate, while `Uni` returns a Unicode scalar. Full LotusScript parity remains pending.
- [x] `Chr` — UTF-16 code-unit conversion with replacement for isolated surrogates, range-error behavior, and positive/negative tests and docs; full LotusScript parity remains pending.
- [x] `FullTrim` — scalar LotusScript whitespace rules for spaces, tabs and newlines, with positive and Unicode-whitespace boundary tests and docs. LotusScript array overload remains pending.
- [x] `InStr` — one-based UTF-16 search with LotusScript empty-input and start-range rules, and positive/negative tests and docs. HCL pitch-insensitive modes, non-ASCII case folding and Option Compare remain pending.
- [x] `InStrB` — one-based byte start and byte result in the program charset, positive-start and empty-input rules, and regression tests/docs. HCL character-based start and comparison modes remain pending.
- [x] `InStrBP` — initial character-start and byte-result implementation with positive/negative tests and docs. Uses the selected program charset rather than a host platform encoding; full parity remains pending.
- [x] `InStrC` — initial Unicode scalar search with positive/negative tests and docs; HCL column/grapheme parity remains pending.
- [x] `LCase` — locale-independent Unicode lowercase with scalar coercion, empty/Null and array-error regression tests and docs. Intentionally differs from XPscript current-culture lowercase; HCL NULL propagation and full parity remain pending.
- [x] `Left` — UTF-16 code-unit prefix with clamped count, scalar coercion, empty/Null and error regression tests and docs. Split surrogate pairs return U+FFFD; HCL NULL propagation and full parity remain pending.
- [x] `LeftB` — raw byte prefix in the program charset with clamped signed 32-bit count, partial-character U+FFFD replacement, scalar coercion, and positive/negative tests and docs. Intentionally uses the program charset rather than XPscript host/Latin-1 encoding; HCL NULL propagation and full parity remain pending.
- [x] `LeftBP` — initial complete-character byte-prefix behavior with positive/negative UTF-8 and UTF-16 tests and docs. Uses the selected program charset rather than host encoding; full parity remains pending.
- [x] `LeftC` — logical columns are a base character plus following Unicode combining marks (Mn/Mc/Me, variation selectors, emoji modifiers), with clamped count, scalar coercion, Null propagation and positive/negative regression tests and docs. Full UAX #29 grapheme segmentation and exact HCL parity remain pending.
- [x] `Len` — UTF-16 code-unit count of scalar text with supplementary/combining, scalar-coercion, empty/Null and array/Type-error regression tests and docs. Follows XPscript scalar-text semantics; HCL numeric storage size, NULL error and full parity remain pending.
- [x] `LenB` — program-charset byte count of scalar text with empty, multibyte, charset, coercion and error regression tests and docs. Intentionally not HCL internal-Unicode/storage sizing (see `LenBP`) or XPscript host/Latin-1 encoding; HCL NULL propagation and full parity remain pending.
- [x] `LenBP` — scalar and logical Type sizing implemented; targeted native regression tests passed. Reference Type layout parity remains unverified.
- [x] `LenC` — logical columns are a base character plus following Unicode combining marks (Mn/Mc/Me, variation selectors, emoji modifiers), with scalar coercion, Empty 0, Null error 94 and positive/negative regression tests and docs. Full UAX #29 grapheme segmentation and exact HCL parity remain pending.
- [x] `LTrim` — leading Unicode-whitespace removal (space, tab, CR, LF, NBSP and other Unicode whitespace) with positive/negative tests and docs. Owner-approved deviation from HCL spaces-only LTrim, matching XPscript TrimStart; Trim whitespace behavior regression-pinned, its full verification remains pending. HCL NULL propagation and full parity remain pending.
- [x] `Mid` — UTF-16 slice with clamped one-based start and count, scalar coercion, and positive/negative regression tests and docs. Split surrogate pairs return U+FFFD; HCL NULL propagation, the Mid statement and full parity remain pending.
- [x] `MidB` — raw byte slice in the program charset with clamped one-based start/count, partial-character U+FFFD replacement, scalar coercion, and positive/negative tests and docs. Intentionally uses the program charset rather than XPscript host/Latin-1 encoding or HCL internal Unicode; HCL NULL propagation and full parity remain pending.
- [x] `MidBP` — initial complete-character byte-slice implementation with positive/negative UTF-8 and UTF-16LE tests and docs; full reference parity pending.
- [x] `MidC` — initial logical column implementation; targeted regression tests passed; reference parity pending.
- [x] `Replace` — scalar UTF-16 replacement with retained prefix, clamped start, count and compare modes, non-overlapping matches, empty/coercion and positive/negative regression tests and docs. ASCII-only compare 1; HCL array overload, pitch modes, Option Compare, NULL propagation and full parity remain pending.
- [x] `Right` — UTF-16 code-unit suffix with clamped count, scalar coercion, empty/Null and error regression tests and docs. Split surrogate pairs return U+FFFD; HCL NULL propagation and full parity remain pending.
- [x] `RightB` — raw byte suffix in the program charset with clamped signed 32-bit count, partial-character U+FFFD replacement, scalar coercion, and positive/negative tests and docs. Intentionally uses the program charset rather than XPscript host/Latin-1 encoding or HCL internal Unicode; HCL NULL propagation and full parity remain pending.
- [x] `RightBP` — complete-character byte suffix in the program charset with clamped signed 32-bit count, partial leading character omitted (unlike RightB U+FFFD), scalar coercion, and positive/negative UTF-8/UTF-16LE/ISO-8859-1 tests and docs. Intentionally uses the program charset rather than HCL platform charset or XPscript host/Latin-1 encoding; HCL NULL propagation and full parity remain pending.
- [x] `RightC` — initial logical column implementation; targeted regression tests passed; reference parity pending.
- [x] `RTrim` — trailing Unicode-whitespace removal (space, tab, CR, LF, NBSP and other Unicode whitespace) with scalar-coercion, empty/Null and array-error regression tests and docs. Owner-approved deviation from HCL spaces-only RTrim, matching XPscript TrimEnd; HCL NULL propagation and full parity remain pending.
- [x] `Space` — repeated U+0020 with ties-to-even fractional rounding, nonpositive clamping, scalar coercion, 16 MiB allocation cap (error 5) and positive/negative tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Str` — invariant numeric formatting with leading space for nonnegative values, decimal/Long/Currency, numeric-string and scalar coercion, Empty/Null and array-error regression tests and docs. No exponent notation or locale formatting; exact floating-point and full parity remain pending.
- [x] `StrCompare` — ordinal UTF-16 comparison returning -1/0/1, ASCII-only case folding for mode 1, StrComp alias, scalar coercion and positive/negative tests and docs. Intentionally differs from XPscript current-culture and HCL collation; platform mode 2, pitch modes 4/5, Option Compare, NULL propagation and full parity remain pending.
- [x] `StrConv` — modes 1/2/3 and text aliases with locale-independent Unicode casing, proper-case word rules, scalar coercion and positive/negative tests and docs. Other conversion flags, locale casing and HCL NULL propagation remain pending.
- [x] `StrLeft` — literal delimiter search with HCL compMethod 0/1 and occurrences, not-found/empty returns whole text, scalar coercion and positive/negative tests and docs. Pitch modes, Option Compare and HCL NULL propagation remain pending.
- [x] `StrLeftBack` — literal delimiter search from the right with HCL compMethod 0/1 and occurrences counted from the right, not-found/empty returns whole text, scalar coercion and positive/negative tests and docs. Pitch modes, Option Compare and HCL NULL propagation remain pending.
- [x] `StrRight` — literal delimiter search with HCL compMethod 0/1 and occurrences, not-found/empty returns empty text, scalar coercion and positive/negative tests and docs. Pitch modes, Option Compare and HCL NULL propagation remain pending.
- [x] `StrRightBack` — literal delimiter search from the right with HCL compMethod 0/1 and occurrences counted from the right, not-found/empty returns empty text, scalar coercion and positive/negative tests and docs. Pitch modes, Option Compare and HCL NULL propagation remain pending.
- [x] `StrToken` — literal multi-character delimiter, empty tokens preserved, HCL index 0/negative-from-end and compMethod 0/1, scalar coercion and positive/negative tests and docs. Pitch modes, Option Compare and HCL NULL propagation remain pending.
- [x] `String` — UTF-16 code-unit repeat from integral code or first text unit, clamped/rounded count, 16 MiB allocation cap, scalar coercion and positive/negative tests and docs. Isolated surrogates become U+FFFD; HCL locale ASCII code, NULL propagation and full parity remain pending.
- [x] `Trim` — surrounding Unicode-whitespace removal (space, tab, CR, LF, NBSP and other Unicode whitespace) preserving interior whitespace, with coercion and positive/negative tests and docs. Owner-approved deviation from HCL spaces-only Trim, matching XPscript Trim; HCL NULL propagation and full parity remain pending.
- [x] `UCase` — locale-independent Unicode uppercase (including ß to SS) with scalar coercion and positive/negative tests and docs, mirroring LCase instead of XPscript current-culture casing. HCL NULL propagation and full parity remain pending.
- [x] `UChr` — Unicode scalar conversion including supplementary characters, ties-to-even/numeric-text coercion, and error 5/13 positive/negative tests and docs. Extends HCL 0..65535 range following XPscript Rune validation; full parity remains pending.
- [x] `Uni` — first Unicode scalar value including supplementary characters, zero for empty/Empty/Null, scalar coercion and positive/negative tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `UString` — initial Unicode scalar repeat implementation with positive/negative tests and docs; full reference parity pending.
- [x] `Val` — invariant decimal-prefix parsing with sign, fraction and exponent, stop-at-invalid-character, scalar coercion and positive/negative tests and docs, matching XPscript. HCL radix prefixes, D exponents, type suffixes, internal-whitespace stripping, NULL propagation and full parity remain pending.

## Numeric

- [x] `Abs` — Double absolute value with Integer/Long-minimum widening, scalar coercion and error 13 regression tests and docs. Follows XPscript Math.Abs(Convert.ToDouble); HCL same-type return, NULL propagation and full parity remain pending.
- [x] `ACos` — arccosine in radians over [-1, 1] with endpoint, coercion, domain error 5 and error 13 regression tests and docs. Rejects out-of-domain input instead of XPscript NaN; HCL NULL propagation and full parity remain pending.
- [x] `ASin` — arcsine in radians over [-1, 1] with endpoint, coercion, domain error 5 and error 13 regression tests and docs. Rejects out-of-domain input instead of XPscript NaN; HCL NULL propagation and full parity remain pending.
- [x] `ATn` — arctangent in radians with large-input asymptote, scalar coercion and error 13 regression tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `ATn2` — polar angle in radians with y-then-x argument order, quadrant/axis/origin, coercion and error 13 regression tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Bin` — signed 64-bit Long binary text with negative two's-complement width, ties-to-even rounding, coercion and error 13/6 regression tests and docs. Follows XPscript Convert.ToString(value, 2); HCL NULL propagation and full parity remain pending.
- [x] `Cos` — cosine in radians with even-function, scalar coercion and error 13 regression tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Exp` — exponential with underflow-to-zero, overflow error 6, scalar coercion and error 13 regression tests and docs. Rejects overflow instead of XPscript Infinity; HCL NULL propagation and full parity remain pending.
- [x] `Fix` — truncation toward zero (unlike Int for negatives) with scalar coercion and positive/negative tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Fraction` — signed fractional part (Fix + Fraction reconstructs the value) with scalar coercion and positive/negative tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Hex` — uppercase hexadecimal text, ties-to-even rounding, signed 64-bit two's-complement negatives, scalar coercion and positive/negative tests and docs. Wider than HCL/VB 32-bit form; NULL propagation and full parity remain pending.
- [x] `Int` — rounding toward negative infinity (unlike Fix for negatives) with scalar coercion and positive/negative tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Log` — natural logarithm with positive-domain error 5, scalar coercion and positive/negative tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Oct` — octal text, ties-to-even rounding, signed 64-bit two's-complement negatives, scalar coercion and positive/negative tests and docs. Wider than HCL/VB 32-bit form; NULL propagation and full parity remain pending.
- [x] `Rnd` — seeded deterministic [0,1) generator, argument validated but always advances (XPscript behavior), range/coercion/error tests and docs. Exact HCL platform sequence and full parity remain pending.
- [x] `Round` — ties-to-even rounding with 0–15 digits, scalar coercion and positive/negative regression tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Sgn` — sign result with scalar coercion and positive/negative regression tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Sin` — sine in radians with scalar coercion and positive/negative regression tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Sqr` — square root with negative-domain error 5, scalar coercion and positive/negative regression tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Tan` — tangent in radians with scalar coercion and positive/negative regression tests and docs. HCL NULL propagation and full parity remain pending.

## Conversion and type inspection

- [x] `CBool` — numeric and whitespace-trimmed Boolean-text conversion with positive/negative regression tests and docs. HCL NULL propagation and locale text remain pending.
- [x] `CByte` — ties-to-even rounding with 0–255 overflow checks and positive/negative regression tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `CCur` — checked 96-bit decimal Currency with up to 28 places, ties-to-even excess-scale rounding and positive/negative regression tests and docs. HCL four-place scale, locale text and NULL propagation remain pending.
- [x] `CDat` — OLE Automation serial and invariant ISO date/time conversion with Empty/Boolean/Currency coercion and positive/negative tests and docs. Locale-dependent HCL date text and full parity remain pending.
- [x] `CDbl` — invariant numeric text, Boolean/Empty/Currency coercion, Date OLE Automation serials and positive/negative tests and docs. Locale numeric parsing and full parity remain pending.
- [x] `CInt` — signed 32-bit XPscript Integer with ties-to-even rounding, coercion, overflow/type errors and positive/negative tests and docs. HCL 16-bit width intentionally not retained; full parity remains pending.
- [x] `CLng` — signed 64-bit XPscript Long with exact integral-text endpoints, ties-to-even rounding, coercion, overflow/type errors and tests and docs. HCL 32-bit width intentionally not retained; full parity remains pending.
- [x] `CSng` — 32-bit Single rounding/underflow, invariant text, coercion, overflow/type errors and positive/negative tests and docs. Locale numeric parsing and full parity remain pending.
- [x] `CStr` — invariant scalar formatting, Empty/Null to empty text, Currency/Date rendering, array error and positive/negative tests and docs. HCL locale formatting and full parity remain pending.
- [x] `CVar` — contained-type preservation for scalars, Empty/Null, Currency, Date and arrays with positive tests and docs. Object/List Variant parity remains pending.
- [x] `DataType` — XPscript codes for Empty/Null/Byte/Integer/Long/Single/Double/Currency/Date/String/Boolean/Array plus Class/Nothing, with tests and docs. HCL element/list code sums remain pending.
- [x] `IsArray` — array descriptor inspection across fixed/dynamic/Variant arrays, lists, Type and Class/Nothing values with positive/negative tests and docs; full reference parity pending.
- [x] `IsDate` — Date and ISO date/time text inspection; numeric serials and non-date values return False, with positive/negative tests and docs. Locale parsing and full reference parity pending.
- [x] `IsDefined` — implemented platform-constant name test (WINDOWS/WIN32/OLE, UNIX/LINUX, UNIX/MAC) with case/space normalization, coercion, positive/negative tests and docs; host-product constants and full reference parity pending.
- [x] `IsElement` — list tag membership without element read, Empty/Null values, tag coercion and default case sensitivity with positive/negative tests and docs; Option Compare and full reference parity pending.
- [x] `IsEmpty` — Empty Variant inspection distinct from Null/zero/empty text, arrays, lists and Class/Nothing with positive/negative tests and docs; full reference parity pending.
- [ ] `IsList` — pending
- [x] `IsNull` — Null inspection distinct from Empty, arrays, lists and Class/Nothing with positive/negative tests and docs; full reference parity pending.
- [x] `IsNumeric` — numeric scalar and invariant finite decimal text inspection; Boolean/Date/Empty/Null/collections/Class return False, with positive/negative tests and docs. Culture-sensitive text and full reference parity pending.
- [x] `IsObject` — implemented for Class variables and Type records; approved indexed Type-array difference verified in Linux CI 50012361727, PR #56
- [x] `IsScalar` — scalar inspection including Empty/Date/Currency; Null, arrays, lists, Type and Class/Nothing return False, with positive/negative tests and docs; full reference parity pending.
- [x] `IsUnknown` — XPscript Empty-alias inspection distinct from Null/collections/Class with positive/negative tests and docs; HCL OLE IUNKNOWN and full reference parity pending.
- [x] `TypeName` — uppercase scalar, ARRAY, element LIST, Type and Class/Nothing names with positive/negative tests and docs; full reference parity pending.

## Arrays and lists

- [x] `ArrayAppend` — initial implementation; Linux verified; full reference parity pending
- [x] `ArrayGetIndex` — initial implementation; Linux verified; full reference parity pending
- [x] `ArrayReplace` — initial implementation; Linux verified; full reference parity pending
- [x] `ArrayUnique` — initial implementation; Linux verified; full reference parity pending
- [x] `Implode` — Join alias with default/explicit/empty/scalar delimiters, Variant element text conversion, empty and multi-dimensional arrays, scalar extension, unallocated error 9 and arity tests and docs. HCL Null-element/delimiter and non-array type-mismatch parity remain pending.
- [x] `Join` — initial implementation; Linux verified; full reference parity pending
- [x] `LBound` — allocated fixed/dynamic/Variant-alias bounds, multi-dimensional and negative bounds, Option Base, empty array, dimension coercion, unallocated/invalid-dimension error 9, non-array error 13 and arity tests and docs. Full reference parity remains pending.
- [x] `ListTag` — list ForAll alias tags in insertion order, case-sensitive and numeric-text tags, nested aliases, alias assignment, empty list, invalid-form and arity compile errors, with tests and docs. Full reference parity remains pending.
- [x] `ListCount` — XPScriptExt extension; constant-time Long entry count for empty, case-distinct, numeric-text, Null/Empty, updated, erased, reinserted and parameter lists, with positive/negative tests and docs.
- [x] `Split` — initial implementation; Linux verified; full reference parity pending
- [x] `UBound` — allocated fixed/dynamic/Variant-alias bounds, multi-dimensional and negative bounds, Option Base, empty array -1, ReDim Preserve, dimension coercion, unallocated/invalid-dimension error 9, non-array error 13 and arity tests and docs. Full reference parity remains pending.

## Date and time

- [x] `Date` — host-local current date at midnight, `Date`/`Date()` forms and consistency with `Now`/`DateValue`, positive/negative tests and docs. HCL `Date$` and locale rendering remain pending.
- [x] `DateNumber` — Gregorian construction with normalized month/day offsets, leap years, literal years 1..9999, coercion and error 5/6/13 tests and docs. HCL two-digit-year mapping intentionally not applied.
- [x] `DateValue` — midnight extraction from Date, OLE Automation serial and invariant ISO text, Empty/Boolean coercion and error 13 tests and docs. Locale text parsing remains pending.
- [x] `Day` — day-of-month extraction from Date/OLE serial/ISO text with Empty/Boolean coercion and error 13 tests and docs. Locale parsing remains pending.
- [x] `Hour` — hour extraction from Date/OLE serial/ISO text including negative-fraction convention, Empty coercion and error 13 tests and docs. Locale parsing remains pending.
- [x] `Minute` — minute extraction without rounding from Date/OLE serial/ISO text, Empty coercion and error 13 tests and docs. Locale parsing remains pending.
- [x] `Month` — month extraction from Date/OLE serial/ISO text with Empty/Boolean coercion and error 13 tests and docs. Locale parsing remains pending.
- [x] `Now` — host-local current date/time, `Now`/`Now()` forms, consistency with `Date` and component ranges, positive/negative tests and docs. Native Windows/macOS clock verification remains pending.
- [x] `Second` — second component (0-59) of Date/OA-serial/ISO-text values with fractional truncation, scalar coercion and error 13 for Null/invalid/array, with positive/negative tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Time` — host-local time of day on the OLE epoch date (1899-12-30), serial in [0,1) consistent with Timer, with deterministic clock tests and docs. Time statement form and full parity remain pending.
- [x] `TimeNumber` — normalized hour/minute/second offsets from the OLE epoch across day boundaries, ties-to-even rounding, numeric-text coercion and error 6/13 boundaries, with positive/negative tests and docs. Full parity remains pending.
- [x] `Timer` — host-local seconds since midnight including fractional seconds, range/type/monotonicity and consistency with Time, with deterministic clock tests and docs. Full parity remains pending.
- [x] `TimeValue` — time-of-day extraction onto the OLE epoch date from Date/OA-serial (incl. negative)/ISO date-time and time-only text, with error 13 boundaries, positive/negative tests and docs. Culture-specific parsing, HCL NULL propagation and full parity remain pending.
- [x] `Today` — host-local calendar date at midnight, whole-day serial and consistency with DateValue(Now()), with deterministic clock tests and docs. Full parity remains pending.
- [x] `Weekday` — weekday 1-7 with Sunday default and validated firstDayOfWeek (error 5 outside 1-7, unlike XPscript wrapping), OA-serial/ISO coercion and error 13 for Null/invalid, with positive/negative tests and docs. HCL NULL propagation and full parity remain pending.
- [x] `Year` — year component (1-9999) of Date/OA-serial/ISO-text values incl. epoch and negative serials, scalar coercion and error 13 for Null/invalid/array, with positive/negative tests and docs. HCL NULL propagation and full parity remain pending.

## File and environment

- [ ] `Command` — pending
- [ ] `CurDir` — pending
- [ ] `CurDrive` — pending
- [ ] `Dir` — pending
- [ ] `Environ` — pending
- [ ] `EOF` — pending
- [ ] `FileAttr` — pending
- [ ] `FileDateTime` — pending
- [ ] `FileLen` — pending
- [ ] `FreeFile` — pending
- [ ] `GetFileAttr` — pending
- [ ] `Input` — pending
- [ ] `InputB` — pending
- [ ] `InputBP` — pending
- [ ] `Loc` — pending
- [ ] `LOF` — pending
- [ ] `Seek` — pending

## Formatting and user interface

- [ ] `Format` — pending
- [ ] `InputBox` — pending
- [ ] `MessageBox` — pending
- [ ] `Spc` — pending
- [ ] `Tab` — pending

## Host/platform-dependent

- [ ] `CodeLock` — pending
- [ ] `CodeLockCheck` — pending
- [ ] `CodeUnlock` — pending
- [ ] `CreateLock` — pending
- [ ] `CreateObject` — pending
- [ ] `DestroyLock` — pending
- [ ] `Erl` — initial implementation; reference parity pending
- [ ] `Err` — initial implementation; reference parity pending
- [ ] `Error` — initial implementation; reference parity pending
- [ ] `Evaluate` — pending
- [ ] `Execute` — pending
- [ ] `GetObject` — pending
- [ ] `GetThreadInfo` — pending
- [ ] `IMESetMode` — pending
- [ ] `IMEStatus` — pending
- [ ] `Shell` — pending
- [ ] `Shellid` — pending
- [ ] `Yield` — pending

## XPscript extensions: String, encoding, regex

- [ ] `StrReverse` — initial implementation; parity verification pending
- [ ] `StrComp` — initial implementation; parity verification pending
- [ ] `Base64Encode` — initial implementation; parity verification pending
- [ ] `Base64Decode` — initial implementation; parity verification pending
- [ ] `Base64DecodeBinary` — pending
- [ ] `ToBase64` — initial implementation; parity verification pending
- [ ] `FromBase64` — initial implementation; parity verification pending
- [ ] `UrlEncode` — initial implementation; parity verification pending
- [ ] `UrlDecode` — initial implementation; parity verification pending
- [ ] `RegexValidate` — pending
- [ ] `RegexMatch` — pending
- [ ] `LSet` — initial implementation; parity verification pending
- [ ] `RSet` — initial implementation; parity verification pending

## XPscript extensions: Conversion and arrays

- [ ] `CDate` — initial implementation; parity verification pending
- [ ] `CVDate` — initial implementation; parity verification pending
- [ ] `CType` — pending
- [x] `Array` — initial implementation; Linux verified; full reference parity pending
- [ ] `Explode` — pending
- [x] `ArraySlice` — initial implementation; Linux verified; full reference parity pending
- [x] `ArraySplice` — initial implementation; Linux verified; full reference parity pending

## XPscript extensions: Date extensions

- [ ] `WeekdayName` — initial implementation; parity verification pending
- [ ] `MonthName` — initial implementation; parity verification pending
- [ ] `DateAdd` — initial implementation; parity verification pending
- [ ] `DateDiff` — initial implementation; parity verification pending
- [ ] `DatePart` — initial implementation; parity verification pending

## XPscript extensions: Filesystem

- [ ] `FileExists` — pending
- [ ] `DirExists` — pending
- [ ] `IsFile` — pending
- [ ] `IsDir` — pending
- [ ] `FileInfo` — pending
- [ ] `FileHash` — pending
- [ ] `FileEquals` — pending
- [ ] `Files` — pending
- [ ] `Directories` — pending
- [ ] `ReadFile` — pending
- [ ] `ReadLines` — pending
- [ ] `ReadBytes` — pending

## XPscript extensions: Process and platform

- [ ] `Platform` — pending
- [ ] `ShellArgs` — pending
- [ ] `ShellExecute` — pending
- [ ] `MsgBox` — pending

## XPscript extensions: JSON and CSV

- [ ] `JsonParse` — pending
- [ ] `JsonStringify` — pending
- [ ] `CsvParse` — pending
- [ ] `CsvParseBytes` — pending
- [ ] `CsvStringify` — pending
- [ ] `CsvEscape` — pending
- [ ] `CsvSave` — pending
- [ ] `CsvWriteFile` — pending

## XPscript extensions: Hashing

- [ ] `MD5` — pending
- [ ] `SHA1` — pending
- [ ] `SHA256` — pending
- [ ] `SHA384` — pending
- [ ] `SHA512` — pending
- [ ] `HMACSHA256` — pending
- [ ] `HMACSHA384` — pending
- [ ] `HMACSHA512` — pending

## Additional editor catalog candidates

These unqualified function entries are not in the lists above. Verify each against XPscript runtime and docs before implementing; editor metadata may contain aliases or misclassified symbols.

- [ ] `Alias` — docs/native-interop-reference.md
- [ ] `And` — docs/language-reference.md
- [ ] `Anonymous` — docs/api-reference.md
- [ ] `arithmetic` — docs/language-reference.md
- [x] `ArraySort` — initial implementation; Linux verified; full reference parity pending
- [ ] `Authenticated` — docs/api-reference.md
- [ ] `ByRef` — docs/commands.md
- [ ] `ByVal` — docs/commands.md
- [ ] `Case` — docs/language-reference.md
- [ ] `Class` — [declarations and fields](docs/classes.md) and local instances implemented, methods pending
- [ ] `comparisons` — docs/language-reference.md
- [ ] `Cors` — docs/api-reference.md
- [ ] `DefInt` — docs/commands.md
- [ ] `Delete` — docs/commands.md
- [ ] `Email` — docs/api-reference.md
- [ ] `Enum` — docs/commands.md
- [ ] `Eqv` — docs/language-reference.md
 — initial implementation; reference parity pending
- [ ] `FileCopy` — docs/file-io-reference.md
- [ ] `FromBody` — docs/api-reference.md
- [ ] `FromHeader` — docs/api-reference.md
- [ ] `FromQuery` — docs/api-reference.md
- [ ] `FromRoute` — docs/api-reference.md
- [ ] `HttpCoreHelpers` — docs/intellisense-api-reference.md
- [ ] `Imp` — docs/language-reference.md
- [ ] `Input$` — docs/file-io-reference.md
- [ ] `JsonDecode` — docs/api-reference.md
- [ ] `JsonEncode` — docs/api-reference.md
- [ ] `JsonValidationResult` — docs/intellisense-api-reference.md
- [ ] `Like` — docs/language-reference.md
- [ ] `LinuxAlias` — docs/native-interop-reference.md
- [ ] `LinuxArm64Alias` — docs/native-interop-reference.md
- [ ] `LinuxArm64Lib` — docs/native-interop-reference.md
- [ ] `LinuxLib` — docs/native-interop-reference.md
- [ ] `LinuxX64Alias` — docs/native-interop-reference.md
- [ ] `LinuxX64Lib` — docs/native-interop-reference.md
- [ ] `LoadFileDialog` — docs/desktop-ui-reference.md
- [ ] `MacOSAlias` — docs/native-interop-reference.md
- [ ] `MacOSArm64Alias` — docs/native-interop-reference.md
- [ ] `MacOSArm64Lib` — docs/native-interop-reference.md
- [ ] `MacOSLib` — docs/native-interop-reference.md
- [ ] `MacOSX64Alias` — docs/native-interop-reference.md
- [ ] `MacOSX64Lib` — docs/native-interop-reference.md
- [ ] `MaxLength` — docs/api-reference.md
- [ ] `Me` — docs/language-reference.md
- [ ] `Not` — docs/language-reference.md
- [ ] `Nothing` — [local, static and module Class references](docs/classes.md)
- [ ] `OpenFileDialog` — docs/desktop-ui-reference.md
- [ ] `Optional` — docs/commands.md
- [ ] `Or` — docs/language-reference.md
- [ ] `Pause` — docs/commands.md
- [ ] `Post` — docs/api-reference.md
- [ ] `PreCompile` — docs/api-reference.md
- [ ] `Print` — docs/commands.md
- [ ] `Private` — docs/language-reference.md
- [ ] `Public` — docs/language-reference.md
- [ ] `Randomize` — initial implementation; parity verification pending (docs/commands.md)
- [ ] `Range` — docs/api-reference.md
- [ ] `RateLimit` — docs/api-reference.md
- [ ] `Reference` — docs/native-interop-reference.md
- [ ] `ReferenceNative` — docs/native-interop-reference.md
- [ ] `Required` — docs/api-reference.md
- [ ] `Role` — docs/api-reference.md
- [ ] `Route` — docs/api-reference.md
- [ ] `Runtime` — docs/native-interop-reference.md
- [ ] `SaveFileDialog` — docs/desktop-ui-reference.md
- [ ] `Set` — [local, static and module Class references](docs/classes.md)
- [ ] `SetFileAttr` — docs/file-io-reference.md
- [ ] `ShowDialog` — docs/desktop-ui-reference.md
- [ ] `Sleep` — docs/commands.md
- [ ] `Type` — docs/commands.md
- [ ] `WindowsAlias` — docs/native-interop-reference.md
- [ ] `WindowsArm64Alias` — docs/native-interop-reference.md
- [ ] `WindowsArm64Lib` — docs/native-interop-reference.md
- [ ] `WindowsLib` — docs/native-interop-reference.md
- [ ] `WindowsX64Alias` — docs/native-interop-reference.md
- [ ] `WindowsX64Lib` — docs/native-interop-reference.md
- [ ] `XmlEscape` — docs/native-xml.md
- [ ] `XmlParse` — docs/native-xml.md
- [ ] `XmlStringify` — docs/native-xml.md
- [ ] `Xor` — docs/language-reference.md

## Compatibility gaps

- [ ] Locale-sensitive casing, formatting, encoding and numeric conversions.
- [ ] UTF-16 slicing and isolated surrogates: initial Rust String implementation substitutes replacement characters for split surrogate pairs; StrReverse reverses Unicode scalars.
- [ ] Len/LenB follow XPscript scalar-text semantics, not LotusScript numeric storage size. LenB uses the program charset (UTF-8 by default) on every platform. Native Windows/macOS verification remains pending.
- [ ] FullTrim array overload, Variant, Currency, dates and array-dependent functions.
- [ ] Runtime numeric domain errors currently panic; structured error handling and On Error are pending.
- [ ] Function suffix syntax, implicit zero-argument calls, alias resolution and full type-sensitive return values.
- [ ] Verify all documented overloads and complete comparison against XPscript source and generated editor inventory.

## Batch 2 compatibility notes

- Scalar Replace follows XPscript's optional start/count/compare and retains the prefix. LotusScript array replacement overloads remain pending.
- InStr supports XPscript's 2-, 3- and 4-argument overloads (three means explicit start); LotusScript's other comparison forms need review.
- StrCompare/StrComp use ordinal UTF-16 comparison with ASCII-only case folding for mode 1. Host culture, Unicode collation, pitch modes 4/5 and Option Compare remain pending. StrToken uses literal delimiter matching with compMethod 0/1; pitch modes and Option Compare remain pending.
- Chr and String use UTF-16 code units; isolated surrogate values are replaced with U+FFFD. UChr/Uni operate on Unicode scalar values. Numeric String behavior is limited by the current scalar representation.
- Val parses invariant decimal prefixes including exponent; Str uses current scalar formatting, not full locale support. Round uses ties-to-even and 0..15 digits; exact floating-point parity needs testing.
- String/Replace have bootstrap allocation limits. Invalid inputs currently fail through runtime panics rather than LotusScript error codes.
- Reference: XPscript XPScriptRuntimeSource.cs and ReferenceRuntimeExtensionsSource.cs at the pinned reference commit.

## Batch 3 compatibility notes

- LeftB, RightB, MidB and InStrB use UTF-8 by current XPScriptExt policy, one-based byte positions, clamped counts, replacement decoding for incomplete UTF-8, and empty needle handling. Invalid 32-bit count conversions fail. Non-UTF-8 legacy LotusScript encodings remain pending.
- StrConv implements XPscript numeric modes 1/2/3 and string aliases upper/uppercase, lower/lowercase, proper/propercase. Unicode default casing and approximate title case are not full .NET CurrentCulture or LotusScript locale conversion parity. Other conversion flags remain pending.
- LSet/RSet implement XPscript function forms, using UTF-16 widths, zero-clamped negative widths, left/right truncation and space padding. LotusScript assignment-statement forms and fixed-length strings remain pending. Allocation caps and lossy isolated-surrogate handling remain as documented.
- Batch 3 positive and invalid-argument tests are part of the native regression suite.

## Batch 4: scalar type identity

- Runtime values now carry actual Byte/u8, Integer/i32, Long/i64, Single/f32, Double/f64, Boolean/bool and String payloads. Default values, assignments, conversions, ByVal/ByRef arguments and function returns preserve their scalar types. TypeName and DataType use XPscript's uppercase names and codes from XPScriptRuntimeSource.cs. Len and LenB return Integer per the reference.
- IsScalar is true for every currently supported value. Array, Object, Variant, Null and Empty semantics remain pending. IsNumeric accepts invariant floating-point text; full culture-sensitive .NET NumberStyles.Any behavior is pending.
- Unsuffixed integer literals use Integer when in range, otherwise Long. Integer arithmetic preserves explicit Long operands and widens overflow beyond Integer; mixed floating-point arithmetic still yields Double. Full reference expression promotion and literal suffix parity, Boolean numeric conversions, and structured runtime errors remain pending.
- Type inspection regression covers declarations, conversions, arithmetic, function results and ByRef/ByVal parameters.

## Batch 5: random numbers

- Rnd returns Double in [0,1). Rnd, Rnd() and Rnd(number) advance the same generator, matching XPscript's optional-argument behavior. Randomize, Randomize(seed), Randomize seed and Call Randomize(seed) reseed it; a seed is converted to signed 32-bit Integer. Randomize is a non-value statement in the catalog.
- Seeded subtractive algorithm targets the XPscript/.NET seeded model; tests check fixed vectors and repeated seeds. Full .NET seed-domain parity and LotusScript's alternative negative/zero argument rules remain pending. Automatic seeds do not promise .NET sequence compatibility. Not suitable for secrets, tokens or cryptographic purposes.

## Filesystem portability requirement

Implement file and environment functions against [the filesystem portability contract](docs/filesystem-portability.md). Do not mark filesystem parity complete until the native platform tests are verified on Linux, Windows and macOS.

## Batch 6: portable encoding

- Base64Encode/Decode and ToBase64/FromBase64 use standard padded Base64 with UTF-8 by default. Explicit UTF-8, UTF-16LE/BE, Latin-1 and ASCII aliases follow XPscript TextIoCompatibilityRuntimeSource.cs. BOM aliases do not emit a preamble for GetBytes-style conversions; future file streams need separate BOM handling. Unsupported named code pages fail explicitly. Invalid Base64 and invalid strict Unicode decoding fail at runtime.
- UrlEncode uses UTF-8 percent encoding and RFC 3986 unreserved characters; UrlDecode converts plus to space, decodes once and preserves malformed escapes. Exact .NET URI edge cases remain pending.
- XPscript's final FileSystemPortabilityPostProcessor rewrites Encoding.Default to Latin-1. XPScriptExt deliberately diverges by user decision: LenB, LeftB, RightB, MidB and InStrB use the program charset, as do omitted, empty and default charset selections. UTF-8 is the default when no Option Charset is specified. Explicit Latin-1 and ansi aliases remain available for charset-aware operations. Partial UTF-8 slices use U+FFFD replacement; full Base64 text decoding remains strict.
- Base64DecodeBinary awaits Byte arrays. Shared portable text codec helpers are reusable for file I/O but file handling and native Windows/macOS tests remain pending.

## Option Charset

Implemented program-level charset selection with compile-time validation and shared portable charset resolution, including Windows-1252 and ISO-8859-15. Explicit Base64 charsets override the program default. See docs/text-encoding.md. File I/O integration and native Windows/macOS tests remain pending.

## Task 7a: Variant, Null and Empty

Distinct V::Null and V::Empty, Variant declarations/parameters/results, CVar, IsNull, IsEmpty and IsUnknown. Default Variant is Empty; both values print as empty text, Null numeric conversions fail, direct typed Null targets are rejected by codegen, dynamic typed assignments fail at runtime. Variant arithmetic uses XPscript dynamic result rules for the supported operators. Explicit Empty is supported; Nothing remains reserved for future object references. Comparison/logical operators, exponentiation, Currency, Date, Array/List/Object, globals, Static and structured error diagnostics are pending. Reference: TypeCoercionRuntimeSource.cs and todo/done/null-empty-nothing-semantics.md at the pinned XPscript revision. Native regression tests cover scalar identity and propagation; full reference parity pending.

## Task 7b: Currency

XPscript uses CLR decimal (96-bit coefficient, scale 0..28), rather than LotusScript's legacy four-decimal storage. XPScriptExt implements checked decimal storage with the same coefficient/scale bounds, decimal literal spelling in Currency assignments/parameters/CCur, exact addition/subtraction/multiplication within intermediate limits, decimal division and ties-to-even rounding, invariant parsing/formatting, and DataType 6 / TypeName CURRENCY. Variant preserves the contained Currency type; existing XPscript-style dynamic arithmetic still converts to Double. Explicit Double/Single conversions and existing Double-returning math functions are not decimal arithmetic. Checked i128 intermediates can reject some extreme valid CLR decimal operations; full CLR precision/rounding, locale parsing and reference parity remain pending. No new dependency. Native regression tests cover decimals, rounding, overflow, conversions and ByVal/ByRef.

## Task 7c: Date

Date stores Gregorian calendar date/time in milliseconds from year 1 through 9999, with the XPscript default of 0001-01-01. CDate, CDat and CVDate support OLE Automation serials, numeric strings, Empty and invariant ISO date/time text. CDbl converts Date to an OLE Automation serial with its negative-fraction convention. IsDate checks Date values and supported text. DataType 7 and TypeName DATE preserve identity in Variant and procedure arguments. ISO formatting is deterministic rather than locale-dependent. Null and invalid dates fail explicitly. Locale-dependent parsing, sub-millisecond precision, date comparisons and calendar arithmetic remain pending. Date/time functions are the next task. Reference: XPScriptRuntimeSource.cs, ReferenceRuntimeExtensionsSource.cs and AdvancedXPScriptTranspiler.cs at the pinned XPscript revision.

BOM-aware text input decoding is shared with the existing charset codecs. Base64 and byte-string functions retain exact payload semantics; file stream integration remains pending. See docs/text-encoding.md.

## Task 8a: Date and time functions

Now, Today, Date and Time use host-local time, with native 64-bit Linux/macOS localtime_r and Windows GetLocalTime adapters. DateNumber and TimeNumber normalize month/day and hour/minute/second offsets within the Date range. DateValue, TimeValue and the six component getters reuse BasicDate. TimeValue also accepts invariant time-only text. Linux tests verify an explicit TZ change, calendar boundaries, rollover, zero-argument syntax and invalid ranges. Native Windows/macOS adapter verification remains pending; locale-dependent text parsing and the remaining calendar functions are not complete. No new dependencies.

## Task 8b: Calendar functions

Implemented Week (canonical) and WeekOfYear (alias) as ISO 8601 week numbering, 1..53, Monday first, week 1 contains January 4. Gregorian leap years and ISO week-year transitions are handled across the Date range. Weekday, WeekdayName, MonthName, DateAdd, DateDiff, DatePart and Timer follow the pinned XPscript runtime's interval semantics; DatePart("ww") retains Sunday/FirstDay rather than ISO weeks. English names are invariant until locale support is implemented. DateAdd clamps month/year changes to the last valid day, uses ties-to-even integer rounding for calendar offsets and millisecond resolution for fractional time offsets. DateDiff counts calendar year/quarter/month boundaries and truncates other elapsed intervals toward zero. Invalid ranges and intervals fail. Timer uses the existing local clock. Full culture parity and native Windows/macOS verification remain pending.

Error inspection functions Err, Erl, Error and Error$ are registered in the API inventory. See docs/runtime-errors.md. The Error statement and error lookup function share the reference default-message catalog.

- [ ] `ErrFunc` — initial implementation; return original failing procedure name, reference parity pending.
- [ ] `ErrFile` — initial implementation; return original failing source file name, reference parity pending.

Initial array bounds and inspection functions LBound, UBound and IsArray are implemented and documented. Full reference parity remains pending.
