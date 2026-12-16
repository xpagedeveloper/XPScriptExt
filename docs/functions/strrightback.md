# StrRightBack

Return text after the last delimiter.

## Syntax

```text
StrRightBack(text, delimiter)
```

- Parameters: text, delimiter
- Return type: `String`
- Argument count: 2

## Behavior

Return text after the last delimiter.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print StrRightBack("a/b/c","/")
End Sub
```

Expected output:

```text
c
```

[Function index](README.md) | [API inventory](../api-inventory.md)
