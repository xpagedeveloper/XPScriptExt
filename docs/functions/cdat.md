# CDat

Alias for CDate.

## Syntax

```text
CDat(value)
```

- Parameters: value
- Return type: `Date`
- Argument count: 1

## Behavior

Alias for CDate. Numeric values and numeric text are OLE Automation serials (0 is 1899-12-30, negative fractions encode a positive time of day); Empty is serial 0, True is serial 1 and False serial 0, and Currency converts through its numeric value. Text otherwise uses invariant ISO date/time syntax (`YYYY-MM-DD`, optional `T`/space time and milliseconds). This deterministic ISO parsing intentionally replaces HCL locale-dependent date text; other locale formats are pending. Null, invalid text, serials outside the supported range and arrays raise script error 13.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print CDat(1)
End Sub
```

Expected output:

```text
1899-12-31 00:00:00
```

[Function index](README.md) | [API inventory](../api-inventory.md)
