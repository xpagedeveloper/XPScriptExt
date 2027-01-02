# IsEmpty

Test for an uninitialized or explicit Empty Variant.

## Syntax

```text
IsEmpty(value)
```

- Parameters: value
- Return type: `Boolean`
- Argument count: 1

## Behavior

Returns True only for an uninitialized Variant or the explicit Empty value. Null, numeric zero, empty text, False, arrays, lists and Class references (including Nothing) return False.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Dim value As Variant
    Print IsEmpty(value)
End Sub
```

Expected output:

```text
True
```

[Function index](README.md) | [API inventory](../api-inventory.md)
