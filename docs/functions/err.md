# Err

Return the last captured script error number, or zero.

## Syntax

```text
Err()
```

- Parameters: None.
- Return type: `Integer`
- Argument count: 0

## Behavior

Returns zero before capture. Explicit Resume clears the stored error.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    On Error Resume Next
    Error 123, "Invalid input"
    Print Err()
End Sub
```

Expected output:

```text
123
```

[Function index](README.md) | [API inventory](../api-inventory.md)
