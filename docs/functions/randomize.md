# Randomize

Reseed the non-cryptographic pseudorandom number generator.

## Syntax

```text
Randomize [seed]
```

- Parameters: [seed]
- Return type: `Void`
- Argument count: 0 to 1

## Behavior

A statement rather than a value-returning function. Repeating an explicit seed repeats the sequence.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Dim value As Double
    Randomize 1
    value = Rnd()
    Randomize 1
    Print value = Rnd()
End Sub
```

Expected output:

```text
True
```

[Function index](README.md) | [API inventory](../api-inventory.md)
