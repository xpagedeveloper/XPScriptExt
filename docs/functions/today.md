# Today

Return current host-local date at midnight.

## Syntax

```text
Today()
```

- Parameters: None.
- Return type: `Date`
- Argument count: 0

## Behavior

Returns the current host-local calendar date at midnight as a Date, matching XPscript `DateTime.Today`. The serial value is a whole number of days, the time components are all zero, and it agrees with `DateValue(Now())` up to a possible midnight rollover between calls. Takes no arguments and may be written with or without parentheses; `Date()` is the same value.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Hour(Today())
End Sub
```

Expected output:

```text
0
```

[Function index](README.md) | [API inventory](../api-inventory.md)
