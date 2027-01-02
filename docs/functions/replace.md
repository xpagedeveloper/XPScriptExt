# Replace

Replace matching scalar text, retaining the prefix.

## Syntax

```text
Replace(text, find, replacement [, start [, count [, compare]]])
```

- Parameters: text, find, replacement [, start [, count [, compare]]]
- Return type: `String`
- Argument count: 3 to 6

## Behavior

Scalar text is searched in UTF-16 code units, left to right without overlapping matches, and replacements are not rescanned. Start is one-based and the prefix before it is retained unchanged; a start below 1 is clamped to 1 and a start beyond the text returns it unchanged. Count limits replacements: 0 returns the text unchanged and any negative count, including the default -1, permits unlimited replacements. An empty find returns the text unchanged; an empty replacement removes matches. Compare 0 is ordinal and 1 folds ASCII case only, so non-ASCII case pairs do not match; other compare values raise script error 5, unlike XPscript culture-sensitive comparison and HCL pitch-insensitive modes and Option Compare, which remain pending. Scalar source, find and replacement values are coerced to text; Empty and Null become empty text, with HCL NULL propagation still pending. Array arguments raise script error 13: the HCL LotusScript array replacement overload remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Replace("a-a-a","a","b")
End Sub
```

Expected output:

```text
b-b-b
```

[Function index](README.md) | [API inventory](../api-inventory.md)
