# StrCompare

Compare two strings; return -1, 0 or 1.

## Syntax

```text
StrCompare(left, right [, compare])
```

- Parameters: left, right [, compare]
- Return type: `Integer`
- Argument count: 2 to 3

## Behavior

Compare two scalar texts and return -1, 0 or 1. `StrComp` is an alias. Comparison is ordinal by UTF-16 code unit, so a supplementary character orders by its leading surrogate. Compare mode 0 (the default) is case-sensitive; mode 1 folds ASCII case only, so for example Å and å remain different. This deterministic ordering intentionally differs from XPscript current-culture comparison and HCL collation. Scalar values coerce to text and Empty/Null become empty text. Fractional modes round ties-to-even and numeric-string modes are accepted. Array operands and Null or non-numeric modes raise script error 13; other modes, including HCL platform mode 2 and pitch modes 4 and 5, raise error 5. Option Compare, pitch-insensitive and culture-sensitive collation, HCL NULL propagation and full parity remain pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print StrCompare("a","b")
End Sub
```

Expected output:

```text
-1
```

[Function index](README.md) | [API inventory](../api-inventory.md)
