# DatePart

Return a calendar component; ww uses Sunday/FirstDay.

## Syntax

```text
DatePart(interval, date)
```

- Parameters: interval, date
- Return type: `Integer`
- Argument count: 2

## Behavior

Intervals: yyyy, q, m, y, d, w, ww, h, n, s. The ww interval uses Sunday-first weeks, distinct from ISO Week.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print DatePart("yyyy","2024-02-29")
End Sub
```

Expected output:

```text
2024
```

[Function index](README.md) | [API inventory](../api-inventory.md)
