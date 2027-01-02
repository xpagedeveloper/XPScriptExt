# Day

Return the day component of a Date.

## Syntax

```text
Day(value)
```

- Parameters: value
- Return type: `Integer`
- Argument count: 1

## Behavior

Returns the day of the month, 1 through 31. The argument is converted like `DateValue`: Date, OLE Automation serial, Empty as serial 0 (1899-12-30), Boolean, or invariant ISO text. Null, invalid text, and arrays raise error 13. Locale-dependent text parsing remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Day(DateNumber(2024,3,0))
End Sub
```

Expected output:

```text
29
```

[Function index](README.md) | [API inventory](../api-inventory.md)
