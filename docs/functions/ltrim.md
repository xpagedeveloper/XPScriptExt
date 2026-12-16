# LTrim

Remove leading whitespace.

## Syntax

```text
LTrim(text)
```

- Parameters: text
- Return type: `String`
- Argument count: 1

## Behavior

Remove leading whitespace.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print "[" & LTrim("  a ") & "]"
End Sub
```

Expected output:

```text
[a ]
```

[Function index](README.md) | [API inventory](../api-inventory.md)
