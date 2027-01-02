# Fraction

Return signed fractional part.

## Syntax

```text
Fraction(number)
```

- Parameters: number
- Return type: `Double`
- Argument count: 1

## Behavior

Returns the signed fractional part: `Fraction(-2.5)` is `-0.5`, so `Fix(x) + Fraction(x)` reconstructs `x` (pairing with `Int` does not for negative values). Numeric strings are coerced, `False` and Empty are `0`. Null, a non-numeric string or an array raises script error 13; HCL LotusScript NULL propagation remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Fraction(-2.5)
End Sub
```

Expected output:

```text
-0.5
```

[Function index](README.md) | [API inventory](../api-inventory.md)
