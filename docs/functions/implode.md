# Implode

Join array elements using a delimiter.

## Syntax

```text
Implode(values [, delimiter])
```

- Parameters: `values [, delimiter]`
- Return type: `String`
- Argument count: 1 to 2

## Behavior

Join the elements of a one-dimensional array `values` into a single string separated by `delimiter` (defaulting to a single space when omitted), using the same runtime implementation as `Join`.

## Example

```xps
Sub Main()
    Dim parts(1 To 3) As String
    parts(1) = "a"
    parts(2) = "b"
    parts(3) = "c"
    Print Implode(parts, "-")
End Sub
```

Expected output:

```text
a-b-c
```

[Function index](README.md) | [API inventory](../api-inventory.md)
