# CBool

Convert a scalar to Boolean.

## Syntax

```text
CBool(value)
```

- Parameters: value
- Return type: `Boolean`
- Argument count: 1

## Behavior

Zero converts to False and any nonzero number to True. The text `True` and
`False` are accepted case-insensitively and may be surrounded by whitespace,
matching XPscript `Convert.ToBoolean`; numeric text such as `"0.0"` or
`"-2"` is also converted by value, which is more permissive than
`Convert.ToBoolean`. An Empty Variant converts to False. Null, array and
non-numeric text arguments raise script error 13; HCL NULL propagation and
locale-specific text remain pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print CBool(0)
    Print CBool("True")
End Sub
```

Expected output:

```text
False
True
```

[Function index](README.md) | [API inventory](../api-inventory.md)
