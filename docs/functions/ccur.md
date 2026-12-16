# CCur

Convert a scalar to checked decimal Currency.

## Syntax

```text
CCur(value)
```

- Parameters: value
- Return type: `Currency`
- Argument count: 1

## Behavior

Checked decimal coefficient up to 96 bits with up to 28 decimal places. Extreme intermediate-operation parity is pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print CCur("0.1") + CCur("0.2")
End Sub
```

Expected output:

```text
0.3
```

[Function index](README.md) | [API inventory](../api-inventory.md)
