# TypeName

Return the uppercase XPscript runtime type name.

## Syntax

```text
TypeName(value)
```

- Parameters: value
- Return type: `String`
- Argument count: 1

## Behavior

A Class variable returns its uppercase class name for an instance and OBJECT for Nothing.

Returns uppercase names of contained runtime values. An array descriptor returns ARRAY.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print TypeName(CByte(7))
End Sub
```

Expected output:

```text
BYTE
```

[Function index](README.md) | [API inventory](../api-inventory.md)
