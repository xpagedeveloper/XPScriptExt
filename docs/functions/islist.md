# IsList

Test whether a value is a list.

## Syntax

```text
IsList(value)
```

- Parameters: `value`
- Return type: `Boolean`
- Argument count: exactly 1

## Behavior

Return `True` when `value` is a declared `List` variable and `False` for scalars, arrays, `Variant` values, and `Class` references.

## Example

```xps
Sub Main()
    Dim items List As Integer
    Dim x As Integer
    Print IsList(items)
    Print IsList(x)
End Sub
```

Expected output:

```text
True
False
```

[Function index](README.md) | [API inventory](../api-inventory.md)
