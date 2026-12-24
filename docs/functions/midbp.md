# MidBP

Return complete characters from a one-based byte offset within an optional byte count in the program charset.

## Syntax

```text
MidBP(text, start [, count])
```

- Parameters: `text, start [, count]`
- Return type: `String`
- Argument count: 2 to 3

## Behavior

Return at most `count` bytes (or the remainder of `text` when `count` is omitted) starting at the one-based byte offset `start` in the program charset (UTF-8 by default). If `start` lands inside a multi-byte character, it advances to the next complete character. If `count` cuts through an encoded character, that trailing incomplete character is omitted. Negative `count` or `start` beyond the encoded byte length returns the empty string.

## Example

```xps
Sub Main()
    Print MidBP("åx", 1, 1)
    Print MidBP("åx", 1, 2)
    Print MidBP("åx", 2)
    Print MidBP("åx", 3)
End Sub
```

Expected output:

```text

å
x
x
```

[Function index](README.md) | [API inventory](../api-inventory.md)
