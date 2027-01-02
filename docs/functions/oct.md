# Oct

Return octal text.

## Syntax

```text
Oct(number)
```

- Parameters: number
- Return type: `String`
- Argument count: 1

## Behavior

Returns octal text without a prefix. A fractional argument is rounded to the nearest integer, ties to even, before conversion. Negative values use the signed 64-bit two's-complement representation (up to 22 digits, wider than the 32-bit form in HCL/VB, matching the 64-bit Long type), so `Oct(-1)` is `1777777777777777777777`. Numeric strings are coerced, `True` is `-1` and Empty is `0`. Null, a non-numeric string or an array raises script error 13, and a value outside the signed 64-bit range raises error 6; HCL NULL propagation remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Oct(64)
End Sub
```

Expected output:

```text
100
```

[Function index](README.md) | [API inventory](../api-inventory.md)
