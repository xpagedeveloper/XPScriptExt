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

Returns the day of the week as an Integer from 1 to 7. By default Sunday is 1 and Saturday is 7, matching HCL LotusScript and XPscript. The optional `firstDayOfWeek` argument (1 = Sunday through 7 = Saturday) selects which day is numbered 1; for example Sunday 2024-03-03 is 1 by default, 7 with `firstDayOfWeek` 2 (Monday first), and 2 with 7 (Saturday first). Fractional values round ties-to-even. Accepts a Date, an OLE Automation serial or ISO date text; the OLE epoch 1899-12-30 was a Saturday, so `Weekday(0)` is 7. A first day outside 1-7 raises script error 5, unlike XPscript which wraps it; Null and invalid dates raise error 13. HCL NULL propagation remains pending.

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
