# FullTrim

Collapse spaces, tabs and newlines in scalar text. Other Unicode whitespace is preserved. The LotusScript array overload is not implemented.

## Syntax

```text
FullTrim(text)
```

- Parameters: text
- Return type: `String`
- Argument count: 1

## Behavior

Collapses ASCII spaces, tabs and CR/LF newlines, reducing each run to one space and removing runs at both ends.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print FullTrim("  a   b  ")
    Print FullTrim("a  b")
End Sub
```

Expected output:

```text
a b
a  b
```

[Function index](README.md) | [API inventory](../api-inventory.md)
