# Time

Return host-local time on the OLE Automation epoch.

## Syntax

```text
Time()
```

- Parameters: None.
- Return type: `Date`
- Argument count: 0

## Behavior

Returns the current host-local time of day as a Date on the OLE Automation epoch date, 1899-12-30, matching XPscript `OaEpoch.Add(DateTime.Now.TimeOfDay)` and HCL's system-time value with date part 0/1899-12-30. `CDbl(Time())` is therefore in the range 0 to just under 1, and agrees with `Timer() / 86400` up to clock resolution and a possible midnight rollover between calls. Takes no arguments; the `Time` statement form is not implemented.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Year(Time())
End Sub
```

Expected output:

```text
1899
```

[Function index](README.md) | [API inventory](../api-inventory.md)
