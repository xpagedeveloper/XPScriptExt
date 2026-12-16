# Native jump control flow

The next compiler milestones are structured errors, On Error GoTo, On Error Resume Next, Resume and error inspection. Select Case and remaining library expansion follow these milestones.

```vb
Sub Main()
    GoSub Worker
    GoTo Done
Worker:
    Print "called"
    Return
Done:
    Print "done"
End Sub
```

Labels are case-insensitive, named, procedure-local and placed on a separate line at procedure scope. Duplicate and unknown labels are compile-time errors. GoTo transfers control without saving a return address. GoSub saves the next statement on a procedure-invocation-local continuation stack; Return resumes at that location. Nested GoSub and recursive Function/Sub invocations have independent continuation state. Return with an empty stack fails at runtime. Exit Sub and Exit Function terminate the procedure.

Jumps may originate inside If, For, While and Do blocks. GoSub preserves active nested local values and counted-loop iterator state while sharing procedure-level variables. Jumping into structured blocks is rejected because it could bypass initialization. Numeric labels and labels within structured blocks remain unsupported. Declarations in jump procedures have allocated default slots at entry; executing Dim initializes its slot. Static name visibility remains lexical.

The compiler builds explicit native CFG nodes and edges for procedures using labels or arbitrary jumps. It emits a Rust dispatch loop with compiled match arms, not a bytecode interpreter. Ordinary procedures retain direct native Rust statements. Each node retains a physical source line for future error reporting. The existing scalar, date, encoding and operator runtime remains shared.

Return without GoSub now raises a typed script error; see runtime-errors.md. Handler and resume edges are the next tasks. Full XPscript reference parity and native Windows/macOS verification of this feature remain pending.
