# MidB

Return text from a one-based byte offset in the program charset.

## Syntax

```text
MidB(text, start [, count])
```

- Parameters: text, start [, count]
- Return type: `String`
- Argument count: 2 to 3

## Behavior

Extracts bytes beginning at the one-based byte `start` in the program charset (UTF-8 by default), returning at most `count` bytes, or the remaining bytes when `count` is omitted. A nonpositive `start` is clamped to 1, a start beyond the encoded text returns an empty string, and a nonpositive `count` returns an empty string; counts beyond the remaining bytes are clamped. This is the raw byte variant: a slice that cuts an encoded character decodes the partial bytes as U+FFFD, unlike MidBP, which returns complete characters only. Scalar values are coerced to text; Empty and Null return an empty string, with HCL NULL propagation still pending. An array argument, or a Null or non-numeric `start`/`count`, raises script error 13; a `start`/`count` outside the signed 32-bit range raises script error 6. Byte positions use the selected program charset rather than XPscript's host/Latin-1 encoding or HCL's internal Unicode representation, an intentional XPScriptExt deviation.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print MidB("aåb",2,2)
End Sub
```

Expected output:

```text
å
```

[Function index](README.md) | [API inventory](../api-inventory.md)
