# ToBase64

Alias for Base64Encode.

## Syntax

```text
ToBase64(text [, charset])
```

- Parameters: text [, charset]
- Return type: `String`
- Argument count: 1 to 2

## Behavior

Alias for Base64Encode. Standard padded Base64; an optional charset overrides the program charset. Malformed input raises a typed script error.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print ToBase64("hello")
End Sub
```

Expected output:

```text
aGVsbG8=
```

[Function index](README.md) | [API inventory](../api-inventory.md)
