# InStrC

Return a one-based Unicode character match position from a one-based start.

## Syntax

```text
InStrC(start, text, find)
```

- Parameters: `start, text, find`
- Return type: `Integer`
- Argument count: exactly 3

## Behavior

`start` is a one-based Unicode scalar position. The result is a one-based Unicode scalar position or zero when no match is found, the source is empty, or `start` exceeds its length. An empty search string returns `start` when it is within the source. Supplementary characters count as one position. LotusScript column-based behavior for combining marks and scripts such as Thai remains unverified.

## Example

```xps
Sub Main()
    Print InStrC(1, "a😀b", "b")
    Print InStrC(3, "a😀b", "b")
    Print InStrC(4, "a😀b", "b")
End Sub
```

Expected output:

```text
3
3
0
```

[Function index](README.md) | [API inventory](../api-inventory.md)
