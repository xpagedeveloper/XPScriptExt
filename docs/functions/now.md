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

Uses the host-local clock; the sample checks its type because the value changes.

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
