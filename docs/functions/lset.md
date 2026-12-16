# LSet

Pad or truncate text on the right to a UTF-16 width.

## Syntax

```text
LSet(text, width)
```

- Parameters: text, width
- Return type: `String`
- Argument count: 2

## Behavior

Pads on the right or retains the leftmost UTF-16 units.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print "[" & LSet("ab",4) & "]"
End Sub
```

Expected output:

```text
[ab  ]
```

[Function index](README.md) | [API inventory](../api-inventory.md)
