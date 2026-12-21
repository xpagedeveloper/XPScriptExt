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

Explicit ByVal Class parameters in instance methods are under development; Class ByRef parameters remain unsupported. Scalar ByVal and ByRef parameters are supported in Class Sub methods. See [design](recursive-type-class-design.md).

## Inspecting a typed Class variable

Inspection reads the variable without accessing a field. An unassigned variable and one cleared by Set to Nothing have identical results.

| Counter variable | IsObject | TypeName | DataType |
| --- | --- | --- | --- |
| Nothing | True | OBJECT | 9 |
| Instance | True | COUNTER | 34 |

The [AST comparison](https://github.com/xpagedeveloper/XPScriptExt/actions/runs/50124083313) reported False, EMPTY and 0 for Nothing and True, XPCOUNTER and 9 for an instance. XPScriptExt reports the concrete allocated Class name in uppercase and distinguishes a cleared reference from Empty. The comparison checks each compiler independently.

IsScalar, IsArray, IsNull, IsEmpty, IsUnknown, IsNumeric and IsDate return False for these variables in either state.

## Class reference fields

A Class field declared with a Class type starts as Nothing. Use Set to assign New, Nothing, or a reference of the declared Class. Public fields support chained access. Dereferencing Nothing raises error 91.

The native runtime traces field edges from live object handles during allocation. This keeps reachable cycles alive and reclaims unreachable cycles at collection time.

## Task 18c: Method and lifecycle implementation contract

The first method milestone should support a declared instance Sub with no parameters, invoked through an allocated Class variable. Method lookup must use the declared Class type, respect Public and Private visibility, and preserve the receiver's shared object identity. Calling a method through Nothing must raise script error 91. Reject unsupported return types, object parameters and inherited members explicitly rather than silently accepting them.

Before extending the generated runtime, define how method bodies resolve receiver fields and local variables, how nested method calls propagate script errors, and how static/module object roots remain alive during invocation. Add positive native fixtures for field mutation through an alias and repeated calls, and negative fixtures for missing, private and Nothing receivers. Verify normal and debug compilation.

Property Let/Set, ByRef object slots and graph-aware ByVal cloning are separate increments. ByVal must preserve sharing and cycles within the copy without sharing mutable state with the source graph. Parameterless constructor and destructor behavior is documented below; constructor arguments and automatic cleanup remain deferred.

## Implemented instance Sub methods

Class Sub methods support scalar ByVal and ByRef arguments, access to private fields, direct and chained receiver calls, and calls to private methods on the same instance. Supported structured control flow includes If, While, Do, For and Select Case. ByRef aliases the caller's scalar Slot. ByVal copies the scalar value. Class reference fields may be allocated, cleared, accessed and used as method receivers from instance methods. Calling a method through Nothing raises script error 91.

Class Functions support scalar return values. Scalar Property Get supports zero or more ByVal scalar arguments. Property Let can pair with a Property Get using matching ByVal scalar index parameters followed by one ByVal scalar value. Indexed access uses `object.Property(index) = value`; zero-index access uses `object.Property = value`. Property Set accepts one ByVal Class reference and supports `Set object.Property = reference`, `Nothing`, or `New Class`. Parameterless constructors and destructors are implemented with native positive and negative regression coverage; reference and non-Linux verification remain pending. Graph-aware ByVal Class parameters passed Linux native regression verification in PR #82. Class method control flow requiring CFG lowering (GoTo, GoSub, Resume and error handlers) remains unsupported.

## Scalar Property Get and Let

Declare a scalar, zero-argument `Property Get` to expose a computed value with property syntax. Pair it with `Property Let Name(ByVal value As Type)` to support assignment; getter and setter must have matching types and visibility. Accessors follow Class inheritance. Call syntax, mismatched accessors, and unsupported setter forms are rejected.

```vb
Class Counter
    Private Value As Long
    Public Property Get Count() As Long
        Count = Value
    End Property
    Public Property Let Count(ByVal newValue As Long)
        Value = newValue
    End Property
End Class
Sub Main()
    Dim item As Counter
    Set item = New Counter
    Print item.Count
    item.Count = 42
    Print item.Count
End Sub
```

Expected output: `0` followed by `42`.

Declare paired accessors as `Public Virtual Property Get` and `Public Virtual Property Let`, then use `Public Override Property Get/Let` in a descendant. Calls through a base reference dispatch both reads and writes to the concrete class. Paired accessors must use the same dispatch modifier, visibility, index types and value type. Invalid override signatures are rejected. This feature has native positive and negative regression coverage; XPscript reference and non-Linux verification remain pending.

Indexed scalar properties use matching index signatures:

```vb
Class Table
    Private First As Long
    Public Property Get At(ByVal index As Long) As Long
        At = First
    End Property
    Public Property Let At(ByVal index As Long, ByVal newValue As Long)
        First = newValue
    End Property
End Class
Sub Main()
    Dim table As Table
    Set table = New Table
    table.At(1) = 42
    Print table.At(1)
End Sub
```

Expected output: `42`.

Scalar `Property Get` accessors may also accept ByVal scalar arguments:

```vb
Class Counter
    Public Property Get Add(ByVal amount As Long) As Long
        Add = amount + 40
    End Property
End Class
Sub Main()
    Dim item As Counter
    Set item = New Counter
    Print item.Add(2)
End Sub
```

Expected output: `42`. ByRef, array, list, record and Class parameters are not supported for Property Get.

## Graph-aware ByVal Class parameters

An explicit ByVal parameter declared as a Class receives an independent copy of the reachable object graph. Shared child references and cycles are preserved within the copy. A typed Nothing argument remains Nothing. Reassigning the parameter or mutating copied fields must not affect the caller. Each argument is copied independently. Class ByRef, collection parameters and module-level Class parameters remain unsupported. Arguments may be references of the declared Class or a descendant. Copies retain concrete runtime classes, inherited and derived fields, shared edges and cycles. Implicit downcasts and sibling conversions are rejected. Polymorphic copying passed Linux CI #467.

This differs intentionally from the XPscript AST reference-snapshot ByVal behavior, where object mutations remain shared. See Task 18c in the implementation backlog. Linux native regression verification passed in PR #82. Executable XPscript comparison remains pending.

## Single inheritance

Use `Class Child Extend Base` to declare one direct base Class. Forward declarations and transitive ancestry are supported. Unknown bases, inheritance cycles and inherited member name collisions are rejected. Fields are allocated in root-to-leaf order. Public inherited fields are accessible through compatible references; private fields remain inaccessible externally.

```vb
Class Root
    Public Amount As Long
End Class
Class Leaf Extend Root
    Public Extra As Long
End Class
Sub Main()
    Dim item As Root
    Dim child As Leaf
    Set child = New Leaf
    child.Amount = 42
    Set item = child
    Print item.Amount
    Print TypeName(item)
End Sub
```

Output is 42 and LEAF. Upcasting preserves object identity. Implicit downcasts and sibling conversions are rejected. A base-typed reference exposes only members of its declared type. TypeName reports the concrete allocated type, or OBJECT for Nothing.

Lifecycle dispatch remains future work. The initial native inheritance regression passed Linux CI #425; additional negative and reference-field tests passed Linux CI #428. XPscript executable comparison and Windows/macOS verification remain pending.

## Inherited methods and Protected visibility

Sub and Function lookup follows the declared receiver Class and its ancestors. Calls use the declaring Class implementation and preserve the original receiver identity. Unqualified inherited field and sibling method names resolve inside derived method bodies. Public members are accessible externally; Private members are accessible only from their declaring Class; Protected members are accessible from the declaring Class and its descendants. Protected access is based on the lexical caller ancestry, without additional receiver-specific restrictions. Inherited member name collisions remain rejected; dispatch is non-virtual. Linux native positive and negative regression tests passed in CI run 50532903396. XPscript executable comparison and Windows/macOS verification remain pending.

### Virtual methods and overriding

Declare a Public or Protected Sub or Function with `Virtual`. A derived class can replace its implementation with `Override`. The compiler requires identical visibility, return type, parameter types and passing modes. Parameter names may differ. Calls through base references and sibling method calls select the nearest override using the concrete object class. Non-virtual methods retain static dispatch. `Parent.Method()` invokes the implementation resolved from the direct base class and bypasses virtual dispatch, while retaining the same object identity. Use it before, between or after subclass statements. It works as a Sub statement or as a Function expression. Private virtual methods and implicit overriding are not supported. Declare a sealed override using `Public Final Sub` or `Protected Final Function` (with the inherited signature and visibility). Final requires an inherited virtual method, preserves virtual dispatch, and rejects further overrides in descendants. This native syntax is pending reference compatibility verification. XPscript executable comparison and Windows/macOS verification remain pending.

### Abstract classes

Declare `Abstract Class Base` (optionally preceded by Public or Private) to prohibit direct allocation. References may use abstract types and hold concrete descendants. Abstractness is explicit on each class declaration. Declare bodyless `Public Abstract Sub Show()` or `Protected Abstract Function Value() As Long` inside an abstract class. Concrete descendants must implement every inherited abstract method using Override or Final with matching signatures and visibility. Abstract descendants may defer implementation. Parent calls cannot target abstract declarations. Linux CI run #486 passed native regressions for allocation rejection, abstract dispatch, concrete implementation requirements, signature and visibility checks, and protected abstract Function hooks. XPscript reference and non-Linux verification remain pending.

### Protected validation hooks

A public non-virtual method can enforce a stable call sequence while delegating a policy check to a protected virtual method. Descendants can override the hook, while callers invoke only the public entry point. The compiler rejects attempts to override the non-virtual entry point or call the protected hook from outside the Class hierarchy. Native positive and negative regression coverage exercises this pattern; XPscript reference comparison and Windows/macOS verification remain pending.

## Constructors and destructors

`Sub New()` runs when `New ClassName` creates an instance. This increment supports parameterless lifecycle methods. Constructors run from the root Class toward the concrete Class. Base constructors run automatically even across classes without a constructor. Constructor failure leaves an existing `Set` target unchanged and does not run user destructors for the partial instance.

`Delete objectVariable` runs destructor bodies from the concrete Class toward the root. Each class body runs at most once for an object, including through surviving aliases or after a destructor error. After each body, the compiler resets that class's fields before running the base destructor. The named variable becomes Nothing even when a script error propagates. Other aliases remain assigned and observe the reset fields. Destruction is explicit. Garbage collection and scope exit do not invoke `Sub Delete`.

`Parent.New()` is rejected. The compiler invokes base destructors automatically, so `Parent.Delete()` is rejected. Call lifecycle methods through `New` and `Delete`, not as ordinary instance methods. Constructor arguments, automatic cleanup at scope exit, and garbage-collector finalizers remain unsupported.
