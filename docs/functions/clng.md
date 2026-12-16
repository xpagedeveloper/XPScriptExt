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

Signed 64-bit Long. Integral text is parsed without a floating-point intermediate.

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
