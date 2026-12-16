# Week

Return the ISO 8601 week number (1 through 53).

## Syntax

```text
Week(date)
```

- Parameters: date
- Return type: `Integer`
- Argument count: 1

## Behavior

ISO 8601 weeks begin Monday; week 1 contains January 4.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Week("2020-12-31")
End Sub
```

Expected output:

```text
53
```

[Function index](README.md) | [API inventory](../api-inventory.md)
