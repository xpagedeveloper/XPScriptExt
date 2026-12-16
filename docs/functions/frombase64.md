# FromBase64

Alias for Base64Decode.

## Syntax

```text
FromBase64(text [, charset])
```

- Parameters: text [, charset]
- Return type: `String`
- Argument count: 1 to 2

## Behavior

Alias for Base64Decode. Standard padded Base64; an optional charset overrides the program charset. Malformed input raises a typed script error.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print FromBase64("aGVsbG8=")
End Sub
```

Expected output:

```text
hello
```

[Function index](README.md) | [API inventory](../api-inventory.md)
