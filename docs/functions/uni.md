# Uni

Return first Unicode scalar or zero.

## Syntax

```text
Uni(text)
```

- Parameters: text
- Return type: `Integer`
- Argument count: 1

## Behavior

Returns the Unicode scalar value of the first character, following XPscript `Rune.GetRuneAt`, so a supplementary character returns its full code point (for example 128512) rather than a UTF-16 surrogate; use `Asc` for the first UTF-16 code unit. Empty text, Empty and Null return 0. Other scalars are converted to text first, and an array argument raises script error 13. HCL NULL propagation and full parity remain pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Uni("😀")
End Sub
```

Expected output:

```text
128512
```

[Function index](README.md) | [API inventory](../api-inventory.md)
