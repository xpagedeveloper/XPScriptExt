# Sqr

Return square root.

## Syntax

```text
Sqr(number)
```

- Parameters: number
- Return type: `Double`
- Argument count: 1

## Behavior

Returns the Double square root of a non-negative number. A negative
argument raises script error 5 instead of returning a NaN as XPscript
`Math.Sqrt` would; this keeps script arithmetic failures as typed errors.
A numeric string is accepted and an Empty Variant converts to 0, while
`True` converts to -1 and therefore raises error 5. Null, array and
non-numeric arguments raise script error 13; HCL NULL propagation remains
pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Sqr(9)
End Sub
```

Expected output:

```text
3
```

[Function index](README.md) | [API inventory](../api-inventory.md)
