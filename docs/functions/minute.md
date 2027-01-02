# Minute

Return the minute component of a Date.

## Syntax

```text
Minute(value)
```

- Parameters: value
- Return type: `Integer`
- Argument count: 1

## Behavior

Returns the minute of the hour, 0 through 59; seconds and milliseconds do not round it up. The argument is converted like `DateValue`: Date, OLE Automation serial, Empty as serial 0, Boolean, or invariant ISO text. Null, invalid text, and arrays raise error 13. Locale-dependent text parsing remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Minute(TimeNumber(12,34,56))
End Sub
```

Expected output:

```text
34
```

[Function index](README.md) | [API inventory](../api-inventory.md)
