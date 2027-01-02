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

Returns the character for a Unicode scalar value, following XPscript `Rune` validation and extending HCL's 0..65535 range to supplementary characters. Fractional codes are rounded ties-to-even and numeric text is accepted. Negative codes, surrogate code points (55296..57343) and codes above 1114111 raise script error 5; Null, non-numeric text and array arguments raise script error 13.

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
