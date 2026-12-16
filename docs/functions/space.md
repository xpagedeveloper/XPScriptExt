# Space

Return repeated spaces.

## Syntax

```text
Space(count)
```

- Parameters: count
- Return type: `String`
- Argument count: 1

## Behavior

Nonpositive counts return empty text. Allocation is capped.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print "[" & Space(2) & "]"
End Sub
```

Expected output:

```text
[  ]
```

[Function index](README.md) | [API inventory](../api-inventory.md)
