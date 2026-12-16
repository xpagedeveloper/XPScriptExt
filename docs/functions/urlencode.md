# UrlEncode

Percent-encode UTF-8 text.

## Syntax

```text
UrlEncode(text)
```

- Parameters: text
- Return type: `String`
- Argument count: 1

## Behavior

Uses UTF-8 bytes and uppercase percent escapes. Spaces become %20.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print UrlEncode("å +/?&~")
End Sub
```

Expected output:

```text
%C3%A5%20%2B%2F%3F%26~
```

[Function index](README.md) | [API inventory](../api-inventory.md)
