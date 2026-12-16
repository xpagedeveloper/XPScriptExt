# Str

Format numeric values with a leading space for nonnegative values.

## Syntax

```text
Str(value)
```

- Parameters: value
- Return type: `String`
- Argument count: 1

## Behavior

Format numeric values with a leading space for nonnegative values.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print "[" & Str(42) & "]"
End Sub
```

Expected output:

```text
[ 42]
```

[Function index](README.md) | [API inventory](../api-inventory.md)
