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

Dimension defaults to 1. Dimensions are one-based; the returned bound can be zero or negative. Unallocated arrays and invalid dimensions raise error 9.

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
