# Erl

Return the physical source line of the last captured error, or zero.

## Syntax

```text
Erl()
```

- Parameters: None.
- Return type: `Integer`
- Argument count: 0

## Behavior

One-based physical line in the original file, including an include file. Save the example exactly as shown.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    On Error Resume Next
    Error 123, "Invalid input"
    Print Erl()
End Sub
```

Expected output:

```text
3
```

[Function index](README.md) | [API inventory](../api-inventory.md)
