# Mid

Return text from a one-based position.

## Syntax

```text
Mid(text, start [, count])
```

- Parameters: text, start [, count]
- Return type: `String`
- Argument count: 2 to 3

## Behavior

Start and count use UTF-16 code units, not bytes or logical character columns (see `MidB` and `MidC`). Start is one-based and a nonpositive start is clamped to 1; a start beyond the text and an empty source return empty text. Omit count to return the rest of the text; a nonpositive count returns empty text and a count beyond the remaining text returns the remainder. A supplementary character counts as two units; splitting its surrogate pair returns U+FFFD for the unpaired half, and combining marks count as separate units. Scalar text is coerced to String, with Empty and Null sources returning empty text; an array source raises script error 13. Fractional start and count values are rounded to the nearest integer, ties to even, and Null or non-numeric start/count values raise script error 13. HCL LotusScript NULL propagation and the separate Mid statement remain pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Mid("abcdef", 2, 3)
End Sub
```

Expected output:

```text
bcd
```

[Function index](README.md) | [API inventory](../api-inventory.md)
