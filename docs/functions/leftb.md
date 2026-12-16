# LeftB

Return leading bytes in the program charset decoded as text.

## Syntax

```text
LeftB(text, count)
```

- Parameters: text, count
- Return type: `String`
- Argument count: 2

## Behavior

Return leading bytes in the program charset decoded as text. Byte offsets use the program charset (UTF-8 by default). Partial encoded characters are decoded with replacement where applicable.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print LeftB("åäx",2)
End Sub
```

Expected output:

```text
å
```

[Function index](README.md) | [API inventory](../api-inventory.md)
