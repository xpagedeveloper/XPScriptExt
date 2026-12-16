# ArrayReplace

Return an array with matching elements replaced.

## Syntax

```text
ArrayReplace(source, compare, replacement)
```

- Return type: `Variant`
- Argument count: 3 to 3

## Behavior

Preserves source dimensions and bounds. Compare and replacement may be scalars or arrays; unmatched elements remain unchanged. Mixed replacement types promote the result to Variant.

## Example

```xps
Sub Main()
    Print Join(ArrayReplace(Array(1, 2, 1), 1, 9), ",")
End Sub
```

Expected output:

```text
9,2,9
```

[Function index](README.md) | [API inventory](../api-inventory.md)
