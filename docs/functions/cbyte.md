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

Unsigned 8-bit value, 0 to 255. Integer conversions round to nearest, ties to even, and check overflow.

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
