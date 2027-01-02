# TimeValue

Return the time component on the OLE epoch.

## Syntax

```text
TimeValue(value)
```

- Parameters: value
- Return type: `Date`
- Argument count: 1

## Behavior

Returns the time-of-day component of a date/time value as a Date on the OLE Automation epoch date, 1899-12-30, matching XPscript `OaEpoch.Add(CDat(value).TimeOfDay)`. Accepts a Date, an OLE Automation serial (including negative serials, whose fraction encodes a positive time of day, so `TimeValue(-1.5)` is noon), ISO date/time text, or ISO time-only text such as `"12:34:56.123"`. Empty converts to midnight on the epoch. Out-of-range time text, Null and invalid values raise script error 13. Culture-specific time text parsing remains pending; only invariant ISO forms are accepted.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print TimeValue("2024-02-29T12:34:56.123")
End Sub
```

Expected output:

```text
1899-12-30 12:34:56.123
```

[Function index](README.md) | [API inventory](../api-inventory.md)
