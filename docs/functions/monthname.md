# MonthName

Return the English month name.

## Syntax

```text
MonthName(month [, abbreviate])
```

- Parameters: month [, abbreviate]
- Return type: `String`
- Argument count: 1 to 2

## Behavior

Month range 1 through 12; optional three-letter English abbreviation.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print MonthName(2)
End Sub
```

Expected output:

```text
February
```

[Function index](README.md) | [API inventory](../api-inventory.md)
