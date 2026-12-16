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

Zero is false; nonzero numeric values are true. Accepts case-insensitive True and False text.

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
