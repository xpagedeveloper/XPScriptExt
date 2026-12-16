# Error$

Alias for Error; return the current or numbered error description.

## Syntax

```text
Error$([number])
```

- Parameters: [number]
- Return type: `String`
- Argument count: 0 to 1

## Behavior

Alias for Error(). The bare form reads the captured description.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    On Error Resume Next
    Error 123, "Invalid input"
    Print Error$
    Print Error$(53)
End Sub
```

Expected output:

```text
Invalid input
File not found
```

[Function index](README.md) | [API inventory](../api-inventory.md)
