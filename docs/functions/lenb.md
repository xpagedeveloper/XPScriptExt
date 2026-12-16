# LenB

Count bytes in the program charset in scalar text.

## Syntax

```text
LenB(text)
```

- Parameters: text
- Return type: `Integer`
- Argument count: 1

## Behavior

Count bytes in the program charset in scalar text. Byte offsets use the program charset (UTF-8 by default). Partial encoded characters are decoded with replacement where applicable.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print LenB("å")
End Sub
```

Expected output:

```text
2
```

[Function index](README.md) | [API inventory](../api-inventory.md)
