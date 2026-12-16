# Error

Return the current error description or look up a numbered default message.

## Syntax

```text
Error([number])
```

- Parameters: [number]
- Return type: `String`
- Argument count: 0 to 1

## Behavior

Without an argument returns the captured description. With a number returns a default message without changing the error state.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    On Error Resume Next
    Error 123, "Invalid input"
    Print Error()
    Print Error(11)
End Sub
```

Expected output:

```text
Invalid input
Division by zero
```

[Function index](README.md) | [API inventory](../api-inventory.md)
