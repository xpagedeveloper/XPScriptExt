# InStrBP

Return a one-based byte match position in the program charset, starting at a character position. Return zero when no match is found.

## Syntax

```text
InStrBP([start,] text, find)
```

- Parameters: `[start,] text, find`
- Return type: `Integer`
- Argument count: 2 to 3

## Behavior

`start` is a one-based character position. The result is a one-based byte position in the program charset (UTF-8 by default). This keeps byte offsets tied to `Option Charset` on every platform. An empty source or a start position beyond its character length returns zero. An empty search string returns the supplied start position, or 1 when omitted.

## Example

```xps
Sub Main()
    Print InStrBP("åx", "x")
    Print InStrBP(3, "åbX", "b")
End Sub
```

Expected output:

```text
3
0
```

[Function index](README.md) | [API inventory](../api-inventory.md)
