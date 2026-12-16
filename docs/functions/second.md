# Second

Return the second component of a Date.

## Syntax

```text
Second(value)
```

- Parameters: value
- Return type: `Integer`
- Argument count: 1

## Behavior

Return the second component of a Date.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Second(TimeNumber(12,34,56))
End Sub
```

Expected output:

```text
56
```

[Function index](README.md) | [API inventory](../api-inventory.md)
