# DateValue

Return the date component at midnight.

## Syntax

```text
DateValue(value)
```

- Parameters: value
- Return type: `Date`
- Argument count: 1

## Behavior

Returns the calendar-date component at midnight. Accepts a Date, an OLE Automation serial (including numeric text and the negative-fraction convention), Empty as serial 0, Boolean as serial 1/0, and invariant ISO date/time text (`YYYY-MM-DD` with optional `T` or space time). Locale-dependent HCL/XPscript text formats such as `02/29/2024` are not parsed and raise error 13, as do invalid dates, Null, arrays, and serials outside the supported range.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print DateValue("2024-02-29T12:34:56.123")
End Sub
```

Expected output:

```text
2024-02-29 00:00:00
```

[Function index](README.md) | [API inventory](../api-inventory.md)
