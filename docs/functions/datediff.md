# DateDiff

Return the signed difference in the specified date interval.

## Syntax

```text
DateDiff(interval, first, second)
```

- Parameters: interval, first, second
- Return type: `Long`
- Argument count: 3

## Behavior

Intervals: yyyy, q, m, y, d, w, ww, h, n, s. Calendar year/quarter/month differences count boundaries; other units are elapsed and truncated.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print DateDiff("yyyy","2023-12-31","2024-01-01")
End Sub
```

Expected output:

```text
1
```

[Function index](README.md) | [API inventory](../api-inventory.md)
