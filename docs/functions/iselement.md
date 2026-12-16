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

Requires a declared list and one tag expression. The tag is evaluated once and normalized using the native string conversion. Returns True for a present tag even when its value is Empty or Null. Returns False for a missing tag. The indexed expression is not evaluated as an element read.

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
