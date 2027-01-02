# Tan

Return tangent in radians.

## Syntax

```text
Tan(number)
```

- Parameters: number
- Return type: `Double`
- Argument count: 1

## Behavior

Returns the Double tangent of an angle in radians, matching XPscript
`Math.Tan` and HCL LotusScript. A numeric string is accepted, `True`
converts to -1 and an Empty Variant to 0. Null, array and non-numeric
arguments raise script error 13; HCL NULL propagation remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Tan(0)
End Sub
```

Expected output:

```text
0
```

[Function index](README.md) | [API inventory](../api-inventory.md)
