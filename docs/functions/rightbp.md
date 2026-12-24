# RightBP

Return trailing complete characters within a byte count in the program charset.

## Syntax

```text
RightBP(text, count)
```

- Parameters: `text, count`
- Return type: `String`
- Argument count: exactly 2

## Behavior

Return at most `count` bytes from the right of `text`, using the program charset (UTF-8 by default). If the byte limit cuts through an encoded character, that leading partial character is omitted. Negative counts return the empty string under the current XPScriptExt byte-count policy.

## Example

```xps
Sub Main()
    Print RightBP("åx", 1)
    Print RightBP("åx", 2)
    Print RightBP("åx", 3)
End Sub
```

Expected output:

```text
x
x
åx
```

[Function index](README.md) | [API inventory](../api-inventory.md)
