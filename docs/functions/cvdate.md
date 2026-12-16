# CVDate

XPscript alias for CDate.

## Syntax

```text
CVDate(value)
```

- Parameters: value
- Return type: `Date`
- Argument count: 1

## Behavior

Alias for CDate.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print CVDate(-1.25)
End Sub
```

Expected output:

```text
1899-12-29 06:00:00
```

[Function index](README.md) | [API inventory](../api-inventory.md)
