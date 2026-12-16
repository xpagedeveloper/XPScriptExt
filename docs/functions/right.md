# Right

Return trailing text.

## Syntax

```text
Right(text, count)
```

- Parameters: text, count
- Return type: `String`
- Argument count: 2

## Behavior

Count uses UTF-16 units from the end.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Right("abcdef", 2)
End Sub
```

Expected output:

```text
ef
```

[Function index](README.md) | [API inventory](../api-inventory.md)
