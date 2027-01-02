# Fix

Truncate toward zero.

## Syntax

```text
Fix(number)
```

- Parameters: number
- Return type: `Double`
- Argument count: 1

## Behavior

Truncates toward zero, so negative values move up (`Fix(-2.9)` is `-2`), unlike `Int`, which rounds toward negative infinity. Numeric strings are coerced, `True` is `-1` and Empty is `0`. Null, a non-numeric string or an array raises script error 13; HCL LotusScript NULL propagation remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Fix(-2.3)
End Sub
```

Expected output:

```text
-2
```

[Function index](README.md) | [API inventory](../api-inventory.md)
