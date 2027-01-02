# IsUnknown

XPscript alias for IsEmpty.

## Syntax

```text
IsUnknown(value)
```

- Parameters: value
- Return type: `Boolean`
- Argument count: 1

## Behavior

XPscript compatibility alias for IsEmpty: returns True only for an uninitialized Variant or explicit Empty. Null, zero, empty text, arrays, lists and Class references return False. The HCL OLE IUNKNOWN value has no native representation yet, so that parity remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print IsUnknown(Empty)
End Sub
```

Expected output:

```text
True
```

[Function index](README.md) | [API inventory](../api-inventory.md)
