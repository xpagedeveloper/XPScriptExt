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

Conversion 1 is uppercase, 2 lowercase, 3 proper case; corresponding text names are also accepted.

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
