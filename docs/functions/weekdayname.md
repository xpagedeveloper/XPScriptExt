# WeekdayName

Return the English weekday name.

## Syntax

```text
WeekdayName(weekday [, abbreviate [, firstDayOfWeek]])
```

- Parameters: weekday [, abbreviate [, firstDayOfWeek]]
- Return type: `String`
- Argument count: 1 to 3

## Behavior

Invariant English names; optional abbreviation and first day.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print WeekdayName(1)
End Sub
```

Expected output:

```text
Sunday
```

[Function index](README.md) | [API inventory](../api-inventory.md)
