# UChr

Convert a Unicode scalar to text.

## Syntax

```text
UChr(codePoint)
```

- Parameters: codePoint
- Return type: `String`
- Argument count: 1

## Behavior

Requires a valid Unicode scalar, excluding surrogate code points.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print UChr(128512)
End Sub
```

Expected output:

```text
😀
```

[Function index](README.md) | [API inventory](../api-inventory.md)
