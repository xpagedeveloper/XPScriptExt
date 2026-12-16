# CVar

Preserve the runtime value and its type in a Variant.

## Syntax

```text
CVar(value)
```

- Parameters: value
- Return type: `Variant`
- Argument count: 1

## Behavior

Preserves the contained runtime type.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print TypeName(CVar(42))
End Sub
```

Expected output:

```text
INTEGER
```

[Function index](README.md) | [API inventory](../api-inventory.md)
