# IsScalar

Test whether a value is a scalar.

## Syntax

```text
IsScalar(value)
```

- Parameters: value
- Return type: `Boolean`
- Argument count: 1

## Behavior

Returns False for array values, including unallocated dynamic arrays. Returns True for the supported scalar values.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print IsScalar(42)
End Sub
```

Expected output:

```text
True
```

[Function index](README.md) | [API inventory](../api-inventory.md)
