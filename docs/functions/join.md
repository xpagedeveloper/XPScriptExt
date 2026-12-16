# Join

Join array elements using a delimiter.

## Syntax

```text
Join(values [, delimiter])
```

- Return type: `String`
- Argument count: 1 to 2

## Behavior

Defaults to a space delimiter. Scalar input is converted to text. Allocated arrays are traversed in storage order.

## Example

```xps
Sub Main()
    Print Join(Split("a b"), ",")
End Sub
```

Expected output:

```text
a,b
```

[Function index](README.md) | [API inventory](../api-inventory.md)
