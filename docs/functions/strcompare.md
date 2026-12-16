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

Compare 0 is ordinal UTF-16; 1 folds ASCII case.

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
