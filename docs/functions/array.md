# Array

Create an allocated Variant array from values.

## Syntax

```text
Array(value1, value2, ...)
```

- Return type: `Variant`
- Argument count: 0 to 32768

## Behavior

Creates a zero-based array of scalar Variant values. Zero arguments produce an allocated empty array. Nested arrays are not supported. The existing array bounds limit applies.

## Example

```xps
Sub Main()
    Print Join(Array(1, "two", True), "|")
End Sub
```

Expected output:

```text
1|two|True
```

[Function index](README.md) | [API inventory](../api-inventory.md)
