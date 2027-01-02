# Space

Return repeated spaces.

## Syntax

```text
Space(count)
```

- Parameters: count
- Return type: `String`
- Argument count: 1

## Behavior

Return `count` space characters (U+0020). Fractional counts round ties-to-even, as in HCL's nearest-integer rule, and numeric-string counts are accepted; Empty counts as 0 and Boolean True as -1. Nonpositive counts return empty text, matching XPscript `Space`. Null, non-numeric and array counts raise script error 13. Allocation is capped at 16 MiB: larger counts raise script error 5 instead of allocating, a deliberate bootstrap limit. Full LotusScript parity remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print "[" & Space(2) & "]"
End Sub
```

Expected output:

```text
[  ]
```

[Function index](README.md) | [API inventory](../api-inventory.md)
