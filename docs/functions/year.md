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

Return the year component of a Date.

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
