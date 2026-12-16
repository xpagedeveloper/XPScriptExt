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

Recognizes supported ISO text and Date values; raw numeric serials are not recognized by IsDate.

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
