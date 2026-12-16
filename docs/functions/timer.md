# Timer

Return local seconds since midnight.

## Syntax

```text
Timer()
```

- Parameters: None.
- Return type: `Double`
- Argument count: 0

## Behavior

Seconds since local midnight, including fractional seconds.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Dim value As Double
    value = Timer()
    Print value >= 0 And value < 86400
End Sub
```

Expected output:

```text
True
```

[Function index](README.md) | [API inventory](../api-inventory.md)
