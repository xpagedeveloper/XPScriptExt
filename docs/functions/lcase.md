# LCase

Convert text to lowercase.

## Syntax

```text
LCase(text)
```

- Parameters: text
- Return type: `String`
- Argument count: 1

## Behavior

Returns the lowercase representation of `text` using locale-independent Unicode lowercase mapping, so results do not depend on the host culture: `ÅÄÖ` becomes `åäö`, Greek word-final sigma is preserved (`ΟΣ` becomes `ος`), `İ` becomes `i` followed by a combining dot above, and `ß` is unchanged. This intentionally differs from XPscript, which lowercases with the current culture. An empty string returns an empty string. Scalar arguments are coerced to text first, so `LCase(123)` returns `"123"` and `LCase(True)` returns `"true"`; `Empty` and `Null` coerce to an empty string. An array argument raises script error 13; unlike the Formula Language `@LowerCase`, LotusScript `LCase` has no array overload.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print LCase("ABC")
End Sub
```

Expected output:

```text
abc
```

[Function index](README.md) | [API inventory](../api-inventory.md)
