# IsNull

Test for the explicit Null value.

## Syntax

```text
IsNull(value)
```

- Parameters: value
- Return type: `Boolean`
- Argument count: 1

## Behavior

Returns True only for the explicit Null value, including a Variant holding Null. Empty, numeric zero, empty text, arrays, lists and Class references (including Nothing, which is an object reference rather than Null) return False.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print IsNull(Null)
    Print IsNull(Empty)
End Sub
```

Expected output:

```text
True
False
```

[Function index](README.md) | [API inventory](../api-inventory.md)
