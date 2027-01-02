# RTrim

Remove trailing whitespace.

## Syntax

```text
RTrim(text)
```

- Parameters: text
- Return type: `String`
- Argument count: 1

## Behavior

Remove trailing Unicode whitespace, including spaces, tabs, CR, LF, NBSP and other Unicode whitespace, matching XPscript `TrimEnd` and the owner-approved LTrim/Trim/RTrim policy rather than HCL's spaces-only description. Leading and interior characters are preserved; zero-width space (U+200B) is not whitespace and is retained. Scalar values coerce to text and Empty/Null become empty text. Array input raises script error 13. HCL NULL propagation and full parity remain pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print "[" & RTrim(" a  ") & "]"
End Sub
```

Expected output:

```text
[ a]
```

[Function index](README.md) | [API inventory](../api-inventory.md)
