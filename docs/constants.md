# Constants

Module and procedure-local scalar constants use `Const name [As type] = expression`. Initializers accept scalar literals, earlier constants and unary and binary operators. Evaluation takes place during compilation; overflow and division by zero are compile errors. Explicit scalar conversions reuse native runtime semantics, including Currency and Date.

Module constants are visible unless shadowed by a local declaration. Duplicate local declarations, including conflicts with parameters, are rejected. See [Name resolution](name-resolution.md). Constants have no mutable storage; ByRef calls receive a temporary copy.

See the [XPscript reference fixture](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/samples/const-statements.xps). Calls, Null, Empty, Variant constants and full reference parity remain pending. The local-clock implementation is unchanged and excluded from the compiler evaluator.

```xps
Const baseValue As Integer = 42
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
    Const calculated = (answer + 8) * 2
    Const negative = -5
    Const decimalValue As Currency = 0.1 + 0.2
    Print calculated
    Print negative
    Print decimalValue
    Print baseValue
    Call ShowBase()
End Sub
Sub Change(value As Integer)
    value = 0
End Sub
Sub ShowBase()
    Print baseValue
End Sub
```

Expected output:

```text
42
42
hello
True
2147483648
100
-5
0.3
42
42
```
