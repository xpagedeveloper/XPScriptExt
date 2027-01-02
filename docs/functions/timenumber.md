# TimeNumber

Construct a time with normalized offsets from the OLE epoch.

## Syntax

```text
TimeNumber(hour, minute, second)
```

- Parameters: hour, minute, second
- Return type: `Date`
- Argument count: 3

## Behavior

Constructs a Date by adding hour, minute and second offsets to the OLE Automation epoch, 1899-12-30 00:00:00, matching XPscript `OaEpoch.AddHours(hour).AddMinutes(minute).AddSeconds(second)`. Offsets are not range-checked individually: values beyond 23/59/59 and negative values normalize across day boundaries, so `TimeNumber(25,61,61)` is 1899-12-31 02:02:01 and `TimeNumber(0,0,-1)` is 1899-12-29 23:59:59. Fractional arguments round ties-to-even and numeric text is coerced. Results outside the supported Date range or arguments outside signed 32-bit range raise script error 6; Null raises error 13.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print TimeNumber(12,34,56)
End Sub
```

Expected output:

```text
1899-12-30 12:34:56
```

[Function index](README.md) | [API inventory](../api-inventory.md)
