# StrConv

Convert text to upper, lower or proper case.

## Syntax

```text
StrConv(text, conversion)
```

- Parameters: text, conversion
- Return type: `String`
- Argument count: 2

## Behavior

Conversion 1 is uppercase, 2 is lowercase and 3 is proper case (first
letter of each word uppercase, the rest lowercase; apostrophes inside a
word do not start a new word). The text aliases `upper`/`uppercase`,
`lower`/`lowercase` and `proper`/`propercase` are also accepted,
case-insensitively and ignoring surrounding whitespace. Case conversion
is locale-independent Unicode (for example `ß` uppercases to `SS`),
which intentionally differs from XPscript/HCL locale-dependent casing.
Scalar text is coerced; Empty and Null become empty text. A fractional
conversion rounds ties-to-even. Any other conversion value, including a
numeric string such as `"1"`, raises script error 5; array arguments and
a Null conversion raise script error 13. Other LotusScript/VBA conversion
flags (wide/narrow, katakana/hiragana, Unicode code-page) and HCL NULL
propagation remain pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print StrConv("abc",1)
End Sub
```

Expected output:

```text
ABC
```

[Function index](README.md) | [API inventory](../api-inventory.md)
