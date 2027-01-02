# ACos

Return arccosine in radians.

## Syntax

```text
ACos(number)
```

- Parameters: number
- Return type: `Double`
- Argument count: 1

## Behavior

Returns the arccosine in radians for an input between -1 and 1 inclusive, matching HCL LotusScript and XPscript `Math.Acos`. Numeric strings coerce and Empty coerces to 0. Inputs outside the domain raise script error 5 instead of returning NaN as XPscript does. Null, array and non-numeric arguments raise script error 13; HCL NULL propagation remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print ACos(1)
End Sub
```

Expected output:

```text
0
```

[Function index](README.md) | [API inventory](../api-inventory.md)
