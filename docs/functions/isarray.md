# IsArray

Test whether a value contains an array.

## Syntax

```text
IsArray(value)
```

- Parameters: value
- Return type: `Boolean`
- Argument count: 1

## Behavior

Returns True for fixed and dynamic array descriptors, including unallocated dynamic arrays and Variant aliases. Returns False for scalar values.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Dim values() As Variant
    Print IsArray(values)
    Print IsArray(42)
End Sub
```

Expected output:

```text
True
False
```

[Function index](README.md) | [API inventory](../api-inventory.md)
