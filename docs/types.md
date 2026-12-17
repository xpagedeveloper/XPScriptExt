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

Scalar, nested Type and scalar array fields are supported. Variant fields accept scalar values, not collection or Type values. Type array fields containing Type elements, Type values stored in Variant, TypeName and DataType for records, classes, Set and object lifecycle are not implemented. Unsupported declarations and member paths fail explicitly. The source fixture above is copied from the pinned reference; the expected output is source-derived. Reference execution parity and native Windows/macOS tests remain pending.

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

An array field read shares its descriptor, like an ordinary array value. Passing it to a typed array parameter shares mutations by default; ByVal copies the descriptor once. Indexed field elements can be passed ByRef and resolve against the captured descriptor, including after resizing it. Replacing the enclosing Type creates a new descriptor, so an already captured array element alias retains the previous descriptor. Whole Type reads and assignments, including nested fields and explicit ByVal Type arguments, detach every array descriptor and copy its scalar elements. Self-assignment snapshots before replacing the destination. Whole-array field assignment is intentionally rejected in this milestone; use an indexed write or assignment of the enclosing Type. Variant fields still reject array/list values, and array fields containing Type elements are deferred.

Reference: [UdtArrayRuntimeSource.cs](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/src/XPScript.Compiler/UdtArrayRuntimeSource.cs), [type-array-members.xps](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/samples/type-array-members.xps), [type-array-option-base.xps](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/samples/type-array-option-base.xps), [module-nested-type-value-copy.xps](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/samples/module-nested-type-value-copy.xps). These unchanged pinned samples, plus the full nested copy and nonconstant-bound negative fixtures, are tested natively. See [AST comparison results](reference-type-parity.md).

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

A declared list can store a matching Type value. Inserting a Type and reading it back transfer independent value snapshots, including nested array contents. Whole-list assignment and ordinary list parameters still share the list descriptor; ByVal list copies detach all Type entries and their nested arrays. ForAll list aliases and explicit ByRef indexed arguments can read or mutate members through the live key. A member alias retains the list and tag, not a detached copy; reading or writing a member after its tag is erased raises error 9. Missing-key membership, ListCount and insertion order retain the existing list semantics. List parameters require matching element types. Direct indexed list member access is supported as described in the next section. Storing Type values directly in Variant and class/object collection integration remain separate work. The pinned XPscript UdtValueSemanticsPreprocessor expands whole-value assignments only for recognized Type variables; no corresponding list-element value-copy lowering has been established. This list support is a native extension, not a reference parity claim.

## Indexed Type list members

A declared Type list supports reads and writes such as `people("admin").Name`, nested paths such as `people("admin").Address.City`, and indexed scalar array fields such as `people("admin").Scores(1)`. The root key expression is evaluated once per access. A missing root key raises error 9; member assignment never creates an implicit record. The compiler resolves each field and checks its declared type. Passing a scalar or nested Type member ByRef retains a live alias; explicit ByVal reads an independent value. Array field parameters use the existing shared descriptor/ByVal copy contract. The implementation uses the same slot access as a ForAll list alias. ReDim and Erase can target an array field directly after a list index. ReDim applies Option Base to field bounds, not to the root index. This is native syntax and value semantics, not an established reference parity claim.

## Typed arrays of Type values

```xps
Type PersonInfo
    Name As String
End Type
Sub Main()
    Dim people(1 To 2) As PersonInfo
    people(1).Name = "Alice"
    ForAll item In people
        Print item.Name
    End ForAll
End Sub
```

Expected output: Alice followed by an empty line.

Declared fixed and dynamic arrays can contain matching Type values. Each default element has independent initialized fields. Element reads and assignments transfer detached snapshots, including scalar array fields. Whole-array assignment shares its descriptor as for scalar arrays. Explicit ByVal array parameters recursively copy each Type element once. ReDim Preserve retains existing elements and initializes new ones; Erase resets fixed elements or deallocates dynamic arrays. A ByRef element or member alias retains the descriptor and resolved indices. Direct member paths and indexed scalar array fields use the same slot resolution as Type list members, including ReDim and Erase. One-dimensional ForAll over a declared Type array snapshots values, rather than providing live element aliases. The compiler preserves the declared element type in direct and CFG loops. GoSub and error-handler Resume restore saved lexical Type values, including ForAll aliases, without coercing them through Variant. Scalar array-library functions reject Type values with error 13; no ordering or equality semantics are invented.

The native allocation limit is 2,097,152 eagerly initialized record/field/array-element slots per Type array, in addition to the existing per-array element limit. Allocation or resize rejects an over-budget default expansion before creating elements. This is not a byte quota or a total runtime memory budget: later dynamic array field growth, strings, multiple arrays and copies may use more memory. Direct Type array fields containing Type elements remain unsupported. A Variant may hold a typed array descriptor through existing array-value semantics, but dynamic Type member resolution, direct Type values in Variant, and untyped Type-array ForAll are not supported. The pinned XPscript LSArray runtime defaults unknown element types to null and uses identity coercion; UdtValueSemanticsPreprocessor does not establish a Type-array element value-copy contract. These initialized, detached Type arrays are an explicit native extension.

## Variant boundaries

A Variant can hold the descriptor of a Type array. Bounds remain accessible. Writing a scalar through that descriptor raises error 13 and leaves the original record intact. A Variant field can hold a scalar. Direct conversion between a record and a declared Variant is rejected at compile time, including procedure arguments. The pinned [source validator](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/src/XPScript.Compiler/SourceTypeValidator.cs) permits Variant targets in its general type check. That check alone does not establish copy or alias behavior. Native object identity and record boxing remain open.

## Object classification

[IsObject](functions/isobject.md) classifies a Type value as an object for inspection. Assignment still copies the record. The interpretation follows [Type declaration lowering](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/src/XPScript.Compiler/TypeDeclarationPreprocessor.cs) and the [runtime predicate](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/src/XPScript.Compiler/XPScriptRuntimeSource.cs). Reference CI run 50011548511 confirmed the intentional difference for default initialized Type-array elements, including Variant descriptor access. See the IsObject function page for the owner-approved contract.

See [Type reference parity](reference-type-parity.md) for executable comparison scope and remaining differences.

Recursive Type support and Class reference semantics are deferred. See [recursive Type and Class design](recursive-type-class-design.md). Current cyclic Type rejection remains in force.

Pinned reference execution in run 50023742401 also found a scalar Type copy mismatch and four unsupported array-member statements in the reference compiler. Native value-copy and array-field semantics are retained; see [Type reference parity](reference-type-parity.md).
