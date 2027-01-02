# ListCount

Return the number of entries in a list.

## Syntax

```text
ListCount(list)
```

- Parameters: list
- Return type: `Long`
- Argument count: 1

## Behavior

XPScriptExt extension. Requires a declared list of any supported element type. Returns zero for an empty list. Each distinct stored tag counts once, including entries containing Null or Empty. Tags are case-sensitive (`A` and `a` count separately), while a numeric tag and its text form are the same entry. It also accepts a declared list parameter. Updating an existing tag does not increase the count. Erase removes entries from the count. Uses HashMap::len in constant time without visiting values or tags. The result is a checked signed 64-bit integer.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Dim entries List As Variant
    Print ListCount(entries)
    entries("name") = "Fredrik"
    entries("empty") = Empty
    entries("null") = Null
    Print ListCount(entries)
    entries("name") = "Changed"
    Print ListCount(entries)
    Erase entries("empty")
    Print ListCount(entries)
    Erase entries
    Print ListCount(entries)
End Sub
```

Expected output:

```text
0
3
3
2
0
```

[Function index](README.md) | [API inventory](../api-inventory.md)
