# StrToken

Return a one-based token, preserving empty tokens.

## Syntax

```text
StrToken(text, delimiter, index)
```

- Parameters: text, delimiter, index
- Return type: `String`
- Argument count: 3

## Behavior

Index starts at 1. Empty tokens are retained; missing tokens return empty text.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print StrToken("a,,b",",",2) & "!"
End Sub
```

Expected output:

```text
!
```

[Function index](README.md) | [API inventory](../api-inventory.md)
