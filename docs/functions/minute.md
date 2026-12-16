# Minute

Return the minute component of a Date.

## Syntax

```text
Minute(value)
```

- Parameters: value
- Return type: `Integer`
- Argument count: 1

## Behavior

Return the minute component of a Date.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Minute(TimeNumber(12,34,56))
End Sub
```

Expected output:

```text
34
```

[Function index](README.md) | [API inventory](../api-inventory.md)
