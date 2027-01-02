# Bin

Return binary text.

## Syntax

```text
Bin(number)
```

- Parameters: number
- Return type: `String`
- Argument count: 1

## Behavior

Returns the binary representation of a signed 64-bit Long as a string, without leading zeros (zero itself is `0`), matching XPscript `Convert.ToString(value, 2)`. Negative values use the full 64-bit two's-complement form, so `Bin(-1)` is 64 ones. Fractional values round ties-to-even before conversion, numeric strings coerce, `True` coerces to -1, and Empty coerces to 0. Values outside the Long range raise script error 6; Null, array and non-numeric arguments raise script error 13. HCL NULL propagation and full parity remain pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Bin(10)
End Sub
```

Expected output:

```text
1010
```

[Function index](README.md) | [API inventory](../api-inventory.md)
