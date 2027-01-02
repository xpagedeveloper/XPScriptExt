# UCase

Convert text to uppercase.

## Syntax

```text
UCase(text)
```

- Parameters: text
- Return type: `String`
- Argument count: 1

## Behavior

Converts text with locale-independent Unicode uppercase mapping, mirroring `LCase`: `ß` becomes `SS`, `ﬁ` becomes `FI`, and `i` becomes `I` regardless of host culture, unlike XPscript current-culture `ToUpper`. Scalar arguments are converted to text first; Empty and Null return empty text, and an array argument raises script error 13. HCL NULL propagation, locale-specific casing and full parity remain pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print UCase("abc")
End Sub
```

Expected output:

```text
ABC
```

[Function index](README.md) | [API inventory](../api-inventory.md)
