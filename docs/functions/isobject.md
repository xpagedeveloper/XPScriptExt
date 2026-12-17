# IsObject

Test whether a value is an object.

## Syntax

```text
IsObject(value)
```

- Parameters: value
- Return type: `Boolean`
- Argument count: 1

## Behavior

A declared Class variable returns True for an instance and for Nothing. This check does not access a field.

Returns True for Type values, including indexed records. Scalars, Empty, Null and arrays return False. The pinned XPscript compiler lowers Type declarations to classes. Its runtime excludes arrays and strings from object classification. Pinned reference CI run 50011548511 confirmed that default indexed Type-array elements return False in XPscript, but True in XPScriptExt, including reads through a Variant array descriptor. This is an intentional, owner-approved difference: native Type arrays initialize record instances eagerly. Arrays themselves remain non-objects. IsObject tests the actual value, not whether its declared type could contain an object. The differential regression checks separate exact expected outputs. The predicate preserves Type value-copy rules.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Type Info
    Payload As Variant
End Type
Sub Main()
    Dim item As Info
    Dim items(1 To 1) As Info
    Dim v As Variant
    Print IsObject(item)
    Print IsObject(items)
    Print IsObject(items(1))
    v = items
    Print IsObject(v)
    Print IsObject(v(1))
    Print IsObject(item.Payload)
    Print IsObject(Null)
    Print IsObject("text")
    Print IsObject(42)
End Sub
```

Expected output:

```text
True
False
True
False
True
False
False
False
False
```

[Function index](README.md) | [API inventory](../api-inventory.md)
