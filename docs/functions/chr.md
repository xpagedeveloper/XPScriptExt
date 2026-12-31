# Chr

Convert a UTF-16 code unit to text.

## Syntax

```text
Chr(code)
```

- Parameters: code
- Return type: `String`
- Argument count: 1

## Behavior

Accepts UTF-16 code-unit values from 0 through 65535. An isolated surrogate is represented by a replacement character. Values outside that range raise script error 5. Use UChr for complete Unicode scalar values.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print Chr(65)
    Print Chr(233)
    Print Chr(55296)
End Sub
```

Expected output:

```text
A
é
�
```

[Function index](README.md) | [API inventory](../api-inventory.md)
