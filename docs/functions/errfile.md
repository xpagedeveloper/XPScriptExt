# ErrFile

Return the original failing source file name, or an empty string.

## Syntax

```text
ErrFile()
```

- Parameters: None.
- Return type: `String`
- Argument count: 0

## Behavior

Returns the source basename, including extension. Save the example as reference.xps. The value is empty for pathless compilation.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    On Error Resume Next
    Error 123, "Invalid input"
    Print ErrFile()
End Sub
```

Expected output:

```text
reference.xps
```

[Function index](README.md) | [API inventory](../api-inventory.md)
