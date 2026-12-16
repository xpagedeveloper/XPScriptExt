# Uni

Return first Unicode scalar or zero.

## Syntax

```text
Uni(text)
```

- Parameters: text
- Return type: `Integer`
- Argument count: 1

## Behavior

Returns the first Unicode scalar or zero for empty text.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Uni("😀")
End Sub
```

Expected output:

```text
128512
```

[Function index](README.md) | [API inventory](../api-inventory.md)
