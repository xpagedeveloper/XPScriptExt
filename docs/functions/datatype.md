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

Returns the XPscript runtime type code as an Integer: Empty 0, Null 1, Integer 2, Long 3, Single 4, Double 5, Currency 6, Date 7, String 8, Boolean 11, Byte 17 and Array 8192. A Class variable returns 34 for a user-defined instance and 9 for Nothing. Unlike HCL, the array code does not add the element type code, and whole-list inspection is not supported yet; both remain documented parity gaps.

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
