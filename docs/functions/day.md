# Day

Return the day component of a Date.

## Syntax

```text
Day(value)
```

- Parameters: value
- Return type: `Integer`
- Argument count: 1

## Behavior

Return the day component of a Date.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Day(DateNumber(2024,3,0))
End Sub
```

Expected output:

```text
29
```

[Function index](README.md) | [API inventory](../api-inventory.md)
