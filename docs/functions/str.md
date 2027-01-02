# Str

Format numeric values with a leading space for nonnegative values.

## Syntax

```text
Str(value)
```

- Parameters: value
- Return type: `String`
- Argument count: 1

## Behavior

Format a numeric value as invariant text, prefixing nonnegative values with a space so the sign position aligns with negative values, as in HCL and XPscript `Str`. Integers, Longs, Single/Double and Currency use the current scalar formatting: a `.` decimal separator, no grouping and no exponent notation, so very large or small magnitudes print in full. Numeric strings are treated as numbers for the sign prefix and otherwise returned as written; non-numeric strings and Booleans return their scalar text. Empty returns `0` without a leading space and Null returns empty text. Array input raises script error 13. Locale-sensitive formatting, .NET/HCL exponent thresholds and exact floating-point parity remain pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print "[" & Str(42) & "]"
End Sub
```

Expected output:

```text
[ 42]
```

[Function index](README.md) | [API inventory](../api-inventory.md)
