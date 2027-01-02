# CSng

Convert a scalar to Single.

## Syntax

```text
CSng(value)
```

- Parameters: value
- Return type: `Single`
- Argument count: 1

## Behavior

Converts a scalar to a 32-bit Single, rounding to the nearest representable Single value; magnitudes too small for Single underflow to 0. Numeric text uses invariant decimal syntax. True converts to -1, False and Empty to 0, and Currency to its numeric value. Magnitudes beyond the Single range raise script error 6 instead of becoming infinity; Null, non-numeric text and arrays raise script error 13.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print CSng(1.25)
End Sub
```

Expected output:

```text
1.25
```

[Function index](README.md) | [API inventory](../api-inventory.md)
