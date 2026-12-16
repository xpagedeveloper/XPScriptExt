# Round

Round to nearest, ties to even, with 0 to 15 digits.

## Syntax

```text
Round(number [, digits])
```

- Parameters: number [, digits]
- Return type: `Double`
- Argument count: 1 to 2

## Behavior

Digits defaults to 0; accepted range is 0 through 15. Midpoints round to even.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Round(2.5)
End Sub
```

Expected output:

```text
2
```

[Function index](README.md) | [API inventory](../api-inventory.md)
