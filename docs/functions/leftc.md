# LeftC

Return leading logical character columns.

## Syntax

```text
LeftC(text, count)
```

- Parameters: text, count
- Return type: `String`
- Argument count: 2

## Behavior

A column is one base character together with any following combining marks (Unicode categories Mn, Mc and Me, including Thai and Vietnamese marks, variation selectors and emoji modifiers), matching the text-element model XPscript uses for the column functions. A supplementary character is one column, a wide character such as a CJK ideograph is one column rather than two display cells, and a leading combining mark forms its own column. This is not full UAX #29 grapheme segmentation: ZWJ emoji sequences, regional-indicator pairs, Hangul jamo sequences and Indic conjuncts are not joined into a single column, and exact HCL LotusScript parity remains pending.

A nonpositive `count` returns empty text and a `count` beyond the column count returns the whole text. Fractional counts round ties to even, a numeric string count is accepted, and a count above the 32-bit range clamps to the whole text instead of overflowing. Scalar `text` values are coerced to text and Empty returns empty text. Null `text` returns Null, as in XPscript, rather than raising error 94 as LenC does. An array `text`, a Null `count` or a non-numeric `count` raises script error 13.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print LeftC("ก้ข", 1)
End Sub
```

Expected output:

```text
ก้
```

[Function index](README.md) | [API inventory](../api-inventory.md)
