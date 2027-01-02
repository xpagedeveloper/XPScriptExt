# IsNumeric

Test whether a scalar is numeric or contains numeric text.

## Syntax

```text
IsNumeric(value)
```

- Parameters: value
- Return type: `Boolean`
- Argument count: 1

## Behavior

Returns True for numeric scalar values including Currency, and for text in invariant finite decimal syntax (surrounding spaces, sign, fraction and exponent). Grouping separators, radix prefixes, NaN and infinity text return False. Boolean, Date, Empty, Null, arrays, lists and Class references return False. Culture-sensitive numeric text remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print IsNumeric("1.25")
    Print IsNumeric("12a")
End Sub
```

Expected output:

```text
True
False
```

[Function index](README.md) | [API inventory](../api-inventory.md)
