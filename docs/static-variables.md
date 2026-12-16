# Static procedure variables

Use `Static name As type`, `Static name(bounds) As type` or `Static name List As type` in a procedure, including inside structured blocks. Static names have procedure scope, even when the declaring block is not entered. Scalars, fixed arrays, dynamic arrays and lists retain their values between calls, including recursive calls. Each procedure owns its own slots, initialized once on first entry. Normal Dim locals retain their existing behavior in non-static procedures. In a Static Sub or Static Function, local Dim declarations use the same persistent slots as individual Static declarations. Parameters and function results retain their per-call behavior. ByRef uses ordinary scalar, array-element or list-element aliases. See [Native Lists](lists.md). Fixed bounds are compile-time expressions using module constants and earlier procedure-level constants. Earlier constants in the enclosing lexical scope can be used; later constants and constants in unrelated blocks are not visible to static bounds.

References: [HCL Dim statement](https://help.hcl-software.com/dom_designer/10.0.1/basic/LSAZ_DIM_STATEMENT.html), [XPscript Variant static fixture](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/samples/variant-global-static-empty.xps).

Static declarations may shadow module symbols for the entire procedure. See [Name resolution](name-resolution.md). Full reference parity remains pending. The pinned XPscript reference discovers static locals across the whole body in [CoreCompatibilityTranspiler.cs](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/src/XPScript.Compiler/CoreCompatibilityTranspiler.cs) (DiscoverStaticLocals, TransformCoreLine, RewriteStaticNames). XPScriptExt follows procedure scope and declaration removal, but retains checked fixed array allocation rather than the reference's dynamic static array descriptor.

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
    Const lower = 1
    Const localUpper As Long = upper + lower
    Static fixed(lower To localUpper) As Long
    Static dynamicValues() As Long
    On Error Resume Next
    fixed(1) = fixed(1) + 1
    If fixed(1) = 1 Then
        ReDim dynamicValues(1 To 2)
        dynamicValues(2) = 10
    End If
    Call Increment(dynamicValues(2))
    Print fixed(1)
    Print UBound(fixed)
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
3
11
2
3
12
1
2
```

## Static procedure modifiers

See [HCL Sub](https://help.hcl-software.com/dom_designer/10.0.1/basic/LSAZ_SUB_STATEMENT.html) and [HCL Function](https://help.hcl-software.com/dom_designer/11.0.1/basic/LSAZ_FUNCTION_STATEMENT.html). The initial implementation retains explicit local declarations, not parameter or result slots.

```xps
Option Declare
Const upper = 2

Sub Main()
    Dim argument As Long
    argument = 5
    Call Count(argument)
    Call Count(argument)
    Print argument
    Print NextValue(3)
    Print NextValue(1)
    Print MaybeResult(True)
    Print MaybeResult(False)
    Call Arrays()
    Call Arrays()
End Sub

Static Sub Count(ByVal input As Long)
    Dim counter As Long
    Static extra As Long
    counter = counter + 1
    extra = extra + 2
    input = input + 1
    Print counter
    Print extra
    Print input
End Sub

Static Function NextValue(ByVal depth As Integer) As Long
    Dim visits As Long
    visits = visits + 1
    If depth > 1 Then
        NextValue = NextValue(depth - 1)
    Else
        NextValue = visits
    End If
End Function

Static Function MaybeResult(ByVal assignResult As Boolean) As Long
    If assignResult Then
        MaybeResult = 42
    End If
End Function

Static Sub Arrays()
    Const lower = 1
    Const localUpper = upper + lower
    Dim fixed(lower To localUpper) As Long
    Dim dynamicValues() As Long
    On Error Resume Next
    fixed(1) = fixed(1) + 1
    If fixed(1) = 1 Then
        ReDim dynamicValues(1 To 2)
        dynamicValues(2) = 10
    End If
    dynamicValues(2) = dynamicValues(2) + 1
    Print fixed(1)
    Print UBound(fixed)
    Print dynamicValues(2)
End Sub
```

Expected output:

```text
1
2
6
2
4
6
5
3
4
42
0
1
3
11
2
3
12
```

## Nested declarations

```xps
Option Declare
Sub Main()
    Call Direct(False)
    Call Direct(True)
    Call Direct(True)
    Call Managed()
    Call Managed()
End Sub

Sub Direct(ByVal enterBlock As Boolean)
    Print counter
    If enterBlock Then
        Static counter As Long
        counter = counter + 1
        Const upper = 2
        Static saved(upper) As Long
        saved(0) = saved(0) + 10
    End If
    Print counter
    Print saved(0)
End Sub

Static Sub Managed()
    On Error GoTo Handler
    If True Then
        Dim counter As Long
        counter = counter + 1
        If counter = 1 Then
            Error 71
        End If
        counter = counter + 10
    End If
    Print counter
    Exit Sub
Handler:
    counter = counter + 100
    Resume Next
End Sub
```

Expected output:

```text
0
0
0
0
1
10
1
2
20
111
122
```
