# StrToken

Return a one-based token, preserving empty tokens.

## Syntax

```text
StrToken(text, delimiter, index [, compMethod])
```

- Parameters: text, delimiter, index [, compMethod]
- Return type: `String`
- Argument count: 3 to 4

## Behavior

Splits the text on the literal delimiter (a multi-character delimiter
must match as a whole) and returns the one-based token; empty tokens are
preserved, so `" hello there "` split on a space has four tokens.
Index 0 means the first token and a negative index counts back from the
last token (`-1` is last); an index beyond either end returns empty
text. An empty delimiter makes the whole text the single token. The
optional HCL `compMethod` selects comparison mode 0 (case sensitive,
the default) or 1 (ASCII case-insensitive); pitch modes 4/5 and Option
Compare remain pending and unsupported modes raise script error 5.
Scalar text and delimiter are coerced; Empty and Null become empty
text. Array arguments and Null index/`compMethod` raise script error
13. HCL NULL propagation remains pending.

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
