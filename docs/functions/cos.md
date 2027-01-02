# Cos

Return cosine in radians.

## Syntax

```text
Cos(number)
```

- Parameters: number
- Return type: `Double`
- Argument count: 1

## Behavior

Returns the cosine of an angle in radians, matching HCL LotusScript and XPscript `Math.Cos`; cosine is even, so `Cos(-x)` equals `Cos(x)`. Numeric strings coerce and Empty coerces to 0. Null, array and non-numeric arguments raise script error 13; HCL NULL propagation remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Cos(0)
End Sub
```

Expected output:

```text
1
```

[Function index](README.md) | [API inventory](../api-inventory.md)
