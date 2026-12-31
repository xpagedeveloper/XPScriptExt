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

Two arguments start at 1. Three arguments specify a positive one-based start, text and find; a fourth selects compare mode 0 or 1. A nonpositive start raises script error 5. An empty source returns 0, an empty find returns the start when it is in range, and a start beyond the source returns 0. Positions count UTF-16 code units. Mode 1 folds ASCII letters only; HCL LotusScript's pitch-insensitive modes 4 and 5 and module-level Option Compare are not implemented yet.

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
