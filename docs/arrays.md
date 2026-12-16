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

This initial array task covers declarations, allocation, typed indexed access, resizing, clearing and bounds/inspection. Array-valued assignment to a declared array, explicit array parameters and returns, nested array values, ByRef element aliases, ForAll, Split/Join and the remaining array library are follow-up tasks. Locale/managed interop parity and native Windows/macOS verification remain pending.

Reference: XPscript CoreCompatibilityRuntimeSource.cs (LSArray), CoreCompatibilityTranspiler.cs, and samples/core-language.xps.
