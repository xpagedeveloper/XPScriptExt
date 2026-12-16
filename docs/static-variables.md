# Static procedure variables

Use `Static name As type` or `Static name(bounds) As type` at procedure level. Scalars, fixed arrays and dynamic arrays retain their values between calls, including recursive calls. Each procedure owns its own slots, initialized once on first entry. Normal Dim locals retain their existing behavior. ByRef uses ordinary scalar or array-element aliases. Fixed bounds are compile-time expressions using module constants.

References: [HCL Dim statement](https://help.hcl-software.com/dom_designer/10.0.1/basic/LSAZ_DIM_STATEMENT.html), [XPscript Variant static fixture](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/samples/variant-global-static-empty.xps).

Initial scope excludes Static Sub/Function modifiers, declarations inside structured blocks, procedure-local constant array bounds and shadowing of module symbols. Full reference parity remains pending.

```xps
Option Declare
Const upper = 2

Sub Main()
    Call Counter()
    Call Counter()
    Call Other()
    Call Other()
    Call Recursive(3)
    Call Recursive(1)
    Call SavedArrays()
    Call SavedArrays()
    Print NextValue()
    Print NextValue()
End Sub

Sub Counter()
    Static stored As Variant
    Dim fresh As Long
    If IsEmpty(stored) Then
        stored = 73
    Else
        stored = stored + 1
    End If
    fresh = fresh + 1
    Print stored
    Print fresh
End Sub

Sub Other()
    Static stored As Long
    Call Increment(stored)
    Print stored
End Sub

Sub Increment(value As Long)
    value = value + 1
End Sub

Sub Recursive(ByVal depth As Integer)
    Static visits As Long
    visits = visits + 1
    If depth > 1 Then
        Call Recursive(depth - 1)
    Else
        Print visits
    End If
End Sub

Sub SavedArrays()
    Static fixed(1 To upper) As Long
    Static dynamicValues() As Long
    On Error Resume Next
    fixed(1) = fixed(1) + 1
    If fixed(1) = 1 Then
        ReDim dynamicValues(1 To 2)
        dynamicValues(2) = 10
    End If
    Call Increment(dynamicValues(2))
    Print fixed(1)
    Print dynamicValues(2)
End Sub

Function NextValue() As Long
    Static value As Long
    value = value + 1
    NextValue = value
End Function
```

Expected output:

```text
73
1
74
1
1
2
3
4
1
11
2
12
1
2
```
