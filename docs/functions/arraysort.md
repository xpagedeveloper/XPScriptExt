# ArraySort

Return an ascending sorted copy of a typed array.

## Syntax

```text
ArraySort(array)
```

- Return type: `Variant`
- Argument count: 1 to 1

## Behavior

Preserves element type and lower bound. Supports one-dimensional String, Date, Integer, Long and Double arrays. String and Date comparisons are ordinal UTF-16 in this initial implementation; locale and Option Compare parity are pending.

## Example

```xps
Sub Main()
    Dim a(1 To 3) As Integer
    a(1) = 3
    a(2) = 1
    a(3) = 2
    Print Join(ArraySort(a), ",")
End Sub
```

Expected output:

```text
1,2,3
```

[Function index](README.md) | [API inventory](../api-inventory.md)
