# UBound

Return the upper bound of an allocated array dimension.

## Syntax

```text
UBound(array [, dimension])
```

- Parameters: array [, dimension]
- Return type: `Integer`
- Argument count: 1 to 2

## Behavior

Dimension defaults to 1. The bound is inclusive and reflects explicit bounds, Option Base, ReDim and ReDim Preserve. A Variant alias reports the shared array bounds; an allocated empty array such as Array() or Split with count 0 has upper bound -1. The dimension is converted with ties-to-even rounding, so 1.5 selects dimension 2, and numeric text is accepted. Unallocated or erased dynamic arrays and dimensions outside 1..dimension-count raise error 9; non-array and Null input raise error 13.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Dim values(1 To 2, -3 To 4) As String
    Print UBound(values, 2)
End Sub
```

Expected output:

```text
4
```

[Function index](README.md) | [API inventory](../api-inventory.md)
