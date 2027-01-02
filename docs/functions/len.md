# Len

Count UTF-16 code units in scalar text.

## Syntax

```text
Len(text)
```

- Parameters: text
- Return type: `Integer`
- Argument count: 1

## Behavior

Counts UTF-16 code units in the scalar text representation, not program-charset bytes (`LenB`), complete-character bytes (`LenBP`) or character columns (`LenC`). A supplementary character counts as 2 units and a combining mark counts separately. The empty string, `Empty` and `Null` return 0. Other scalars are coerced to text first, so `Len(12345)` is 5 and `Len(True)` is 4; array, list and Type arguments raise script error 13. The result is an `Integer`; a length beyond the signed 32-bit range raises script error 6.

This follows XPscript scalar-text semantics. HCL LotusScript instead returns the storage size for numeric values and raises an error for `Len(NULL)`; that numeric-storage and NULL behavior remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Len("abc")
End Sub
```

Expected output:

```text
3
```

[Function index](README.md) | [API inventory](../api-inventory.md)
