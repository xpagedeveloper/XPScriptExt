# IsNull

Test for the explicit Null value.

## Syntax

```text
IsNull(value)
```

- Parameters: value
- Return type: `Boolean`
- Argument count: 1

## Behavior

Null is distinct from Empty and empty text.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print IsNull(Null)
    Print IsNull(Empty)
End Sub
```

Expected output:

```text
True
False
```

[Function index](README.md) | [API inventory](../api-inventory.md)
