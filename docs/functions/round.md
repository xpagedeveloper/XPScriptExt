# Round

Round to nearest, ties to even, with 0 to 15 digits.

## Syntax

```text
Round(number [, digits])
```

- Parameters: number [, digits]
- Return type: `Double`
- Argument count: 1 to 2

## Behavior

Digits defaults to 0 and must be in the range 0 through 15; values outside
that range raise script error 5. Exact midpoints round to the even neighbor
(`Round(2.5)` is 2, `Round(3.5)` is 4, `Round(1.125, 2)` is 1.12), matching
XPscript `Math.Round` with `MidpointRounding.ToEven` and HCL LotusScript.
The digits argument is converted with ties-to-even integer rounding, and a
numeric string is accepted for either argument. `True` converts to -1 and an
Empty Variant to 0. Null, array and non-numeric arguments raise script
error 13; HCL NULL propagation remains pending. Results are Double; very
large magnitudes are returned unchanged because they have no fractional part
at Double precision.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Round(2.5)
End Sub
```

Expected output:

```text
2
```

[Function index](README.md) | [API inventory](../api-inventory.md)
