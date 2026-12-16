# Rnd

Return a non-cryptographic pseudorandom number from zero inclusive to one exclusive.

## Syntax

```text
Rnd([number])
```

- Parameters: [number]
- Return type: `Double`
- Argument count: 0 to 1

## Behavior

Non-cryptographic generator. An optional numeric argument is validated but the generator still advances.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Dim value As Double
    Randomize 1
    value = Rnd()
    Print value >= 0 And value < 1
End Sub
```

Expected output:

```text
True
```

[Function index](README.md) | [API inventory](../api-inventory.md)
