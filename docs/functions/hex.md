# Hex

Return uppercase hexadecimal text.

## Syntax

```text
Hex(number)
```

- Parameters: number
- Return type: `String`
- Argument count: 1

## Behavior

Negative integers use a signed 64-bit two's-complement representation.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Hex(255)
End Sub
```

Expected output:

```text
FF
```

[Function index](README.md) | [API inventory](../api-inventory.md)
