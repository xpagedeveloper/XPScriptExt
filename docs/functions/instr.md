# InStr

Return a one-based match position or zero.

## Syntax

```text
InStr([start,] text, find [, compare])
```

- Parameters: [start,] text, find [, compare]
- Return type: `Integer`
- Argument count: 2 to 4

## Behavior

Two arguments start at 1. Three arguments specify start, text, find; a fourth selects compare mode 0 or 1. Positions count UTF-16 units.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print InStr("abcd","bc")
End Sub
```

Expected output:

```text
2
```

[Function index](README.md) | [API inventory](../api-inventory.md)
