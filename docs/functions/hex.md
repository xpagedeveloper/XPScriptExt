# Hex

Return uppercase hexadecimal text.

## Syntax

```text
Hex(number)
```

- Parameters: number
- Return type: `String`
- Argument count: 1

## Behavior

Returns uppercase hexadecimal text without a prefix. A fractional argument is rounded to the nearest integer, ties to even, before conversion. Negative values use the signed 64-bit two's-complement representation (up to 16 digits, wider than the 32-bit form in HCL/VB, matching the 64-bit Long type), so `Hex(-1)` is `FFFFFFFFFFFFFFFF`. Numeric strings are coerced, `True` is `-1` and Empty is `0`. Null, a non-numeric string or an array raises script error 13, and a value outside the signed 64-bit range raises error 6; HCL NULL propagation remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Hex(255)
End Sub
```

Expected output:

```text
FF
```

[Function index](README.md) | [API inventory](../api-inventory.md)
