# StrReverse

Reverse text by Unicode scalar.

## Syntax

```text
StrReverse(text)
```

- Parameters: text
- Return type: `String`
- Argument count: 1

## Behavior

Reverses Unicode scalar values, not grapheme clusters.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print StrReverse("abc")
End Sub
```

Expected output:

```text
cba
```

[Function index](README.md) | [API inventory](../api-inventory.md)
