# Base64Decode

Decode standard Base64 to text.

## Syntax

```text
Base64Decode(text [, charset])
```

- Parameters: text [, charset]
- Return type: `String`
- Argument count: 1 to 2

## Behavior

Decode standard Base64 to text. Standard padded Base64; an optional charset overrides the program charset. Malformed input raises a typed script error.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Base64Decode("w6U=")
End Sub
```

Expected output:

```text
å
```

[Function index](README.md) | [API inventory](../api-inventory.md)
