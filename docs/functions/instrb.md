# InStrB

Return a one-based byte match position in the program charset or zero.

## Syntax

```text
InStrB([start,] text, find)
```

- Parameters: [start,] text, find
- Return type: `Integer`
- Argument count: 2 to 3

## Behavior

Return a one-based byte match position in the program charset or zero. Byte offsets use the program charset (UTF-8 by default). Partial encoded characters are decoded with replacement where applicable.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print InStrB("åx","x")
End Sub
```

Expected output:

```text
3
```

[Function index](README.md) | [API inventory](../api-inventory.md)
