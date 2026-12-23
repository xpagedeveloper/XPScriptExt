# LeftC

```text
LeftC(text, count)
```

Return type: `String`

Return leading logical character columns.

Uses the same initial column model as LenC, preserving selected combining marks. Zero returns an empty string. Full Unicode coverage and LotusScript reference parity remain unverified.

```xps
Sub Main()
    Print LeftC("ก้ข", 1)
End Sub
```

Expected output:

```text
ก้
```
