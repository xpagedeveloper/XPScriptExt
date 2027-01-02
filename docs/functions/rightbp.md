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

Return the complete characters that fit in the trailing `count` bytes of `text` in the program charset (UTF-8 by default, or `Option Charset`), rather than HCL's platform charset or XPscript's host/Latin-1 encoding. If the byte limit cuts through an encoded character, that leading partial character is omitted entirely, unlike `RightB`, which returns U+FFFD for it. Nonpositive counts and empty text return the empty string; counts beyond the byte length return the whole text. Scalar values coerce to text and Empty/Null become empty text. Fractional counts round ties-to-even and numeric-string counts are accepted. Array text and Null or non-numeric counts raise script error 13; counts outside the signed 32-bit range raise error 6. HCL NULL propagation and full parity remain pending.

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
