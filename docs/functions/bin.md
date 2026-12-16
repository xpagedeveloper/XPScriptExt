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

Negative integers use a signed 64-bit two's-complement representation.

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
