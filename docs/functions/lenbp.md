# LenBP

Return the byte length of text or the storage width of a scalar.

## Syntax

```text
LenBP(value)
```

- Parameters: value
- Return type: `Integer`
- Argument count: 1

## Behavior

Strings and scalar Variant expressions use the program charset (UTF-8 by default). Numeric scalar values use their language storage widths. Empty returns zero. Null raises error 94. Type values use the sum of their member sizes, including nested Type values and array members, without host memory padding. Top-level arrays and lists are rejected. This logical size policy has not been verified against the reference runtime.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print LenBP("å")
End Sub
```

Expected output:

```text
2
```

[Function index](README.md) | [API inventory](../api-inventory.md)
