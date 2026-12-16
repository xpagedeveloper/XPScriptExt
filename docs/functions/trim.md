# Trim

Remove surrounding whitespace.

## Syntax

```text
Trim(text)
```

- Parameters: text
- Return type: `String`
- Argument count: 1

## Behavior

Remove surrounding whitespace.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Trim("  a  ")
End Sub
```

Expected output:

```text
a
```

[Function index](README.md) | [API inventory](../api-inventory.md)
