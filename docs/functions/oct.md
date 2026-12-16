# Oct

Return octal text.

## Syntax

```text
Oct(number)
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
    Print Oct(64)
End Sub
```

Expected output:

```text
100
```

[Function index](README.md) | [API inventory](../api-inventory.md)
