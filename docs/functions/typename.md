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

Returns uppercase runtime type names: BYTE, INTEGER, LONG, SINGLE, DOUBLE, BOOLEAN, STRING, EMPTY, NULL, CURRENCY and DATE for scalar values (a Variant reports its contained type). Arrays return ARRAY. A declared list returns its element type followed by LIST, for example STRING LIST. A Type value returns its uppercase type name. A Class variable returns its concrete uppercase class name, or OBJECT for Nothing.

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
