# Parameter copying

Default scalar parameters are ByRef. Use ByVal in the declaration or wrap a procedure argument in ByVal(expression) to pass a copy. Both forms together, or nested wrappers, select one copy path. The expression is evaluated once. A copied scalar uses owned value semantics; a copied array or list has independent storage, including bounds or insertion order. Variant copies preserve the contained scalar or array type. Copies do not modify the caller's original values. Collection elements cannot contain nested collections yet; future object types require a defined copy operation. Explicit ByVal collection copying intentionally differs from the pinned XPscript collection parameter lowering.

```xps
Sub Change(value As String)
    value = "changed"
End Sub
Sub ChangeCopy(ByVal value As String)
    value = "changed"
End Sub
Sub Main()
    Dim value As String
    value = "original"
    Call Change(ByVal(value))
    Print value
    Call ChangeCopy(ByVal(value))
    Print value
    Call Change(value)
    Print value
End Sub
```

Expected output:

```text
original
original
changed
```

ByVal(expression) is an argument modifier for user-defined procedures, not an ordinary builtin. Using it outside a procedure argument, or giving it zero or multiple arguments, is rejected.
