# Asc

Return first UTF-16 code unit or zero for empty text.

## Syntax

```text
Asc(text)
```

- Parameters: text
- Return type: `Integer`
- Argument count: 1

## Behavior

Returns the first UTF-16 code unit. Use Uni for a complete Unicode scalar.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Asc("A")
    Print Asc("😀")
    Print Asc("")
    Print Uni("😀")
End Sub
```

Expected output:

```text
65
55357
0
128512
```

[Function index](README.md) | [API inventory](../api-inventory.md)
