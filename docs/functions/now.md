# Now

Return current host-local date and time.

## Syntax

```text
Now()
```

- Parameters: None.
- Return type: `Date`
- Argument count: 0

## Behavior

Returns the current host-local date and time as a Date, callable as `Now` or `Now()`. It is consistent with `Date()` at local midnight (allowing a midnight boundary between calls) and converts to an OLE Automation serial with `CDbl`. Precision is milliseconds; HCL hundredths/locale rendering and native Windows/macOS clock verification remain pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print TypeName(Now())
End Sub
```

Expected output:

```text
DATE
```

[Function index](README.md) | [API inventory](../api-inventory.md)
