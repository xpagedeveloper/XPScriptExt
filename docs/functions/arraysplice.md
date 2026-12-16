# ArraySplice

Modify an array and return the removed elements.

## Syntax

```text
ArraySplice(array, start [, count [, values...]])
```

- Return type: `Variant`
- Argument count: 2 to 32768

## Behavior

Uses zero-based positions; negative starts count from the end. Omitted count removes through the end. Source mutations are committed only after validation. Fixed arrays cannot change size.

## Example

```xps
Sub Main()
    Dim a As Variant
    a = Array(1, 2, 3)
    Print Join(ArraySplice(a, 1, 1, 9), ",")
    Print Join(a, ",")
End Sub
```

Expected output:

```text
2
1,9,3
```

[Function index](README.md) | [API inventory](../api-inventory.md)
