# DataType

Return the XPscript runtime type code.

## Syntax

```text
DataType(value)
```

- Parameters: value
- Return type: `Integer`
- Argument count: 1

## Behavior

A Class variable returns 34 for a user-defined instance and 9 for Nothing.

Codes: Empty 0, Null 1, Integer 2, Long 3, Single 4, Double 5, Currency 6, Date 7, String 8, Boolean 11, Byte 17, Array 8192.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print DataType(CInt(7))
End Sub
```

Expected output:

```text
2
```

[Function index](README.md) | [API inventory](../api-inventory.md)
