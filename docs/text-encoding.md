# Text encoding and Option Charset

XPScriptExt uses UTF-8 without BOM by default on Linux, Windows and macOS. This differs deliberately from XPscript's legacy Latin-1 default.

Use a quoted, case-insensitive charset name at the top of a source program, before procedures. Option Declare can appear before or after it. Only one Option Charset is allowed.

```vb
Option Declare
Option Charset "iso-8859-1"

Sub Main()
    Print LenB("ÅÄÖ")
    Print Base64Encode("å")
    Print Base64Encode("å", "utf-8")
End Sub
```

The example outputs 3, 5Q== and w6U=. Source files default to UTF-8 and may contain a UTF-8 BOM. UTF-16LE/BE source files are accepted when identified by their BOM. Internal strings remain Unicode.

| Charset | Accepted names |
|---|---|
| UTF-8 | utf-8, utf8, default, empty |
| ISO-8859-1 | iso-8859-1, iso8859-1, latin-1, latin1, ansi |
| Windows-1252 | windows-1252, windows1252, cp1252, 1252 |
| ISO-8859-15 | iso-8859-15, iso8859-15, latin-9, latin9 |
| ASCII | ascii, us-ascii |
| UTF-16LE | utf-16, utf16, unicode, utf-16le |
| UTF-16BE | utf-16be |

Existing UTF-8 and UTF-16 BOM/no-BOM aliases are accepted; byte functions and Base64 do not emit a BOM. The shared text-input decoder detects BOMs; file-specific stream and output-preamble integration remains to be implemented.

LenB, LeftB, RightB, MidB and InStrB count or slice encoded bytes using the selected charset. Positions start at one. Partial UTF-8/UTF-16 character slices use U+FFFD. Len, Left, Right and Mid retain their existing character semantics. Base64Encode/Decode and ToBase64/FromBase64 use the program charset when omitted, empty or "default"; an explicit concrete charset overrides it. URL encoding remains UTF-8. Legacy single-byte encoders replace unrepresentable characters with '?'; Windows-1252 preserves undefined C1 slots for deterministic round-trip. Invalid UTF-8/UTF-16 Base64 text decode is an error. Unknown names fail at compile time in the directive and at runtime for explicit dynamic charset arguments.

Future text file APIs must use the program charset by default and honor explicit overrides. Binary I/O must not transcode data. No arbitrary OS code-page discovery is supported yet. Native Windows and macOS verification remains pending.

## Byte order marks

At the start of a complete text input, the shared decoder recognizes UTF-8 (EF BB BF), UTF-16LE (FF FE) and UTF-16BE (FE FF) BOMs. The detected charset takes precedence over the fallback. Without a BOM, source input uses strict UTF-8. UTF-32 BOMs are recognized and rejected explicitly, before checking UTF-16. Malformed Unicode produces an error; no implicit Latin-1 fallback is used. Only one leading preamble is removed, and embedded U+FEFF is preserved. The compiler's compile, run and validate commands share this decoder. The Option Charset directive controls runtime text conversion, not source-file decoding.

Future text file readers must reuse this behavior with their resolved fallback charset. UTF-8 output has no BOM unless explicitly requested. Binary I/O, Base64 payloads, URL codecs and byte-string slices must not strip BOM bytes or U+FEFF. File stream integration and native Windows/macOS verification remain pending.
