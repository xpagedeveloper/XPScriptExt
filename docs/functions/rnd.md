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

Returns a non-cryptographic pseudorandom Double in the range 0 inclusive to 1 exclusive. `Randomize` with a seed makes the sequence deterministic: reseeding with the same value repeats it, while the exact sequence is platform-specific in HCL LotusScript and is not guaranteed to match another implementation. An optional numeric argument is validated (numeric strings, `True` and Empty are accepted) but, following XPscript, the generator advances regardless of its value, unlike VB where `Rnd(0)` repeats the last value and a negative argument reseeds. Null, a non-numeric string or an array argument raises script error 13.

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
