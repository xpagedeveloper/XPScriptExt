# IsDate

Test for a Date or valid supported ISO date/time text.

## Syntax

```text
IsDate(value)
```

- Parameters: value
- Return type: `Boolean`
- Argument count: 1

## Behavior

Returns True for Date values and valid supported ISO date/time text. Raw numeric OLE Automation serials, numeric text, Boolean, Empty, Null, arrays, lists and Class references (including Nothing) return False. Locale-dependent date text parsing remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print IsDate("2024-02-29")
    Print IsDate("2023-02-29")
End Sub
```

Expected output:

```text
True
False
```

[Function index](README.md) | [API inventory](../api-inventory.md)
