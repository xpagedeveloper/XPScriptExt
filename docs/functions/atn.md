# ATn

Return arctangent in radians.

## Syntax

```text
ATn(number)
```

- Parameters: number
- Return type: `Double`
- Argument count: 1

## Behavior

Returns the arctangent in radians, in the range -pi/2 to pi/2, matching HCL LotusScript and XPscript `Math.Atan`. Very large finite inputs approach pi/2 without overflowing. Numeric strings coerce, `True` coerces to -1, and Empty coerces to 0. Null, array and non-numeric arguments raise script error 13; HCL NULL propagation remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print ATn(0)
End Sub
```

Expected output:

```text
0
```

[Function index](README.md) | [API inventory](../api-inventory.md)
