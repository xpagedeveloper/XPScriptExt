# Len

Count UTF-16 code units in scalar text.

## Syntax

```text
Len(text)
```

- Parameters: text
- Return type: `Integer`
- Argument count: 1

## Behavior

Counts UTF-16 code units, not bytes or grapheme clusters.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Len("abc")
End Sub
```

Expected output:

```text
3
```

[Function index](README.md) | [API inventory](../api-inventory.md)
