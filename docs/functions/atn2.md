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

Arguments are y first, then x: `ATn2(y, x)` returns the polar angle in radians of the point (x, y), in the range -pi to pi, matching XPscript `Math.Atan2(y, x)` and the HCL LotusScript polar-coordinate definition. All four quadrants and the axes are distinguished by the signs of both arguments; `ATn2(0, 0)` returns 0. Numeric strings coerce and Empty coerces to 0. Null, array and non-numeric arguments raise script error 13; HCL NULL propagation remains pending.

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
