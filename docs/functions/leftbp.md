# LeftBP

Return leading complete characters within a byte count in the program charset.

## Syntax

```text
LeftBP(text, count)
```

- Parameters: `text, count`
- Return type: `String`
- Argument count: exactly 2

## Behavior

Return at most `count` bytes from the left of `text`, using the program charset (UTF-8 by default). If the byte limit cuts through an encoded character, that character is omitted. Negative counts return the empty string under the current XPScriptExt byte-count policy. This uses `Option Charset` instead of a host platform encoding, as required by the project encoding policy.

## Example

```xps
Sub Main()
    Print LeftBP("åx", 1)
    Print LeftBP("åx", 2)
    Print LeftBP("åx", 3)
End Sub
```

Expected output:

```text

å
åx
```

[Function index](README.md) | [API inventory](../api-inventory.md)
