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

Initial migrated errors cover scalar numeric conversion, typed assignment, integer and floating arithmetic, Currency arithmetic/conversion, Date conversion, invalid Boolean conditions, zero For step and Return without GoSub (code 5). Other existing validators still panic and are not yet script-recoverable. On Error GoTo and numbered handler selection are implemented. Resume is implemented; Err, Error() / Error$ and Erl remain pending. Source file paths and complete runtime error normalization remain pending.

Reference: XPscript CoreCompatibilityRuntimeSource.cs and ExtendedCompatibilityRuntimeSource.cs (error normalization) at the pinned reference revision. Error code mappings follow the reference where available.

## Procedure-local handlers

```vb
Sub Main()
    On Error GoTo Handler
    Error 123, "expected"
    On Error GoTo 0
    Exit Sub
Handler:
    Print "caught"
End Sub
```

On Error GoTo label installs a general handler. On Error number GoTo label installs a handler for a specific error number and takes precedence over the general handler. On Error number GoTo 0 removes that specific handler; On Error GoTo 0 disables all handlers. Handler state belongs to each procedure invocation, including recursive calls. A handler does not catch errors raised while it is active; such errors propagate to the caller. Only typed script errors are dispatched. Resume clears the active state and resumes execution. Unknown labels are rejected at compile time. See XPscript CoreControlRuntimeSource.cs and CoreCompatibilityTranspiler.cs.

## Resume and automatic continuation

On Error Resume Next clears existing handlers and automatically continues after a failed statement. Resume (or Resume 0) retries the faulting statement in the handling procedure; Resume Next continues after it; Resume label transfers to a procedure-local label. A failed called procedure unwinds, and retry or skip applies to the caller's failing call statement. Failed condition/header evaluation skips the complete If or loop on Resume Next. Errors in the body skip only the failing statement. A failed post-test Loop condition exits the loop. The saved continuation preserves active block locals, counted-loop state and GoSub frames. Procedure-level changes and other completed side effects remain visible. Resume without a pending continuation raises error 20. On Error GoTo 0 and On Error Resume Next discard pending continuations. These semantics are explicitly tested; broader reference parity remains pending.
