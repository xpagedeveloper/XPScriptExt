# Log

Return natural logarithm.

## Syntax

```text
Log(number)
```

- Parameters: number
- Return type: `Double`
- Argument count: 1

## Behavior

Returns the natural (base e) logarithm, so `Log(1)` is `0` and `Exp(Log(x))` reconstructs a positive `x`. The argument must be positive: zero, a negative value, Empty (coerced to `0`) or `True` (coerced to `-1`) raises script error 5. Numeric strings are coerced; Null, a non-numeric string or an array raises error 13. HCL LotusScript NULL propagation remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Log(1)
End Sub
```

Expected output:

```text
0
```

[Function index](README.md) | [API inventory](../api-inventory.md)
