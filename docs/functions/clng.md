# CLng

Convert a scalar to Long.

## Syntax

```text
CLng(value)
```

- Parameters: value
- Return type: `Long`
- Argument count: 1

## Behavior

Converts a scalar to a signed 64-bit Long, retaining the XPscript width rather than HCL's 32-bit Long. Integral text is parsed exactly without a floating-point intermediate, so both range endpoints convert precisely. Fractional values round to nearest, ties to even; True converts to -1 and Empty to 0. Values outside the signed 64-bit range raise script error 6; Null, non-numeric text and arrays raise script error 13.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print CLng("2147483648")
End Sub
```

Expected output:

```text
2147483648
```

[Function index](README.md) | [API inventory](../api-inventory.md)
