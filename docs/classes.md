# Class declarations

Task 18a supports module-level Class blocks with optional Public or Private visibility. Each field requires Public or Private and an explicit As clause. The compiler records visibility and resolves scalar, Variant and class field types. Class references use declaration indices, so a field can name its enclosing class or one declared later. No object is allocated by a declaration.

```vb
Option Declare
Public Class Node
    Public LabelText As String
    Private Sibling As Node
    Private ParentGroup As GroupInfo
End Class

Private Class GroupInfo
    Public FirstNode As Node
End Class

Sub Main()
    Print "OK"
End Sub
```

Expected output is `OK`. Duplicate fields and class names are case-insensitive errors. Classes and Types share a type-name namespace. Recursive Type values remain invalid.

Instance variables, Set, New, member access, methods, properties and lifecycle behavior are outside this declaration milestone. See the [object model design](recursive-type-class-design.md).
