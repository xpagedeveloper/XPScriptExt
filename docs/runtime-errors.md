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

Initial migrated errors cover scalar numeric conversion, typed assignment, integer and floating arithmetic, Currency arithmetic/conversion, Date conversion, invalid Boolean conditions, zero For step and Return without GoSub (code 5). The remaining user-facing builtin validations now raise typed errors. Unexpected native invariants and failures remain outside the recoverable script-error model. On Error GoTo and numbered handler selection are implemented. Resume and Err, Error() / Error$ and Erl are implemented. Source file paths and complete runtime error normalization remain pending.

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

On Error GoTo label installs a general handler. On Error number GoTo label installs a handler for a specific error number and takes precedence over the general handler. On Error number GoTo 0 removes that specific handler; On Error GoTo 0 disables all handlers. Handler state belongs to each procedure invocation, including recursive calls. A handler does not catch errors raised while it is active; such errors propagate to the caller. Only typed script errors are dispatched. Script input validation uses numbered typed errors; unexpected Rust failures are not swallowed. Resume clears the active state and resumes execution. Unknown labels are rejected at compile time. See XPscript CoreControlRuntimeSource.cs and CoreCompatibilityTranspiler.cs.

## Resume and automatic continuation

On Error Resume Next clears existing handlers and automatically continues after a failed statement. Resume (or Resume 0) retries the faulting statement in the handling procedure; Resume Next continues after it; Resume label transfers to a procedure-local label. A failed called procedure unwinds, and retry or skip applies to the caller's failing call statement. Failed condition/header evaluation skips the complete If or loop on Resume Next. Errors in the body skip only the failing statement. A failed post-test Loop condition exits the loop. The saved continuation preserves active block locals, counted-loop state and GoSub frames. Procedure-level changes and other completed side effects remain visible. Resume without a pending continuation raises error 20. On Error GoTo 0 and On Error Resume Next discard pending continuations. These semantics are explicitly tested; broader reference parity remains pending.

## Error inspection

Err or Err() returns the last captured error number. Erl or Erl() returns its physical source line, preserving the original failing procedure's line across calls. Error(), Error$, and Error$() return the current description. Error(number) and Error$(number) return default messages without changing the captured state. Before capture, Err/Erl are zero and the description is empty. Explicit Resume clears these values. Automatic On Error Resume Next retains them until another error is captured or explicit Resume clears them. Disabling handlers does not erase the last captured error.

Input validation now uses typed errors for invalid arguments (5), numeric overflow (6), division by zero (11), and invalid conversion/encoding (13). This normalizes previously panicking string, encoding, date, math and random input checks without interpreting arbitrary panic messages. The existing allocation caps remain in place. Exact .NET exception/HResult parity and future filesystem/object errors require further compatibility testing. See the regression fixtures in examples/error-inspection.xps and tests/error_inspection.rs.

ErrFunc() returns the declaration spelling of the original failing Function or Sub. ErrFile() returns the original source file's basename, including its extension. Erl reports the physical line within that file, not the expanded program line. Both String functions return an empty string when no error is captured. Pathless in-memory compilation has no file name. Explicit Resume clears the stored origin with the rest of the error state. See source-includes.md.
