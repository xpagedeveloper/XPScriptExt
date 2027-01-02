# LenC

Return the number of character columns in text.

## Syntax

```text
LenC(stringExpr)
```

- Parameters: stringExpr
- Return type: `Integer`
- Argument count: 1

## Behavior

A column is one base character together with any following combining marks (Unicode categories Mn, Mc and Me, including Thai and Vietnamese marks, variation selectors and emoji modifiers), matching the text-element model XPscript uses for the column functions. A supplementary character is one column, a wide character such as a CJK ideograph is one column rather than two display cells, and a leading combining mark forms its own column. This is not terminal display width or full UAX #29 grapheme segmentation: ZWJ emoji sequences, regional-indicator pairs, Hangul jamo sequences and Indic conjuncts are not joined into a single column, and exact HCL LotusScript parity remains pending.

`LenC` counts columns, unlike `Len` (UTF-16 code units), `LenB` (program-charset bytes) and `LenBP` (complete-character bytes and Type sizing); `InStrC` positions are still Unicode scalar based. The empty string and `Empty` return 0. Other scalars are coerced to text first, so `LenC(12345)` is 5 and `LenC(True)` is 4. `Null` raises script error 94, as in HCL LotusScript and XPscript. Array, list and Type arguments raise script error 13. The result is an `Integer`; a column count beyond the signed 32-bit range raises script error 6.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print LenC("ก้")
End Sub
```

Expected output:

```text
1
```

[Function index](README.md) | [API inventory](../api-inventory.md)

Reference: [HCL LotusScript LenC](https://help.hcl-software.com/dom_designer/14.0.0/basic/LSAZ_LENC.html).
