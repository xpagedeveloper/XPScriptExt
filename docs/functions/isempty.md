# IsEmpty

Test for an uninitialized or explicit Empty Variant.

## Syntax

```text
IsEmpty(value)
```

- Parameters: value
- Return type: `Boolean`
- Argument count: 1

## Behavior

An uninitialized Variant is Empty; numeric zero is not.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Dim value As Variant
    Print IsEmpty(value)
End Sub
```

Expected output:

```text
True
```

[Function index](README.md) | [API inventory](../api-inventory.md)
