# ArraySlice

Return a zero-based array containing the selected range.

## Syntax

```text
ArraySlice(array [, start [, end]])
```

- Return type: `Variant`
- Argument count: 1 to 3

## Behavior

Uses zero-based positions and an exclusive end. Negative positions count from the end. Positions are clamped to array length.

## Example

```xps
Sub Main()
    Print Join(ArraySlice(Array(1, 2, 3, 4), 1, 3), ",")
End Sub
```

Expected output:

```text
2,3
```

[Function index](README.md) | [API inventory](../api-inventory.md)
