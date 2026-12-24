# MidC

```text
MidC(text, start [, count])
```

Return type: `String`

Return logical character columns from a one-based column offset.

Uses the same initial column model as LenC and LeftC, preserving selected combining marks. Omitting `count` returns the remainder of `text` from `start`. Zero `count` or `start` beyond the column count returns an empty string. Full Unicode coverage and LotusScript reference parity remain unverified.

```xps
Sub Main()
    Print MidC("ก้ขค", 1, 1)
    Print MidC("ก้ขค", 2)
End Sub
```

Expected output:

```text
ก้
ขค
```
