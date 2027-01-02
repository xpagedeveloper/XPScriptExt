# CInt

Convert a scalar to Integer.

## Syntax

```text
CInt(value)
```

- Parameters: value
- Return type: `Integer`
- Argument count: 1

## Behavior

Converts a scalar to a signed 32-bit Integer, retaining the XPscript width rather than HCL's 16-bit Integer. Fractional values round to nearest, ties to even, including numeric text and Currency. True converts to -1 and Empty to 0. Values outside -2147483648..2147483647 raise script error 6; Null, non-numeric text, Date and arrays raise script error 13.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print CInt(2.5)
    Print CInt(3.5)
End Sub
```

Expected output:

```text
2
4
```

[Function index](README.md) | [API inventory](../api-inventory.md)
