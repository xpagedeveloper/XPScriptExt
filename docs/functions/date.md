# Date

Alias for Today.

## Syntax

```text
Date()
```

- Parameters: None.
- Return type: `Date`
- Argument count: 0

## Behavior

Returns the current host-local calendar date at midnight, equivalent to `Today` and to the date component of `Now` (allowing for a midnight boundary between calls). It can be called as `Date` or `Date()`. HCL `Date$` string form and locale-dependent rendering remain pending; rendering here is invariant ISO text.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Hour(Date())
End Sub
```

Expected output:

```text
0
```

[Function index](README.md) | [API inventory](../api-inventory.md)
