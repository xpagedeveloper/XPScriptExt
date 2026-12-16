# Left

Return leading text.

## Syntax

```text
Left(text, count)
```

- Parameters: text, count
- Return type: `String`
- Argument count: 2

## Behavior

Count uses UTF-16 units. Nonpositive counts return empty text.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Left("abcdef", 2)
End Sub
```

Expected output:

```text
ab
```

[Function index](README.md) | [API inventory](../api-inventory.md)
