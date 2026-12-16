# Module state

A scalar `Dim name As type` declaration outside a procedure creates one persistent slot per native program execution. Procedures share the slot, including recursive calls, direct lowering and control-flow graph lowering. ByRef parameters alias the slot. New program executions start with the normal scalar defaults. Module arrays, name shadowing and full reference parity remain pending.

```xps
Option Declare
Dim counter As Long
Dim labelText As String
Dim total As Currency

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
```
