# ATn2

Return angle from two coordinates.

## Syntax

```text
ATn2(y, x)
```

- Parameters: y, x
- Return type: `Double`
- Argument count: 2

## Behavior

Arguments are y first, then x; returns radians.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print ATn2(0, 1)
End Sub
```

Expected output:

```text
0
```

[Function index](README.md) | [API inventory](../api-inventory.md)
