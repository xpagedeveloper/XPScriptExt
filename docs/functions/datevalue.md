# DateValue

Return the date component at midnight.

## Syntax

```text
DateValue(value)
```

- Parameters: value
- Return type: `Date`
- Argument count: 1

## Behavior

Sets time to midnight.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print DateValue("2024-02-29T12:34:56.123")
End Sub
```

Expected output:

```text
2024-02-29 00:00:00
```

[Function index](README.md) | [API inventory](../api-inventory.md)
