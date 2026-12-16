# Hour

Return the hour component of a Date.

## Syntax

```text
Hour(value)
```

- Parameters: value
- Return type: `Integer`
- Argument count: 1

## Behavior

Return the hour component of a Date.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Hour(TimeNumber(12,34,56))
End Sub
```

Expected output:

```text
12
```

[Function index](README.md) | [API inventory](../api-inventory.md)
