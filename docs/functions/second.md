# Second

Return the second component of a Date.

## Syntax

```text
Second(value)
```

- Parameters: value
- Return type: `Integer`
- Argument count: 1

## Behavior

Returns the second component (0-59) of a date/time value, truncating fractional seconds. Accepts a Date, an OLE Automation serial number, ISO date/time text, or a scalar coerced through the same conversion as `CDate`; Empty converts to the OLE epoch (1899-12-30 00:00:00), so `Second(Empty)` is 0. Null, invalid date text and arrays raise script error 13. HCL NULL propagation remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Second(TimeNumber(12,34,56))
End Sub
```

Expected output:

```text
56
```

[Function index](README.md) | [API inventory](../api-inventory.md)
