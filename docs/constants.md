# Constants

Initial module and procedure-local scalar constants use `Const name [As type] = expression`.
Integer, Long, Double, String and Boolean literals support inference. Explicit Byte,
Integer, Long, Single, Double, String and Boolean declarations accept matching
literal categories with range checks. An inferred constant may alias an earlier
constant. Constants have no mutable storage; ByRef calls receive a temporary copy.

See [XPscript reference fixture](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/samples/const-statements.xps).
Module constants are visible in every procedure, and may refer to earlier module constants. Duplicate names, including conflicts with parameters and local variables, are rejected in this initial implementation. Constant expressions, additional conversions, shadowing compatibility and reference parity are pending.

```xps
Sub Main()
    Const answer As Integer = 42
    Const greeting = "hello"
    Const flag = True
    Const wide = 2147483648
    Call Change(answer)
    Print answer
    On Error Resume Next
    Const aliasValue = answer
    Print aliasValue
    Print greeting
    Print flag
    Print wide
End Sub
Sub Change(value As Integer)
    value = 0
End Sub
```

Expected output:

```text
42
42
hello
True
2147483648
```

Initializers accept earlier constants and scalar unary and binary operators. Evaluation takes place during compilation; overflow and division by zero are compile errors. Explicit scalar conversions reuse native runtime semantics, including Currency and Date. Calls, Null, Empty and Variant constants remain unsupported. The local-clock implementation is unchanged and excluded from the compiler evaluator.
