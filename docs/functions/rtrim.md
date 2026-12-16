# RTrim

Remove trailing whitespace.

## Syntax

```text
RTrim(text)
```

- Parameters: text
- Return type: `String`
- Argument count: 1

## Behavior

Remove trailing whitespace.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print "[" & RTrim(" a  ") & "]"
End Sub
```

Expected output:

```text
[ a]
```

[Function index](README.md) | [API inventory](../api-inventory.md)
