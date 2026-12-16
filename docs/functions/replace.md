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

Start is one-based. Count -1 permits unlimited replacements. Compare 0 is ordinal; 1 folds ASCII case.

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
