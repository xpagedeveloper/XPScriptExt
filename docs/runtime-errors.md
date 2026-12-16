# Structured runtime errors

```vb
Sub Main()
    Error 123, "expected-error"
End Sub
```

The Error statement evaluates its number as a checked signed 32-bit Integer. An omitted or Empty description selects the XPscript default text; an explicit String is retained, including the empty string. Standard messages include 5 (Invalid procedure call), 6 (Overflow), 9 (Subscript out of range), 11 (Division by zero), 13 (Type mismatch), 53 (File not found), 55 (File already open), and 62 (Input past end of file). Unknown numbers use XPScript error followed by the number.

A typed ScriptError contains the number, description, procedure and physical source line. Each invocation has a source frame that restores the caller's location when it returns or unwinds. Direct statements, condition evaluations, loop headers, post-test Loop lines and native CFG nodes maintain source locations. An unhandled script error produces a diagnostic such as:

    XPScript error 123 at main:2: expected-error

The process exits with status 1. No Rust panic hook output is produced for typed script errors.

The runtime uses Rust's native unwinding to transport explicitly created ScriptError values across Function/Sub calls. The catch_script boundary exposes them as Result. It does not interpret panic messages or convert arbitrary Rust failures to catchable script errors. This keeps the current direct native code generator and allows future per-statement CFG handler boundaries without changing all procedure signatures. Native unwind support is required.

Initial migrated errors cover scalar numeric conversion, typed assignment, integer and floating arithmetic, Currency arithmetic/conversion, Date conversion, invalid Boolean conditions, zero For step and Return without GoSub (code 5). Other existing validators still panic and are not yet script-recoverable. On Error, Resume, Err, Error() / Error$ and Erl are not implemented in this task. Source file paths and complete runtime error normalization remain pending.

Reference: XPscript CoreCompatibilityRuntimeSource.cs and ExtendedCompatibilityRuntimeSource.cs (error normalization) at the pinned reference revision. Error code mappings follow the reference where available.
