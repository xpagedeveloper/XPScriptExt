# ListTag

Return the string tag of an active list ForAll alias.

## Syntax

```text
ListTag(item)
```

- Parameters: item
- Return type: `String`
- Argument count: 1

## Behavior

Returns the tag bound to a list element by an enclosing ForAll loop, in insertion order. Tags are case-sensitive, so `A` and `a` are distinct, and a numeric tag is stored and returned as its text form. Nested ForAll loops keep independent aliases. The alias must be in scope and refer to a declared list, not an array or ordinary scalar; other forms are compile-time errors. It does not read the element value, and assigning through the alias updates that element. An empty list performs no iterations.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Dim entries List As Long
    entries("first") = 1
    entries("second") = 2
    ForAll item In entries
        Print ListTag(item)
        item = item + 10
    End ForAll
    Print entries("first")
End Sub
```

Expected output:

```text
first
second
11
```

[Function index](README.md) | [API inventory](../api-inventory.md)
