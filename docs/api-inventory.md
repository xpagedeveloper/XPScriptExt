# Machine-readable API inventory

The original XPscript VS Code extension is generated from reference docs, not runtime reflection. [generate-catalog.mjs](https://github.com/xpagedeveloper/XPScript-visual-code-plugin/blob/main/scripts/generate-catalog.mjs) scans top-level Markdown tables with Member/Command and Syntax columns, takes parameters and description, infers owner/kind, deduplicates qualified names case-insensitively and writes src/generated/apiCatalog.ts. Its npm generate:catalog pipeline augments the catalog, synchronizes public APIs, incorporates Astro docs and parameter help, and filters removed APIs. Snippets are generated separately from .xps files. XPscript also validates docs with scripts/validate-intellisense-api-docs.ps1; docs/intellisense-api-reference.md requires five columns (Member, Syntax, Parameters, Description, Example). Its compiler symbol catalog supports a narrower compiler-owned machine interface.

For XPScriptExt, src/builtins.rs is the initial source of truth for implemented builtin signatures, arity checks and IntelliSense metadata. It emits editor-shaped JSON using:

    xpscriptext symbols --result-format json
    xpscriptext symbols --search mid --result-format json

Fields: name, qualifiedName, kind, syntax, parameters, description, returnType, writable, source, section, minArgs, maxArgs, status, documentation. Only registered functions appear. Pending functions remain in BUILTINS-TODO.md; do not advertise unimplemented functions as working. No changes were made to XPscript or the VS Code plugin.

Next: define a versioned schema for overloads, typed parameters, defaults, source references, availability/targets and deprecation; export symbols/describe in the original machine-interface envelope; connect a future editor adapter. The current JSON is editor-shaped, not a drop-in replacement for the XPscript machine interface.

Extended string functions use the same registry and JSON export. Byte-based functions document UTF-8 offsets and decoding; scalar alignment documents UTF-16 width. Full locale and statement syntax parity remain tracked in BUILTINS-TODO.md.

Type inspection functions are exported with XPscript return types. Len/LenB metadata now reflects Integer return types. Scalar identity is represented by distinct runtime variants, not inferred from textual values.

Randomize is exported as kind `keyword` with returnType `Void` and statement syntax; Rnd is a function. The registry rejects using a void builtin as an expression.

Encoding entries describe explicit charset support. Byte-string functions use the program charset, default UTF-8. Option Charset is exported separately as kind directive, with quoted charset syntax. Omitted, empty and default charset selections resolve to the program charset; explicit operation charsets override it. See text-encoding.md.

CVar returns Variant while retaining the contained runtime type; IsNull, IsEmpty and IsUnknown are Boolean functions. Null and Empty are language literals, not callable functions.

CCur returns Currency with runtime type code 6. The typed decimal representation retains up to 28 decimal places, subject to the 96-bit coefficient bound. See BUILTINS-TODO.md for range/precision limitations.

CDate, CDat and CVDate return Date (runtime type code 7). IsDate returns Boolean. CDbl supports the Date-to-OLE Automation conversion. Date parsing currently supports invariant ISO text, not all culture-specific formats.

The initial date/time entries return Date or Integer and include zero-argument Now/Today/Date/Time. DateNumber and TimeNumber accept normalized offsets; DateValue and TimeValue extract components. Local clock functions use the host time zone.

Week and WeekOfYear are Integer-returning ISO 8601 aliases. DatePart("ww") is intentionally distinct (Sunday/FirstDay). Calendar functions are exposed via the existing registry; names use invariant English until locale support is implemented.

The operator syntax is documented in docs/operators.md. Operators are language syntax, not callable built-ins; the function count is unchanged. Dedicated operator metadata is deferred until the language-symbol schema is expanded.

If, Then, ElseIf, Else and End If are control-flow syntax, not callable built-ins. See docs/conditionals.md. Dedicated statement metadata remains part of the future language-symbol schema.

Loop keywords are documented in docs/loops.md. They are language syntax, not built-in functions; the registered function count remains unchanged.

Named labels, GoTo, GoSub and Return are language statements documented in docs/control-flow.md. They do not change the built-in function count.

Error number [, description] is a statement (docs/runtime-errors.md). Error() lookup, Err, Error$ and Erl are now registered expression APIs. The Error statement remains separate syntax.

Error inspection metadata exposes Err and Erl as zero-argument Integer functions, Error and Error$ as String functions with an optional error-number lookup. All support the documented bare forms. Error$ is the supported dollar-suffixed keyword; general type suffixes are still pending.

Include is exported as a compile-time directive. ErrFunc and ErrFile are registered zero-argument String functions. See docs/source-includes.md for file-local error origin semantics.

## Individual reference pages

Each registered builtin has a dedicated Markdown page under [functions/](functions/README.md). The additive `documentation` field points to the repository-relative page. Include and Option Charset link to existing directive references. `docs/api.json` is the complete snapshot of the compiler-owned symbol catalog. No existing JSON fields were removed or renamed.

Regenerate on POSIX shells:

    cargo run --quiet -- symbols --result-format json > docs/api.json

PowerShell (UTF-8 without BOM):

    $json = cargo run --quiet -- symbols --result-format json
    [IO.File]::WriteAllText((Join-Path $PWD 'docs/api.json'), ($json -join "`n") + "`n", [Text.UTF8Encoding]::new($false))

CI checks snapshot equality, page coverage, signatures and native execution of all documented examples. The editor plugin remains read-only.

Select Case, Case, Case Else and End Select are exported as language keywords, separate from the 112 registered built-ins. Their arity fields refer to the grammar parameter (one expression or condition list), not callable function arguments. See [Select Case](select-case.md).

LBound, UBound and IsArray are registered built-ins with individual runnable references. Dim, ReDim, ReDim Preserve, Erase and Option Base are language entries linked to [arrays.md](arrays.md). The catalog also documents array-aware type inspection. Function count: 115; full symbol count: 126.

ForAll, End ForAll and Exit ForAll are language keywords linked to [arrays.md](arrays.md). The catalog contains 129 symbols and 115 registered built-ins. Array-valued calls use the existing function and procedure model.

Class-typed explicit ByVal parameters in instance methods use graph-aware copying, including sibling Function calls. This is language syntax, not a new callable builtin; docs/api.json and the registered builtin count remain unchanged. See classes.md for the copy contract and XPscript compatibility deviation. Linux native regression CI run 50488174367 passed.

Single Class inheritance uses the Extend declaration keyword and existing Set, New and TypeName semantics. TypeName reports concrete allocated Class identity. No callable builtin or catalog entry is added; docs/api.json remains unchanged. Linux CI run 50518646460 passed. See classes.md for restrictions.

Inherited Sub and Function resolution and Protected member visibility add no callable builtin or catalog entry. Linux CI run 50532903396 passed. See classes.md for static dispatch and visibility semantics.

Class Virtual and Override are language modifiers, not additional built-in APIs. Native Linux regression coverage verifies dispatch and override validation.

LenBP is registered as an Integer-returning scalar function. Text uses the program charset; numeric scalars use language storage widths. Targeted native regression tests passed; reference Type layout parity remains unverified.

LenC returns Integer and counts logical character columns with initial Thai and combining-mark coverage. Targeted native regression tests passed; full reference parity remains pending.

LeftC returns leading logical character columns using the shared LenC predicate. Targeted regression tests passed; full reference parity remains pending.

MidBP returns complete characters from a one-based byte offset within an optional byte count in the program charset. Targeted regression tests passed; full reference parity remains pending.

MidC returns logical character columns from a one-based column offset using the shared LenC predicate. Targeted regression tests passed; full reference parity remains pending.
RightBP returns trailing complete characters within a byte count in the program charset. Targeted regression tests passed; full reference parity remains pending.
RightC returns trailing logical character columns using the shared LenC predicate. Targeted regression tests passed; full reference parity remains pending.
UString repeats a Unicode scalar or integer Unicode code point. Targeted regression tests passed; full reference parity remains pending.
IsList returns True for declared List variables and False for scalars, arrays, Variant values, and Class references. Targeted regression tests passed; full reference parity remains pending.

Implode joins array elements using a delimiter via the shared Join implementation. Targeted regression tests passed; full reference parity remains pending.
