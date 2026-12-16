# Module state

A `Dim name As type`, `Public name As type` or `Private name As type` declaration outside a procedure creates one persistent slot per native program execution. Fixed and dynamic array forms and `name List As type` also accept these declaration keywords. Public and Private share the same visibility inside the current single-module compiler; cross-module visibility and procedure visibility modifiers remain unsupported. Procedures share the slot, including recursive calls, direct lowering and control-flow graph lowering. ByRef scalar parameters and element aliases use existing slot semantics.

Module arrays support fixed and dynamic declarations, indexed access, ReDim, ReDim Preserve and Erase. Fixed bounds must be constant expressions and are checked at compile time. Module lists support indexed operations, IsElement, Erase, ListCount, ForAll and typed parameters; see [Native Lists](lists.md). Module slots are initialized in declaration order before the selected entry procedure, with allocation failures reported as typed script errors. New executions start with fresh state. Local declarations may shadow module variables and constants. See [Name resolution](name-resolution.md). Main takes precedence over Initialize when both exist; otherwise Initialize is an alternative zero-argument Sub entry point. See [Reference state parity](reference-state-parity.md) for the pinned reference fixtures and remaining differences.

```xps
Option Declare
Dim counter As Long
Dim labelText As String
Dim total As Currency
Const upper = 2
Dim fixed(1 To upper) As Long
Dim dynamicValues() As Long

Sub Main()
    Print counter
    Print Len(labelText)
    Call Increment()
    Call Increment()
    Print counter
    Call Change(counter)
    Print counter
    Call Worker()
    Print counter
    Print total
    Print labelText
    Call Recurse(3)
    Print counter
    Call AllocateArrays()
    Call Change(fixed(1))
    Call ModifyArrays()
    Print fixed(1)
    Print dynamicValues(2)
    Print UBound(dynamicValues)
    Erase fixed
    Print fixed(1)
    Erase dynamicValues
    On Error Resume Next
    Print dynamicValues(2)
    Print Err()
End Sub

Sub Increment()
    counter = counter + 1
End Sub

Sub Change(value As Long)
    value = value + 10
End Sub

Sub Worker()
    On Error Resume Next
    counter = counter + 1
    total = 0.1 + 0.2
    labelText = "shared"
End Sub

Sub Recurse(ByVal depth As Integer)
    If depth > 0 Then
        counter = counter + 1
        Call Recurse(depth - 1)
    End If
End Sub

Sub AllocateArrays()
    fixed(1) = 5
    ReDim dynamicValues(1 To 2)
    dynamicValues(2) = 7
End Sub

Sub ModifyArrays()
    On Error Resume Next
    ReDim Preserve dynamicValues(1 To 3)
    dynamicValues(2) = dynamicValues(2) + 1
End Sub
```

Expected output:

```text
0
0
2
12
13
0.3
shared
16
15
8
3
0
9
```
