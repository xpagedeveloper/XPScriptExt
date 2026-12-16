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

Normalizes month and day offsets. Year range is 1 through 9999.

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
