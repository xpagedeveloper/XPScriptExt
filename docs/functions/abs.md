# Abs

Return absolute value.

## Syntax

```text
Abs(number)
```

- Parameters: number
- Return type: `Double`
- Argument count: 1

## Behavior

Returns the absolute value as a `Double`, following XPscript's `Math.Abs(Convert.ToDouble(value))`. Numeric strings coerce, `True` coerces to -1 (so `Abs(True)` is 1), and Empty coerces to 0. The Integer minimum widens to 2147483648 instead of overflowing; the Long minimum converts through Double, so it prints as 9223372036854776000. Null, array and non-numeric arguments raise script error 13. HCL LotusScript instead returns the argument's own data type and propagates NULL; that type/NULL parity remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Abs(-4)
End Sub
```

Expected output:

```text
4
```

[Function index](README.md) | [API inventory](../api-inventory.md)
