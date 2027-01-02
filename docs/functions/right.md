# Right

Return trailing text.

## Syntax

```text
Right(text, count)
```

- Parameters: text, count
- Return type: `String`
- Argument count: 2

## Behavior

Count uses UTF-16 code units from the end, not bytes or logical character columns (see `RightB` and `RightC`). A supplementary character counts as two units; splitting its surrogate pair returns U+FFFD for the unpaired half, and combining marks count as separate units. Nonpositive counts and an empty source return empty text, and a count beyond the text returns the whole text. Scalar text is coerced to String, with Empty and Null sources returning empty text; an array source raises script error 13. A fractional count is rounded to the nearest integer, ties to even, and a Null or non-numeric count raises script error 13. HCL LotusScript NULL propagation remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Right("abcdef", 2)
End Sub
```

Expected output:

```text
ef
```

[Function index](README.md) | [API inventory](../api-inventory.md)
