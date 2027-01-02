# Year

Return the year component of a Date.

## Syntax

```text
Year(value)
```

- Parameters: value
- Return type: `Integer`
- Argument count: 1

## Behavior

Returns the year component (1-9999) of a date/time value. Accepts a Date, an OLE Automation serial number, ISO date/time text, or a scalar coerced through the same conversion as `CDate`; Empty and serial 0 convert to the OLE epoch, so `Year(Empty)` and `Year(0)` are 1899, and negative serials keep their date part (`Year(-1.5)` is 1899). Null, invalid date text and arrays raise script error 13. HCL NULL propagation remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Year(CDate("2024-02-29T12:34:56.123"))
End Sub
```

Expected output:

```text
2024
```

[Function index](README.md) | [API inventory](../api-inventory.md)
