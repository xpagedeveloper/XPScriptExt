# StrComp

Alias for scalar string comparison.

## Syntax

```text
StrComp(left, right [, compare])
```

- Parameters: left, right [, compare]
- Return type: `Integer`
- Argument count: 2 to 3

## Behavior

Alias for StrCompare.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print StrComp("b","a")
End Sub
```

Expected output:

```text
1
```

[Function index](README.md) | [API inventory](../api-inventory.md)
