# CStr

Convert a scalar to text.

## Syntax

```text
CStr(value)
```

- Parameters: value
- Return type: `String`
- Argument count: 1

## Behavior

Null and Empty convert to empty text. Numeric formatting is invariant.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print CStr(42)
    Print CStr(True)
End Sub
```

Expected output:

```text
42
True
```

[Function index](README.md) | [API inventory](../api-inventory.md)
