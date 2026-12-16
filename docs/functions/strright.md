# StrRight

Return text after the first delimiter.

## Syntax

```text
StrRight(text, delimiter)
```

- Parameters: text, delimiter
- Return type: `String`
- Argument count: 2

## Behavior

Return text after the first delimiter.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print StrRight("a/b/c","/")
End Sub
```

Expected output:

```text
b/c
```

[Function index](README.md) | [API inventory](../api-inventory.md)
