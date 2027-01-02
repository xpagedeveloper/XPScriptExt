# CStr

Convert a scalar to text.

## Syntax

```text
CStr(value)
```

- Parameters: value
- Return type: `String`
- Argument count: 1

## Behavior

Converts a scalar to String with invariant numeric formatting: `.` is the decimal separator and no grouping is inserted. Boolean values render as `True`/`False`, Currency without insignificant trailing zeros, and Date in invariant ISO `YYYY-MM-DD HH:MM:SS` form rather than HCL locale format. Empty and Null convert to empty text, following XPscript rather than HCL's invalid-use-of-Null error. Arrays raise script error 13; whole lists and Class references are rejected at compile time.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print CStr(42)
    Print CStr(True)
End Sub
```

Expected output:

```text
42
True
```

[Function index](README.md) | [API inventory](../api-inventory.md)
