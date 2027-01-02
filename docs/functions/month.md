# Month

Return the month component of a Date.

## Syntax

```text
Month(value)
```

- Parameters: value
- Return type: `Integer`
- Argument count: 1

## Behavior

Returns the month of the year, 1 through 12. The argument is converted like `DateValue`: Date, OLE Automation serial (0 and Empty are 1899-12-30), Boolean, or invariant ISO text. Null, invalid text, arrays, and out-of-range serials raise error 13. Locale-dependent text parsing remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Month(CDate("2024-02-29"))
End Sub
```

Expected output:

```text
2
```

[Function index](README.md) | [API inventory](../api-inventory.md)
