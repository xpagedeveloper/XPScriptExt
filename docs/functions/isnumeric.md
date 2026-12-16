# IsNumeric

Test whether a scalar is numeric or contains numeric text.

## Syntax

```text
IsNumeric(value)
```

- Parameters: value
- Return type: `Boolean`
- Argument count: 1

## Behavior

Boolean, Date, Null and Empty are not numeric. Text uses invariant numeric syntax.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print IsNumeric("1.25")
    Print IsNumeric("12a")
End Sub
```

Expected output:

```text
True
False
```

[Function index](README.md) | [API inventory](../api-inventory.md)
