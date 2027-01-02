# String

Repeat the first character or integer character code.

## Syntax

```text
String(count, character)
```

- Parameters: count, character
- Return type: `String`
- Argument count: 2

## Behavior

Repeats a character `count` times. An integral `character` argument (Byte, Integer or Long) is a UTF-16 code unit, as in XPscript `Convert.ToChar`, rather than HCL's locale-sensitive ASCII/platform code; use `UString` for a Unicode scalar. Any other scalar is converted to text and its first UTF-16 code unit is repeated, so `String(2, 65.0)` repeats `6` and a supplementary first character repeats U+FFFD instead of a lone surrogate. Empty, Empty and Null character arguments repeat U+0000. Count is rounded ties-to-even, numeric text is accepted, and zero or negative counts return empty text. Results are capped at 16 MiB; a larger count, or a character code outside 0..65535, raises script error 5. A Null count or array argument raises script error 13. HCL NULL propagation and full parity remain pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print String(3, "xy")
End Sub
```

Expected output:

```text
xxx
```

[Function index](README.md) | [API inventory](../api-inventory.md)
