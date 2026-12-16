# Arrays

```xps
Option Base 1
Sub Main()
    Dim names() As String
    ReDim names(2)
    names(1) = "Pelle"
    names(2) = "Nisse"
    ReDim Preserve names(3)
    names(3) = "Anders"
    Print LBound(names)
    Print UBound(names)
    Print names(2)
End Sub
```

Expected output:

```text
1
3
Nisse
```

A fixed array declares one to eight inclusive dimensions, such as `Dim matrix(1 To 3, -2 To 2) As Long`. Omitting the lower bound uses Option Base (0 by default, or 1 when specified). Bounds and subscripts use the existing checked ties-to-even integer conversion. Each bound must be within -32768 through 32767. All supported scalar element types have typed default values. An unallocated dynamic array is declared with empty parentheses, for example `Dim items() As Variant`.

ReDim allocates or replaces storage. As in the XPscript runtime, an allocated array cannot change rank until it is deallocated, and a declared fixed array can be resized. An optional As type must match its declaration. ReDim Preserve can change only the upper bound of the final dimension. Existing elements in the overlapping range retain their values; new elements have typed defaults. Erase resets fixed-array elements and retains their bounds. Erase deallocates a dynamic array, after which a new rank may be allocated. An array descriptor is still an array when unallocated.

LBound and UBound accept an optional one-based dimension number. IsArray recognizes array descriptors; TypeName returns ARRAY, DataType returns 8192, and IsScalar/IsNumeric return False. The same array can be referenced by a Variant alias; mutations are shared. Direct indexed assignment coerces elements to the declared element type. Indexing and resizing errors use typed script errors, including 9 for invalid bounds or indices and 6 for allocation limits/overflow. Failed resizing leaves the previous array intact. On Error, Resume, Erl and source-origin APIs work through the direct and CFG code paths. The implementation caps total elements per array at 1,048,576 to limit allocation pressure.

Array-valued assignment, parameters, Variant returns, ByRef elements and one-dimensional ForAll are implemented. Nested array values remain a follow-up task. The array library is described below. Locale/managed interop parity and native Windows/macOS verification remain pending.

Reference: XPscript CoreCompatibilityRuntimeSource.cs (LSArray), CoreCompatibilityTranspiler.cs, and samples/core-language.xps.

## Array values and procedure calls

```xps
Function CreateValues() As Variant
    Dim values(1 To 2) As Long
    values(1) = 10
    values(2) = 20
    CreateValues = values
End Function

Sub Increment(ByRef value As Long)
    value = value + 1
End Sub

Sub Touch(values() As Long)
    Call Increment(values(1))
End Sub

Sub Main()
    Dim values() As Long
    values = CreateValues()
    Call Touch(values)
    ForAll item In values
        Print item
    End ForAll
End Sub
```

Expected output:

```text
11
20
```

Whole-array assignment shares the source descriptor, rather than copying all elements. Typed array assignments and explicit array parameters require matching element types. A Variant can hold an array descriptor. Functions return arrays through As Variant, matching the existing value model. Explicit array parameter syntax is name() As type. Default and ByRef array parameters share element mutations, but rebinding the parameter itself is local to the procedure. Explicit ByVal parameters and call-site ByVal(array) copy the descriptor and elements once, an intentional deviation from XPscript's shared collection parameter lowering. See [Parameter copying](parameter-copy.md). Scalar ByRef arguments can reference indexed array elements; subscripts evaluate once at call entry and the selected cell is read/written directly, including when a later error unwinds the procedure. Access after a resize checks current bounds. ByVal scalar parameters receive a converted copy.

## ForAll

ForAll item In collection ... End ForAll creates a block-local Variant alias. Exit ForAll leaves the nearest matching loop. Only one-dimensional allocated arrays are accepted; multidimensional values raise error 13, unallocated arrays raise error 9. Values are visited in ascending subscript order. The current native implementation takes a shallow snapshot at entry; assignment to the loop alias changes that local value, not the array element. This deliberately keeps iteration stable during resizing or mutation; full reference mutation-during-enumeration parity is pending. The CFG saves its cursor and snapshot in continuation locals so Resume and GoSub restore the correct loop state. Future lists and other iterable types will extend this loop model.

## Array library

Array, Split, Join, ArrayAppend, ArrayGetIndex, ArrayReplace, ArrayUnique, ArraySlice, ArraySplice and ArraySort provide native array operations. See the [function reference](functions/README.md#array) for signatures and executable samples. Allocated empty arrays have a lower bound and an upper bound one less than the lower bound. Unlike unallocated descriptors, they can be joined and iterated without errors. ArraySplice validates replacement values before committing mutations and refuses size changes to fixed arrays.

Option Compare Case (default) and Option Compare NoCase set the default comparison for ArrayGetIndex, ArrayUnique and ArraySort. Explicit compare arguments override the default for search and uniqueness. This is initial array-library support, not a general implementation of Option Compare for all string operators. Invariant comparison, empty-array behavior and fixed-array splice restrictions are documented compatibility differences pending full reference-corpus verification.

For list membership and list-specific forms of `Erase`, see [Native Lists](lists.md). Indexed Erase is not supported for arrays.

ForAll over a declared list uses live element aliases instead of the array value snapshot. See [Native Lists](lists.md).

## User-defined Type elements

Declared arrays of Type values support independent default elements, indexed member access, typed ByRef arguments, value-snapshot ForAll and deep ByVal copies. Scalar array-library operations do not support Type elements. See [Typed arrays of Type values](types.md#typed-arrays-of-type-values) for allocation limits and reference differences.
