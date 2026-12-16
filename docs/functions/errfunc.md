# ErrFunc

Return the original failing Function or Sub name, or an empty string.

## Syntax

```text
ErrFunc()
```

- Parameters: None.
- Return type: `String`
- Argument count: 0

## Behavior

Preserves the declaration spelling of the failing procedure, including across calls.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    On Error Resume Next
    Error 123, "Invalid input"
    Print ErrFunc()
End Sub
```

Expected output:

```text
Main
```

[Function index](README.md) | [API inventory](../api-inventory.md)
