# StrLeftBack

Return text before the last delimiter.

## Syntax

```text
StrLeftBack(text, delimiter [, compMethod [, occurrences]])
```

- Parameters: text, delimiter [, compMethod [, occurrences]]
- Return type: `String`
- Argument count: 2 to 4

## Behavior

Returns the text before the last literal delimiter match, searching
right to left. The optional HCL `compMethod` selects comparison mode 0
(case sensitive, the default) or 1 (ASCII case-insensitive; non-ASCII
letters such as `Å`/`å` do not fold); pitch modes 4/5 and Option Compare
remain pending and unsupported modes raise script error 5. The optional
`occurrences` (default 1) counts non-overlapping matches from the right
and returns the text before that match; it must be positive (error 5
otherwise). If the delimiter is empty or not found, or fewer than
`occurrences` matches exist, the whole text is returned. Scalar text and
delimiter are coerced; Empty and Null become empty text. Array arguments
and Null `compMethod`/`occurrences` raise script error 13. HCL NULL
propagation remains pending.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print StrLeftBack("a/b/c","/")
End Sub
```

Expected output:

```text
a/b
```

[Function index](README.md) | [API inventory](../api-inventory.md)
