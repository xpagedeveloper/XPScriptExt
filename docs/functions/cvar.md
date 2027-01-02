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

Preserves the contained runtime value and type in a Variant without coercion: Integer, Long, String, Boolean, Empty, Null, Currency, Date and Array values keep their identity, so TypeName, DataType, IsEmpty and IsNull observe the original type. Class references are rejected at compile time.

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
