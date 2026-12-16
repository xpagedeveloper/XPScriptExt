# UrlDecode

Decode percent-encoded UTF-8 and plus signs.

## Syntax

```text
UrlDecode(text)
```

- Parameters: text
- Return type: `String`
- Argument count: 1

## Behavior

Decodes UTF-8 percent escapes once and converts plus to space. Malformed escapes are preserved.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print UrlDecode("%C3%A5+%2B%2F%3F%26~")
End Sub
```

Expected output:

```text
å +/?&~
```

[Function index](README.md) | [API inventory](../api-inventory.md)
