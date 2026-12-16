# Month

Return the month component of a Date.

## Syntax

```text
Month(value)
```

- Parameters: value
- Return type: `Integer`
- Argument count: 1

## Behavior

Return the month component of a Date.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Month(CDate("2024-02-29"))
End Sub
```

Expected output:

```text
2
```

[Function index](README.md) | [API inventory](../api-inventory.md)
