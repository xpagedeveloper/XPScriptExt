# Hour

Return the hour component of a Date.

## Syntax

```text
Hour(value)
```

- Parameters: value
- Return type: `Integer`
- Argument count: 1

## Behavior

Returns the hour of the day, 0 through 23. The argument is converted like `DateValue`: Date, OLE Automation serial (negative fractions encode a positive time of day, so -0.25 is 06:00), Empty as serial 0, Boolean, or invariant ISO text. Null, invalid text, and arrays raise error 13. Locale-dependent text parsing remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Hour(TimeNumber(12,34,56))
End Sub
```

Expected output:

```text
12
```

[Function index](README.md) | [API inventory](../api-inventory.md)
