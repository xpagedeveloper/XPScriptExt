# Chr

Convert a UTF-16 code unit to text.

## Syntax

```text
Chr(code)
```

- Parameters: code
- Return type: `String`
- Argument count: 1

## Behavior

An isolated surrogate is represented by a replacement character.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Chr(65)
End Sub
```

Expected output:

```text
A
```

[Function index](README.md) | [API inventory](../api-inventory.md)
