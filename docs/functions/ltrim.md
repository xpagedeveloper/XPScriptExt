# LTrim

Remove leading whitespace.

## Syntax

```text
LTrim(text)
```

- Parameters: text
- Return type: `String`
- Argument count: 1

## Behavior

Removes leading Unicode whitespace, including spaces, tabs, CR/LF newlines, non-breaking spaces and other Unicode whitespace. Interior and trailing characters are preserved. This is an owner-approved deviation from HCL LotusScript, whose LTrim removes leading spaces only, and matches XPscript's Unicode TrimStart; Trim and RTrim remove Unicode whitespace from both ends and the trailing end respectively. Use FullTrim to collapse runs of spaces, tabs and newlines throughout the text; FullTrim preserves non-breaking spaces. Empty and all-whitespace text return an empty string. Scalar values are coerced to text; Empty and Null return an empty string, with HCL NULL propagation still pending. An array argument raises script error 13; unlike FullTrim, LTrim has no array overload.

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
