# IsUnknown

XPscript alias for IsEmpty.

## Syntax

```text
IsUnknown(value)
```

- Parameters: value
- Return type: `Boolean`
- Argument count: 1

## Behavior

Alias for IsEmpty.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print IsUnknown(Empty)
End Sub
```

Expected output:

```text
True
```

[Function index](README.md) | [API inventory](../api-inventory.md)
