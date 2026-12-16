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

Host-local calendar date at midnight.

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
