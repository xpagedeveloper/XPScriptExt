# Base64Encode

Encode text as standard padded Base64.

## Syntax

```text
Base64Encode(text [, charset])
```

- Parameters: text [, charset]
- Return type: `String`
- Argument count: 1 to 2

## Behavior

Encode text as standard padded Base64. Standard padded Base64; an optional charset overrides the program charset. Malformed input raises a typed script error.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Base64Encode("foo")
End Sub
```

Expected output:

```text
Zm9v
```

[Function index](README.md) | [API inventory](../api-inventory.md)
