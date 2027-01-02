# Implode

Alias for Join; join array elements using a delimiter.

## Syntax

```text
Implode(values [, delimiter])
```

- Parameters: values [, delimiter]
- Return type: `String`
- Argument count: 1 to 2

## Behavior

Implode is identical to [Join](join.md), as in HCL LotusScript. The delimiter defaults to a space; an empty delimiter concatenates elements directly, and a scalar delimiter is converted to text. Allocated arrays are traversed in storage order, so a multi-dimensional array is joined row by row; an allocated empty array returns an empty string. Variant elements are converted to text (numbers, Boolean `True`/`False`, Empty and Null as empty text). Scalar input is converted to text, matching Join's existing extension. An unallocated dynamic array raises error 9; Type elements raise error 13. HCL instead raises Invalid Use of Null for Null elements or a Null delimiter and a type mismatch for non-array input; that stricter parity remains pending for both names.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Dim values As Variant
    values = Array("alpha", 42, True)
    Print Implode(values, "|")
    Print Implode(values)
End Sub
```

Expected output:

```text
alpha|42|True
alpha 42 True
```

[Function index](README.md) | [API inventory](../api-inventory.md)
