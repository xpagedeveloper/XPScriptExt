# InStrB

Return a one-based byte match position in the program charset or zero.

## Syntax

```text
InStrB([start,] text, find)
```

- Parameters: [start,] text, find
- Return type: `Integer`
- Argument count: 2 to 3

## Behavior

`start` is a one-based byte position in the program charset (UTF-8 by default) and must be positive. The default start is 1. An empty source or a start beyond the encoded source returns 0; an empty search string returns the start when it is within the source. Otherwise the function returns the one-based byte position of the first match, or 0 when no match is found. Partial encoded characters are decoded with replacement where applicable.

This byte-based start follows the XPScriptExt byte-function policy. HCL LotusScript describes `InStrB` start in character positions; full parity, including comparison modes, remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print InStrB("åx","x")
End Sub
```

Expected output:

```text
3
```

[Function index](README.md) | [API inventory](../api-inventory.md)
