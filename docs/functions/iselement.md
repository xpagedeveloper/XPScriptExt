# IsElement

Test whether a list contains a tag without reading its value.

## Syntax

```text
IsElement(list(tag))
```

- Parameters: list(tag)
- Return type: `Boolean`
- Argument count: 1

## Behavior

Requires an indexed declared list element, `IsElement(list(tag))`; other argument forms are compile errors. The tag expression is evaluated once and coerced to text, and the element value is not read. Returns True for a present tag even when its value is Empty or Null, and False for a missing tag. Tags are case-sensitive by default; Option Compare NoCase list-tag behavior remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Dim entries List As Variant
    entries("empty") = Empty
    Print IsElement(entries("empty"))
    Print IsElement(entries("missing"))
End Sub
```

Expected output:

```text
True
False
```

[Function index](README.md) | [API inventory](../api-inventory.md)
