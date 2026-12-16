# Int

Round down toward negative infinity.

## Syntax

```text
Int(number)
```

- Parameters: number
- Return type: `Double`
- Argument count: 1

## Behavior

Rounds toward negative infinity, unlike Fix.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Int(-2.3)
End Sub
```

Expected output:

```text
-3
```

[Function index](README.md) | [API inventory](../api-inventory.md)
