# CDbl

Convert a scalar to Double.

## Syntax

```text
CDbl(value)
```

- Parameters: value
- Return type: `Double`
- Argument count: 1

## Behavior

Converts a scalar to Double. Numeric text uses invariant decimal syntax with optional surrounding whitespace and exponent; a comma decimal separator is rejected rather than locale-parsed. True converts to -1, False and Empty to 0, Currency to its numeric value, and Date to its OLE Automation serial including the negative-fraction convention. Null, non-numeric text and arrays raise script error 13; non-finite results such as `inf`/`NaN` text raise script error 6.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print CDbl("3.5")
End Sub
```

Expected output:

```text
3.5
```

[Function index](README.md) | [API inventory](../api-inventory.md)
