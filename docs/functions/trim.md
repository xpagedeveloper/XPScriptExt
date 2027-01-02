# Trim

Remove surrounding whitespace.

## Syntax

```text
Trim(text)
```

- Parameters: text
- Return type: `String`
- Argument count: 1

## Behavior

Removes leading and trailing Unicode whitespace — spaces, tabs, carriage returns, line feeds, NBSP, em spaces and other Unicode whitespace — matching XPscript `String.Trim` and the owner-approved `LTrim`/`RTrim` rule, rather than HCL spaces-only Trim. Interior whitespace is preserved unchanged; unlike `FullTrim`, runs are not collapsed. Scalar arguments are converted to text first; Empty and Null return empty text, and an array argument raises script error 13. HCL NULL propagation and full parity remain pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Trim("  a  ")
End Sub
```

Expected output:

```text
a
```

[Function index](README.md) | [API inventory](../api-inventory.md)
