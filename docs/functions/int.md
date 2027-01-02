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

Rounds toward negative infinity, so negative values move down (`Int(-2.1)` is `-3`), unlike `Fix`, which truncates toward zero. Numeric strings are coerced, `True` is `-1` and Empty is `0`. Null, a non-numeric string or an array raises script error 13; HCL LotusScript NULL propagation remains pending.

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
