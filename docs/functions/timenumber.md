# TimeNumber

Construct a time with normalized offsets from the OLE epoch.

## Syntax

```text
TimeNumber(hour, minute, second)
```

- Parameters: hour, minute, second
- Return type: `Date`
- Argument count: 3

## Behavior

Normalizes hour, minute and second offsets from 1899-12-30.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print TimeNumber(12,34,56)
End Sub
```

Expected output:

```text
1899-12-30 12:34:56
```

[Function index](README.md) | [API inventory](../api-inventory.md)
