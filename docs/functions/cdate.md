# CDate

Convert a value to Date, including an OLE Automation serial.

## Syntax

```text
CDate(value)
```

- Parameters: value
- Return type: `Date`
- Argument count: 1

## Behavior

Accepts invariant ISO date/time text and OLE Automation serials.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print CDate("2024-02-29")
End Sub
```

Expected output:

```text
2024-02-29 00:00:00
```

[Function index](README.md) | [API inventory](../api-inventory.md)
