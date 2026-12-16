# TimeValue

Return the time component on the OLE epoch.

## Syntax

```text
TimeValue(value)
```

- Parameters: value
- Return type: `Date`
- Argument count: 1

## Behavior

Accepts supported date/time inputs or ISO time-only text.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print TimeValue("2024-02-29T12:34:56.123")
End Sub
```

Expected output:

```text
1899-12-30 12:34:56.123
```

[Function index](README.md) | [API inventory](../api-inventory.md)
