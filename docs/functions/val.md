# Val

Parse a leading decimal number or return zero.

## Syntax

```text
Val(text)
```

- Parameters: text
- Return type: `Double`
- Argument count: 1

## Behavior

Parses a leading invariant decimal number after leading whitespace: an optional sign, digits with an optional decimal point (or a leading decimal point with digits), and an optional exponent with digits; an incomplete exponent is ignored. Parsing stops at the first character that is not part of the number, so commas, currency symbols, underscores and internal spaces end the value, and text with no leading number returns 0. The decimal point is always `.`, independent of locale. Scalar arguments are converted to text first; Empty and Null return 0, and an array argument raises script error 13. HCL radix prefixes (`&B`, `&O`, `&H`), `D` exponents, type suffixes, stripping whitespace inside the number, NULL propagation and full parity remain pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Val(" -12.5e2abc")
End Sub
```

Expected output:

```text
-1250
```

[Function index](README.md) | [API inventory](../api-inventory.md)
