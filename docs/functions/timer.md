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

Returns the host-local time elapsed since midnight in seconds, including fractional seconds at millisecond resolution, as a Double in the range 0 to just under 86400. Matches XPscript `DateTime.Now.TimeOfDay.TotalSeconds` and HCL's elapsed-since-midnight definition, and agrees with `CDbl(Time()) * 86400` up to clock resolution and a possible midnight rollover between calls. Successive calls are non-decreasing except across midnight. Takes no arguments and may be written with or without parentheses.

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
