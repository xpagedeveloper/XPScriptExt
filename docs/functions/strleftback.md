# StrLeftBack

Return text before the last delimiter.

## Syntax

```text
StrLeftBack(text, delimiter)
```

- Parameters: text, delimiter
- Return type: `String`
- Argument count: 2

## Behavior

Return text before the last delimiter.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print StrLeftBack("a/b/c","/")
End Sub
```

Expected output:

```text
a/b
```

[Function index](README.md) | [API inventory](../api-inventory.md)
