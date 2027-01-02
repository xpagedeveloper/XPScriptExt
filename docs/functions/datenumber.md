# DateNumber

Construct a date with normalized month and day offsets.

## Syntax

```text
DateNumber(year, month, day)
```

- Parameters: year, month, day
- Return type: `Date`
- Argument count: 3

## Behavior

Constructs a Gregorian date at midnight and normalizes month/day offsets, including leap-year rollover (`1900-02-29` becomes 1900-03-01, `2000-02-29` is valid). Fractional arguments round ties-to-even and numeric strings coerce. Years are literal 1 through 9999: unlike HCL two-digit-year mapping, `DateNumber(99,1,1)` is year 99. Year outside 1..9999 raises error 5, arguments outside signed 32-bit range error 6, and Null/array arguments error 13.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print DateNumber(2024,2,29)
End Sub
```

Expected output:

```text
2024-02-29 00:00:00
```

[Function index](README.md) | [API inventory](../api-inventory.md)
