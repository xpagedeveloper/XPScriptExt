# Exp

Return exponential.

## Syntax

```text
Exp(number)
```

- Parameters: number
- Return type: `Double`
- Argument count: 1

## Behavior

Returns e raised to the given power, matching HCL LotusScript and XPscript `Math.Exp`. Very negative inputs underflow to 0. Overflow raises script error 6 instead of returning Infinity as XPscript does. Numeric strings coerce and Empty coerces to 0. Null, array and non-numeric arguments raise script error 13; HCL NULL propagation remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Exp(0)
End Sub
```

Expected output:

```text
1
```

[Function index](README.md) | [API inventory](../api-inventory.md)
