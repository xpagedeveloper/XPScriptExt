# StrLeft

Return text before the first delimiter.

## Syntax

```text
StrLeft(text, delimiter)
```

- Parameters: text, delimiter
- Return type: `String`
- Argument count: 2

## Behavior

Return text before the first delimiter.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print StrLeft("a/b/c","/")
End Sub
```

Expected output:

```text
a
```

[Function index](README.md) | [API inventory](../api-inventory.md)
