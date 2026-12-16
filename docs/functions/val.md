# Val

Parse a leading decimal number or return zero.

## Syntax

```text
Val(text)
```

- Parameters: text
- Return type: `Double`
- Argument count: 1

## Behavior

Parses a leading decimal prefix, including a valid exponent.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Val(" -12.5e2abc")
End Sub
```

Expected output:

```text
-1250
```

[Function index](README.md) | [API inventory](../api-inventory.md)
