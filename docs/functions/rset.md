# RSet

Pad or truncate text on the left to a UTF-16 width.

## Syntax

```text
RSet(text, width)
```

- Parameters: text, width
- Return type: `String`
- Argument count: 2

## Behavior

Pads on the left or retains the rightmost UTF-16 units.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print "[" & RSet("ab",4) & "]"
End Sub
```

Expected output:

```text
[  ab]
```

[Function index](README.md) | [API inventory](../api-inventory.md)
