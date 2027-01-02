# CCur

Convert a scalar to checked decimal Currency.

## Syntax

```text
CCur(value)
```

- Parameters: value
- Return type: `Currency`
- Argument count: 1

## Behavior

Converts to a checked decimal Currency with a 96-bit coefficient and up to
28 decimal places, like XPscript `Convert.ToDecimal`; this retains more
scale than HCL LotusScript Currency, which is fixed at four decimal places,
so exact HCL scale parity remains pending. Text is parsed exactly in
invariant decimal syntax (surrounding whitespace and an exponent are
accepted), excess scale rounds ties to even, and values beyond the
coefficient bound raise script error 6. `True` converts to 1, `False` and
an Empty Variant to 0. Null, array, non-numeric and comma-decimal text
raise script error 13; locale-specific text and HCL NULL propagation remain
pending. Extreme intermediate-operation parity is also pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print CCur("0.1") + CCur("0.2")
End Sub
```

Expected output:

```text
0.3
```

[Function index](README.md) | [API inventory](../api-inventory.md)
