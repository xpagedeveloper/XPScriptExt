# FullTrim

Collapse whitespace in scalar text.

## Syntax

```text
FullTrim(text)
```

- Parameters: text
- Return type: `String`
- Argument count: 1

## Behavior

Collapse whitespace in scalar text.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print FullTrim("  a   b  ")
End Sub
```

Expected output:

```text
a b
```

[Function index](README.md) | [API inventory](../api-inventory.md)
