# Fix

Truncate toward zero.

## Syntax

```text
Fix(number)
```

- Parameters: number
- Return type: `Double`
- Argument count: 1

## Behavior

Truncates toward zero, unlike Int.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Fix(-2.3)
End Sub
```

Expected output:

```text
-2
```

[Function index](README.md) | [API inventory](../api-inventory.md)
