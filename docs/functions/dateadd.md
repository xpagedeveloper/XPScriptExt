# DateAdd

Add calendar or elapsed time units to a date.

## Syntax

```text
DateAdd(interval, number, date)
```

- Parameters: interval, number, date
- Return type: `Date`
- Argument count: 3

## Behavior

Intervals: yyyy, q, m, y, d, w, ww, h, n, s. Month/year addition clamps the day.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print DateAdd("yyyy",1,"2024-02-29")
End Sub
```

Expected output:

```text
2025-02-28 00:00:00
```

[Function index](README.md) | [API inventory](../api-inventory.md)
