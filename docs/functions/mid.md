# Mid

Return text from a one-based position.

## Syntax

```text
Mid(text, start [, count])
```

- Parameters: text, start [, count]
- Return type: `String`
- Argument count: 2 to 3

## Behavior

Start is one-based. Omit count to return the rest of the text.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Mid("abcdef", 2, 3)
End Sub
```

Expected output:

```text
bcd
```

[Function index](README.md) | [API inventory](../api-inventory.md)
