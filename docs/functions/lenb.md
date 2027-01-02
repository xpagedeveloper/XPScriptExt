# LenB

Count bytes in the program charset in scalar text.

## Syntax

```text
LenB(text)
```

- Parameters: text
- Return type: `Integer`
- Argument count: 1

## Behavior

Counts the bytes produced by encoding scalar text in the program charset (UTF-8 by default, or the `Option Charset` selection), without a byte-order mark. Empty text returns 0. For example, in UTF-8 `LenB("å")` is 2, `LenB("€")` is 3 and `LenB("😀")` is 4; in UTF-16 `LenB("abc")` is 6; in ISO-8859-1 each character counts as one byte, including an unrepresentable character encoded as `?`. Scalar values are coerced to text before counting, so `LenB(12345)` is 5 and `LenB(True)` is 4; Empty and Null return 0. An array or Type value raises script error 13, and a byte count above the signed 32-bit Integer range raises script error 6.

This is an intentional XPScriptExt deviation: `LenB` counts program-charset bytes of scalar text, consistent with `LeftB` and `InStrB`, rather than HCL LotusScript's internal-Unicode length or variable storage size; use `LenBP` for scalar and Type storage widths. It also differs from XPscript's host/Latin-1 byte encoding. HCL NULL propagation and full LotusScript parity remain pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print LenB("å")
End Sub
```

Expected output:

```text
2
```

[Function index](README.md) | [API inventory](../api-inventory.md)
