# Native Lists

Declare procedure-local lists with `Dim name List As type`. Each list begins empty. Indexed assignment inserts or updates a string tag; indexed reads retrieve a value. The native runtime uses a standard-library HashMap and a separate insertion-order vector, following the reference [XPScriptListRuntimeSource.cs](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/src/XPScript.Compiler/XPScriptListRuntimeSource.cs). Average lookup and insertion cost is constant. Existing scalar coercion is reused; Variant elements preserve Null and Empty. A missing tag raises script error 9. Tags use existing invariant text conversion and exact string equality; XPscript uses current-culture conversion and comparison. Locale parity and reference error mapping remain unverified.

IsElement(name(tag)) tests key presence independently of the stored value. Erase name(tag) removes one key, with missing keys treated as a no-op. Erase name clears all entries and insertion order. Removing and reinserting a tag appends it to the insertion order. Whole-list values, ForAll, ListTag, ByRef element aliases, module and static lists remain pending. Nested collection values are rejected to prevent ownership cycles. Current scope is local declarations, indexed access, membership and removal.

```xps
Option Declare
Sub Main()
    Dim users List As String
    Dim numbers List As Long
    Dim items List As Variant
    Dim key As String
    key = "admin"
    users(key) = "Fredrik"
    users("guest") = "Guest"
    users(key) = "Changed"
    Print users("admin")
    Print users("guest")
    numbers(7) = 40
    numbers("7") = numbers(7) + 2
    Print numbers("7")
    items("empty") = Empty
    items("null") = Null
    Print IsEmpty(items("empty"))
    Print IsNull(items("null"))
    Call Managed()
    Call Managed()
End Sub
Sub Managed()
    On Error Resume Next
    Dim values List As Long
    Print values("missing")
    Print Err()
    values("missing") = 3
    Print values("missing")
End Sub
```

Expected output:

```text
Changed
Guest
42
True
True
9
3
9
3
```
