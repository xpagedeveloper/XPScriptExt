# RightC

```text
RightC(text, count)
```

Return type: `String`

Return trailing logical character columns.

Uses the same initial column model as LenC and LeftC, preserving selected combining marks. Zero returns an empty string. Full Unicode coverage and LotusScript reference parity remain unverified.

```xps
Sub Main()
    Print RightC("ก้ข", 1)
End Sub
```

Expected output:

```text
ข
```
