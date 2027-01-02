# CByte

Convert a scalar to Byte.

## Syntax

```text
CByte(value)
```

- Parameters: value
- Return type: `Byte`
- Argument count: 1

## Behavior

Converts to an unsigned 8-bit Byte in the range 0 to 255. Fractional values
round to nearest, ties to even, matching XPscript `Convert.ToByte`:
`CByte(254.5)` is 254 and `CByte(253.5)` is 254. Rounding happens before
the range check, so `CByte(255.5)` and `CByte(-0.6)` raise script error 6
(overflow), as do 256 and -1. A numeric string is accepted, `False` and an
Empty Variant convert to 0, and `True` converts to -1 and therefore
overflows. Null, array and non-numeric arguments raise script error 13;
HCL NULL propagation remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print CByte(255)
End Sub
```

Expected output:

```text
255
```

[Function index](README.md) | [API inventory](../api-inventory.md)
