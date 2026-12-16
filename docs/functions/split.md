# Split

Split text into an allocated string array.

## Syntax

```text
Split(text [, delimiter [, count [, compare]]])
```

- Return type: `String array`
- Argument count: 1 to 4

## Behavior

Defaults to a space delimiter. Zero count returns an allocated empty array; negative count is unlimited. Empty delimiters retain the input. The reference runtime accepts compare but uses ordinal splitting.

## Example

```xps
Sub Main()
    Print Join(Split("a,,b", ","), "|")
End Sub
```

Expected output:

```text
a||b
```

[Function index](README.md) | [API inventory](../api-inventory.md)
