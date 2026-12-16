# ArrayAppend

Return a Variant array with appended values.

## Syntax

```text
ArrayAppend(array, value)
```

- Return type: `Variant`
- Argument count: 2 to 2

## Behavior

Returns a new array, preserving the first array's lower bound. An array argument contributes its elements. Both arrays must be allocated and one-dimensional.

## Example

```xps
Sub Main()
    Print Join(ArrayAppend(Array(1, 2), 3), ",")
End Sub
```

Expected output:

```text
1,2,3
```

[Function index](README.md) | [API inventory](../api-inventory.md)
