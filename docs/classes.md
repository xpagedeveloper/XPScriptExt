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

## Local instances

```vb
Option Declare
Class Counter
    Public Amount As Long
    Private Hidden As String
End Class
Sub Main()
    Dim first As Counter
    Dim second As Counter
    Set first = New Counter
    first.Amount = 7
    Set second = first
    second.Amount = 42
    Print first.Amount
    Set first = Nothing
    Print second.Amount
    Set first = New Counter
    Print first.Amount
End Sub
```

Output is 42, 42, then 0. Set shares the same field slots. Nothing is the initial state and releases only the assigned reference. New creates fresh default fields. Reading or writing through Nothing raises script error 91. Private fields and incompatible assignments fail compilation.

Procedure-level Class variables retain their handles across GoTo, GoSub, Return and error handling. Executing Dim again resets that variable to Nothing. An error handler can assign a valid reference and retry the failed statement with Resume. Nested block declarations have separate slots. GoSub and error recovery retain references to the original objects, so field mutations remain visible.

Module Class variables are shared across procedures. Local declarations can shadow a module name. Static variables and Dim in Static procedures retain their references across calls. Set to Nothing clears only the assigned slot.

Object parameters, methods and instantiation of classes containing reference fields remain unsupported. Reference counting releases the last handle. Object graphs need a cycle ownership policy before reference fields can hold instances. See [design](recursive-type-class-design.md).

## Inspecting a typed Class variable

Inspection reads the variable without accessing a field. An unassigned variable and one cleared by Set to Nothing have identical results.

| Counter variable | IsObject | TypeName | DataType |
| --- | --- | --- | --- |
| Nothing | True | OBJECT | 9 |
| Instance | True | COUNTER | 34 |

The [AST comparison](https://github.com/xpagedeveloper/XPScriptExt/actions/runs/50124083313) reported False, EMPTY and 0 for Nothing and True, XPCOUNTER and 9 for an instance. XPScriptExt preserves the declared class name in uppercase and distinguishes a cleared reference from Empty. The comparison checks each compiler independently.

IsScalar, IsArray, IsNull, IsEmpty, IsUnknown, IsNumeric and IsDate return False for these variables in either state.

## Reference-field implementation gate (Task 18b.2d)

Class declarations may contain fields typed as another Class, including self-references and mutual references. These declarations are metadata only. Instantiating a Class containing any reference field currently fails at compile time with `cannot instantiate Class with reference fields yet`. This is intentional until object-graph ownership is implemented.

The current `Rc<Vec<Slot>>` object representation supports shared identity for scalar fields, but storing strong `Rc` handles in reference fields would leak cycles. Substituting `Weak` for script-visible references would change lifetime semantics when the last external variable is cleared. Neither behavior is acceptable.

The next implementation must preserve shared object identity, Nothing defaults and error 91 for dereferencing Nothing, including self- and mutually referencing objects. It must reclaim unreachable cycles without invalidating reachable references. Evaluate an owned object arena with stable, generation-checked handles and graph reachability collection before changing the emitted runtime. Define collection roots for local, nested, module and static variables, and for active error-handler/GoSub continuations. Test reassignment, self-cycles, mutual cycles, cleared roots and live aliases in normal and debug compilation. Do not merge an implementation that only supports acyclic references while silently leaking cycles.

Methods, object parameters, lifecycle hooks, deep ByVal graph copying and recursive Type values remain separate milestones. See [recursive Type and Class design](recursive-type-class-design.md).
