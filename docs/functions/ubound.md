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

Dimension defaults to 1. The bound is inclusive. Unallocated arrays and invalid dimensions raise error 9.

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
