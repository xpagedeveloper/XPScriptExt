# IsDefined

Test whether a name is a defined product or platform constant.

## Syntax

```text
IsDefined(name)
```

- Parameters: name
- Return type: `Boolean`
- Argument count: 1

## Behavior

Tests a string expression, trimmed and case-insensitively, against the platform constants defined at run time: WINDOWS, WIN32 and OLE on Windows; UNIX and LINUX on Linux; UNIX and MAC on macOS. Unknown names, including host-product constants, return False. Scalar arguments are coerced to text, so Null and Empty return False; array arguments raise script error 13.

## Example

Save as `reference.xps` and run `xpscriptext run reference.xps`.

```xps
Sub Main()
    Print IsDefined("SOME_UNKNOWN_CONSTANT")
End Sub
```

Expected output:

```text
False
```

[Function index](README.md) | [API inventory](../api-inventory.md)
