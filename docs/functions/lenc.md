# LenC

```text
LenC(stringExpr)
```

Return type: `Integer`

Return the number of character columns in text.

Returns the number of logical character columns. Empty returns zero; Null raises error 94. A column is a base character plus following Unicode combining marks (categories Mn, Mc and Me, variation selectors and emoji modifiers), and a leading combining mark forms its own column. It is not a terminal display-width or full UAX #29 grapheme segmentation algorithm. Exact LotusScript runtime parity remains unverified.

```xps
Sub Main()
    Print LenC("ก้")
End Sub
```

Expected output:

```text
1
```

Reference: [HCL LotusScript LenC](https://help.hcl-software.com/dom_designer/14.0.0/basic/LSAZ_LENC.html).
