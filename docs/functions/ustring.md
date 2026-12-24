# UString

Repeat the first Unicode scalar or integer Unicode code point.

## Syntax

```text
UString(count, character)
```

- Parameters: `count, character`
- Return type: `String`
- Argument count: exactly 2

## Behavior

Repeat the first Unicode scalar of `character` (when `character` is text) or the Unicode scalar for `character` (when `character` is an integer code point) `count` times. Negative or zero `count` returns the empty string. Invalid Unicode scalar values raise runtime error 5.

## Example

```xps
Sub Main()
    Print UString(3, "😀x")
    Print UString(2, 128512)
End Sub
```

Expected output:

```text
😀😀😀
😀😀
```

[Function index](README.md) | [API inventory](../api-inventory.md)
