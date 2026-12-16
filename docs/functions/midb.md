# MidB

Return text from a one-based byte offset in the program charset.

## Syntax

```text
MidB(text, start [, count])
```

- Parameters: text, start [, count]
- Return type: `String`
- Argument count: 2 to 3

## Behavior

Return text from a one-based byte offset in the program charset. Byte offsets use the program charset (UTF-8 by default). Partial encoded characters are decoded with replacement where applicable.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print MidB("aåb",2,2)
End Sub
```

Expected output:

```text
å
```

[Function index](README.md) | [API inventory](../api-inventory.md)
