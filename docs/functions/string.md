# String

Repeat the first character or integer character code.

## Syntax

```text
String(count, character)
```

- Parameters: count, character
- Return type: `String`
- Argument count: 2

## Behavior

Repeats the first character or numeric character code. Allocation is capped.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print String(3, "xy")
End Sub
```

Expected output:

```text
xxx
```

[Function index](README.md) | [API inventory](../api-inventory.md)
