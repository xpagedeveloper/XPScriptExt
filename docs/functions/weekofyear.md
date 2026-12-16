# WeekOfYear

Alias for Week; return the ISO 8601 week number.

## Syntax

```text
WeekOfYear(date)
```

- Parameters: date
- Return type: `Integer`
- Argument count: 1

## Behavior

Alias for ISO 8601 Week.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print WeekOfYear(DateNumber(2020,12,31))
End Sub
```

Expected output:

```text
53
```

[Function index](README.md) | [API inventory](../api-inventory.md)
