# Time

Return host-local time on the OLE Automation epoch.

## Syntax

```text
Time()
```

- Parameters: None.
- Return type: `Date`
- Argument count: 0

## Behavior

Host-local time on the OLE Automation epoch (1899-12-30).

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Year(Time())
End Sub
```

Expected output:

```text
1899
```

[Function index](README.md) | [API inventory](../api-inventory.md)
