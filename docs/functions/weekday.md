# Weekday

Return the weekday number; first day defaults to Sunday (1).

## Syntax

```text
Weekday(date [, firstDayOfWeek])
```

- Parameters: date [, firstDayOfWeek]
- Return type: `Integer`
- Argument count: 1 to 2

## Behavior

First day defaults to Sunday (1); 2 selects Monday.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Weekday("2024-02-29")
End Sub
```

Expected output:

```text
5
```

[Function index](README.md) | [API inventory](../api-inventory.md)
