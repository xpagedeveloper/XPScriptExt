# Sgn

Return negative one, zero or positive one.

## Syntax

```text
Sgn(number)
```

- Parameters: number
- Return type: `Integer`
- Argument count: 1

## Behavior

Returns the Integer -1 for a negative number, 0 for zero and 1 for a
positive number, matching XPscript `Math.Sign` and HCL LotusScript. A
numeric string is accepted, `True` converts to -1, `False` and an Empty
Variant convert to 0. Null, array and non-numeric arguments raise script
error 13; HCL NULL propagation remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Sgn(-4)
End Sub
```

Expected output:

```text
-1
```

[Function index](README.md) | [API inventory](../api-inventory.md)
