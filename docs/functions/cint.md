# CInt

Convert a scalar to Integer.

## Syntax

```text
CInt(value)
```

- Parameters: value
- Return type: `Integer`
- Argument count: 1

## Behavior

Signed 32-bit Integer. Rounds to nearest, ties to even.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print CInt(2.5)
    Print CInt(3.5)
End Sub
```

Expected output:

```text
2
4
```

[Function index](README.md) | [API inventory](../api-inventory.md)
