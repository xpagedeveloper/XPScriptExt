# CDbl

Convert a scalar to Double.

## Syntax

```text
CDbl(value)
```

- Parameters: value
- Return type: `Double`
- Argument count: 1

## Behavior

Numeric text uses invariant decimal syntax. Date values convert to OLE Automation serials.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print CDbl("3.5")
End Sub
```

Expected output:

```text
3.5
```

[Function index](README.md) | [API inventory](../api-inventory.md)
