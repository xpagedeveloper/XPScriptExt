# ArrayUnique

Return distinct array elements in their original order.

## Syntax

```text
ArrayUnique(array [, compare])
```

- Return type: `Variant`
- Argument count: 1 to 2

## Behavior

Preserves element type and lower bound. An odd compare value enables case-insensitive string matching. Values of distinct types are not merged. The default follows Option Compare; an explicit compare argument overrides it. Host locale parity remains pending.

## Example

```xps
Sub Main()
    Print Join(ArrayUnique(Array("a", "A", "b"), 1), ",")
End Sub
```

Expected output:

```text
a,b
```

[Function index](README.md) | [API inventory](../api-inventory.md)
