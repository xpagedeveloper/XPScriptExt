# LTrim

Remove leading spaces.

## Syntax

```text
LTrim(text)
```

- Parameters: text
- Return type: `String`
- Argument count: 1

## Behavior

Removes leading ASCII spaces (U+0020) only, following HCL LotusScript. Tabs, CR/LF newlines, non-breaking spaces and other Unicode whitespace are preserved, as are interior and trailing spaces; use FullTrim to collapse spaces, tabs and newlines. This differs from XPscript, whose LTrim removes all Unicode whitespace. Empty and all-space text return an empty string. Scalar values are coerced to text; Empty and Null return an empty string, with HCL NULL propagation still pending. An array argument raises script error 13; unlike FullTrim, LTrim has no array overload.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print "[" & LTrim("  a ") & "]"
End Sub
```

Expected output:

```text
[a ]
```

[Function index](README.md) | [API inventory](../api-inventory.md)
