# User-defined Types

Declare a named value type at module scope. Type names resolve across the expanded module, including forward references. Field names and type names are case-insensitive. Public and Private Type use the current single-module visibility model. Fields have the existing scalar defaults, including Empty for Variant. Member access uses dot syntax and resolves the declared field at compile time. Assignment between matching Type values produces independent field storage; ByRef parameters alias the original value or field. Explicit ByVal declarations and call-site ByVal expressions pass one owned copy. Local, module and static slots use the existing initialization and lifetime rules. Typed Function results use value semantics.

Reference: [XPscript UdtValueSemanticsPreprocessor.cs](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/src/XPScript.Compiler/UdtValueSemanticsPreprocessor.cs), [type-value-copy.xps](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/samples/type-value-copy.xps). The native implementation uses an owned field vector, rather than generated managed reference wrappers. Field aliases reference the owning slot and a path of field indices. Nested Type values own their children. A whole Type read recursively copies nested values and array descriptors and contents, without shared mutable field state.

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

Scalar, nested Type and scalar array fields are supported. Variant fields accept scalar values, not collection or Type values. Arrays of Type, Type values stored in Variant, Type inspection, classes, Set and object lifecycle are not implemented. Unsupported declarations and member paths fail explicitly. The source fixture above is copied from the pinned reference; the expected output is source-derived. Reference execution parity and native Windows/macOS tests remain pending.

## Nested Type values

```xps
Type PersonInfo
    Address As AddressInfo
End Type
Type AddressInfo
    City As String
End Type
Sub Main()
    Dim first As PersonInfo
    Dim second As PersonInfo
    first.Address.City = "Linkoping"
    second = first
    first.Address.City = "Stockholm"
    Print second.Address.City
End Sub
```

Expected output: Linkoping.

Member chains are resolved to field indices at compile time. Assigning a nested Type field requires the same declared Type. A ByRef nested Type or scalar field alias keeps the root slot and its full member path, including when forwarded through another procedure. Whole-value self-assignment is safe. Explicit ByVal uses the owned value copy, not a shared descriptor. Cyclic Type graphs, including indirect cycles and unused cyclic definitions, are rejected before code generation. Native safety limits are 128 nested Type levels and 1,000,000 value slots per expanded record (including nested record nodes); these are XPScriptExt limits, not established reference limits. See the pinned [nested value-copy fixture](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/samples/type-nested-value-copy.xps) and [cycle fixture](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/samples/type-cycle-error.xps). The full nested sample is now included in the native array-field regression suite.

## Array fields

```xps
Option Base 1
Type Metrics
    Values(3) As Integer
    Labels() As String
End Type
Sub Main()
    Dim first As Metrics
    Dim second As Metrics
    first.Values(1) = 10
    ReDim first.Labels(2)
    first.Labels(1) = "one"
    second = first
    first.Values(1) = 99
    first.Labels(1) = "changed"
    Print second.Values(1)
    Print second.Labels(1)
    Print UBound(second.Values)
End Sub
```

Expected output: 10, one, 3 on separate lines.

Fixed fields use checked constant bounds and Option Base; dynamic fields initialize unallocated. Bounds may use scalar module constants and constant expressions in the native compiler. Indexed reads/writes, LBound/UBound, ReDim, ReDim Preserve, Erase and one-dimensional ForAll reuse the native array runtime. Array fields support one to eight dimensions and the existing per-array bound and allocation limits. Eager fixed array storage across one expanded Type is limited to 1,048,576 elements in addition to the existing record field-slot limit. Dynamic ReDim retains the per-array limit; no aggregate dynamic allocation budget is implemented.

An array field read shares its descriptor, like an ordinary array value. Passing it to a typed array parameter shares mutations by default; ByVal copies the descriptor once. Indexed field elements can be passed ByRef and resolve against the captured descriptor, including after resizing it. Replacing the enclosing Type creates a new descriptor, so an already captured array element alias retains the previous descriptor. Whole Type reads and assignments, including nested fields and explicit ByVal Type arguments, detach every array descriptor and copy its scalar elements. Self-assignment snapshots before replacing the destination. Whole-array field assignment is intentionally rejected in this milestone; use an indexed write or assignment of the enclosing Type. Variant fields still reject array/list values, and arrays of Type are deferred.

Reference: [UdtArrayRuntimeSource.cs](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/src/XPScript.Compiler/UdtArrayRuntimeSource.cs), [type-array-members.xps](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/samples/type-array-members.xps), [type-array-option-base.xps](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/samples/type-array-option-base.xps), [module-nested-type-value-copy.xps](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/samples/module-nested-type-value-copy.xps). These unchanged pinned samples, plus the full nested copy and nonconstant-bound negative fixtures, are tested natively. Actual differential execution remains 17e.

## Typed lists of Type values

```xps
Type PersonInfo
    Name As String
End Type
Sub Main()
    Dim people List As PersonInfo
    Dim person As PersonInfo
    person.Name = "Alice"
    people("admin") = person
    person.Name = "Changed"
    ForAll item In people
        Print item.Name
    End ForAll
End Sub
```

Expected output: Alice.

A declared list can store a matching Type value. Inserting a Type and reading it back transfer independent value snapshots, including nested array contents. Whole-list assignment and ordinary list parameters still share the list descriptor; ByVal list copies detach all Type entries and their nested arrays. ForAll list aliases and explicit ByRef indexed arguments can read or mutate members through the live key. A member alias retains the list and tag, not a detached copy; reading or writing a member after its tag is erased raises error 9. Missing-key membership, ListCount and insertion order retain the existing list semantics. List parameters require matching element types. Direct indexed list member access is supported as described in the next section. Arrays of Type, storing Type in Variant, and class/object collection integration remain separate work. The pinned XPscript UdtValueSemanticsPreprocessor expands whole-value assignments only for recognized Type variables; no corresponding list-element value-copy lowering has been established. This list support is a native extension, not a reference parity claim.

## Indexed Type list members

A declared Type list supports reads and writes such as `people("admin").Name`, nested paths such as `people("admin").Address.City`, and indexed scalar array fields such as `people("admin").Scores(1)`. The root key expression is evaluated once per access. A missing root key raises error 9; member assignment never creates an implicit record. The compiler resolves each field and checks its declared type. Passing a scalar or nested Type member ByRef retains a live alias; explicit ByVal reads an independent value. Array field parameters use the existing shared descriptor/ByVal copy contract. The implementation uses the same slot access as a ForAll list alias. ReDim and Erase of an array field directly after a list index are deferred; use a typed ByRef procedure or ForAll alias for those operations. This is native syntax and value semantics, not an established reference parity claim.
