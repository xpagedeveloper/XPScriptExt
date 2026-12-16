# User-defined Types

Declare a named value type at module scope before using it. Field names and type names are case-insensitive. Public and Private Type use the current single-module visibility model. Fields have the existing scalar defaults, including Empty for Variant. Member access uses dot syntax and resolves the declared field at compile time. Assignment between matching Type values produces independent field storage; ByRef parameters alias the original value or field. Explicit ByVal declarations and call-site ByVal expressions pass one owned copy. Local, module and static slots use the existing initialization and lifetime rules. Typed Function results use value semantics.

Reference: [XPscript UdtValueSemanticsPreprocessor.cs](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/src/XPScript.Compiler/UdtValueSemanticsPreprocessor.cs), [type-value-copy.xps](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/samples/type-value-copy.xps). The native implementation uses an owned field vector, rather than generated managed reference wrappers. Field aliases reference the owning slot and field index.

```xps
Type PersonInfo
    Name As String
    Age As Integer
End Type

Sub Main()
    Dim first As PersonInfo
    Dim second As PersonInfo

    first.Name = "Alice"
    first.Age = 40

    second = first

    first.Name = "Changed"
    first.Age = 99

    Print "FIRST=" & first.Name & ":" & CStr(first.Age)
    Print "SECOND=" & second.Name & ":" & CStr(second.Age)
End Sub
```

Expected output:

```text
FIRST=Changed:99
SECOND=Alice:40
```

Initial scope: scalar fields only. Variant fields accept scalar values, not collection or Type values. Nested Types, array fields, arrays/lists of Type, Type values stored in Variant, Type inspection, classes, Set and object lifecycle are not implemented. Unsupported declarations and member paths fail explicitly. The source fixture above is copied from the pinned reference; the expected output is source-derived. Reference execution parity and native Windows/macOS tests remain pending.
