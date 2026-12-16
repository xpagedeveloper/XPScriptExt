# Name resolution

Local declarations take precedence over module variables and constants. Parameters and static declarations have procedure scope; ordinary Dim and Const retain the existing declaration-order and lexical-block visibility. Names are case-insensitive. Duplicate local declarations remain errors, including conflicts with parameters or function result names. A shadowing scalar does not retain the hidden module array's metadata; a shadowing variable does not retain the hidden module constant's compile-time value. ByRef aliases target the visible slot. Module storage remains intact.

References: [HCL scope of declarations](https://help.hcl-software.com/dom_designer/11.0.1/basic/LSAZ_SCOPE_OF_DECLARATIONS.html), [HCL user-defined constants](https://help.hcl-software.com/dom_designer/12.0.0/basic/LSAZ_USERDEFINED_CONSTANTS.html), pinned XPscript [ModuleGlobalsPreprocessor](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/src/XPScript.Compiler/ModuleGlobalsPreprocessor.cs) and [CoreCompatibilityTranspiler](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/src/XPScript.Compiler/CoreCompatibilityTranspiler.cs). XPscript generates separate module and static fields but rewrites module array uses without checking local shadowing. XPScriptExt resolves visible symbols instead of reproducing that limitation. Reference execution parity, ordinary local procedure-wide hoisting and shadowing of existing non-module local symbols are outside this increment.

```xps
Option Declare
Dim counter As Long
Dim items(2) As Long
Const limit = 7
Const labelText = "module"

Sub Main()
    counter = 10
    items(1) = 20
    Call LocalValues()
    Call Managed()
    Call Parameter(counter)
    Call ArrayParameter(items)
    Call Persistent()
    Call Persistent()
    Call LocalConstant()
    Print counter
    Print items(1)
    Print limit
    Print labelText
End Sub

Sub LocalValues()
    Dim counter As String
    Dim items As Long
    Dim limit As Long
    counter = "local"
    items = 3
    limit = 4
    Print counter
    Print items
    Print limit
End Sub

Sub Managed()
    On Error Resume Next
    Print counter
    Dim counter As Long
    counter = 5
    Print counter
    If True Then
        Dim items As Long
        items = 6
        Print items
    End If
    Print items(1)
End Sub

Sub Parameter(ByVal counter As Long)
    counter = counter + 1
    Print counter
End Sub

Sub ArrayParameter(items() As Long)
    items(1) = items(1) + 1
End Sub

Sub Persistent()
    Static counter As Long
    Static labelText As String
    Const limit = 2
    Static values(limit) As Long
    counter = counter + 1
    labelText = labelText & "x"
    values(0) = values(0) + 1
    Print counter
    Print labelText
    Print UBound(values)
    Print values(0)
End Sub

Sub LocalConstant()
    Const counter = 99
    Const limit = 8
    Print counter
    Print limit
End Sub
```

Expected output:

```text
local
3
4
10
5
6
20
11
1
x
2
1
2
xx
2
2
99
8
10
21
7
module
```
