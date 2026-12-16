# ArrayGetIndex

Return the first matching array index or Null.

## Syntax

```text
ArrayGetIndex(array, value [, compare])
```

- Return type: `Variant`
- Argument count: 2 to 3

## Behavior

Returns a Long index or Null. Compares scalar text; an odd compare value enables case-insensitive comparison. The default follows Option Compare Case or NoCase; an explicit compare argument overrides it. Comparison is invariant; host locale parity remains pending.

## Example

```xps
Sub Main()
    Print ArrayGetIndex(Array("a", "B"), "b", 1)
End Sub
```

Expected output:

```text
1
```

[Function index](README.md) | [API inventory](../api-inventory.md)
