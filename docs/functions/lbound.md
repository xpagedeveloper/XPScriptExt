# LBound

Return the lower bound of an allocated array dimension.

## Syntax

```text
LBound(array [, dimension])
```

- Parameters: array [, dimension]
- Return type: `Integer`
- Argument count: 1 to 2

## Behavior

Dimension defaults to 1. Dimensions are one-based; the returned bound can be zero or negative and reflects explicit bounds or Option Base. A Variant alias reports the shared array bounds, and an allocated empty array such as Array() has lower bound 0. The dimension is converted with ties-to-even rounding, so 1.5 selects dimension 2, and numeric text is accepted. Unallocated or erased dynamic arrays and dimensions outside 1..dimension-count raise error 9; non-array and Null input raise error 13.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Dim values(-2 To 3) As Long
    Print LBound(values)
End Sub
```

Expected output:

```text
-2
```

[Function index](README.md) | [API inventory](../api-inventory.md)
