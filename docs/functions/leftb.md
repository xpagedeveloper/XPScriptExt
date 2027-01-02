# LeftB

Return leading bytes in the program charset decoded as text.

## Syntax

```text
LeftB(text, count)
```

- Parameters: text, count
- Return type: `String`
- Argument count: 2

## Behavior

`count` is a number of bytes in the program charset (UTF-8 by default, or the `Option Charset` selection), clamped to the encoded length: a nonpositive count returns empty text and a count beyond the byte length returns the whole text. Unlike `LeftBP`, which drops a character cut by the byte limit, `LeftB` decodes a partial encoded character as U+FFFD. Scalar text is coerced to text; Empty and Null sources return empty text. A fractional count rounds ties to even, a numeric string count is accepted, and a count outside the signed 32-bit range raises script error 6. An array source, or a Null or non-numeric count, raises script error 13.

Using the program charset is an intentional XPScriptExt deviation from XPscript's host/Latin-1 byte encoding and from HCL LotusScript's platform character set (`LeftBP`); HCL NULL propagation and full LotusScript parity remain pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print LeftB("åäx",2)
End Sub
```

Expected output:

```text
å
```

[Function index](README.md) | [API inventory](../api-inventory.md)
