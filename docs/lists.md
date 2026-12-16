# Native Lists

Declare lists with `Dim name List As type`. Each new list begins empty. Indexed assignment inserts or updates a string tag; indexed reads retrieve a value. The native runtime uses a standard-library HashMap and a separate insertion-order vector, following the reference [XPScriptListRuntimeSource.cs](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/src/XPScript.Compiler/XPScriptListRuntimeSource.cs). Average lookup and insertion cost is constant. Existing scalar coercion is reused; Variant elements preserve Null and Empty. A missing tag raises script error 9. Tags use existing invariant text conversion and exact string equality; XPscript uses current-culture conversion and comparison. Locale parity and reference error mapping remain unverified.

IsElement(name(tag)) tests key presence independently of the stored value. Erase name(tag) removes one key, with missing keys treated as a no-op. Erase name clears all entries and insertion order. Removing and reinserting a tag appends it to the insertion order. ForAll over a declared list snapshots its tags in insertion order, skips removed tags, and reads or writes each live element through an alias. Newly inserted tags are not visited unless their tag was already in the snapshot. ListTag(alias) returns the bound string key without reading the value. The alias has the element type and is block-local. Typed list parameters, same-type whole-list assignment and indexed ByRef arguments are supported. Whole-list assignment shares storage. Default and ByRef list parameters share entries; rebinding the parameter itself is local. Explicit ByVal declarations or ByVal(list) at a call site copy the list descriptor, entries and tag order once. Module lists declared with Dim, Public or Private are shared across procedures. Static lists and local Dim lists in Static Sub/Function persist between calls, including recursion. Direct nested collection descriptors remain rejected to prevent ownership cycles. Declared Type lists support owned Type elements, including their scalar array fields. See [Typed lists of Type values](types.md#typed-lists-of-type-values). Current scope includes local and persistent declarations, indexed access, membership, removal, list iteration and typed parameters.

```xps
Option Declare
Sub Main()
    Dim users List As String
    Dim numbers List As Long
    Dim items List As Variant
    Dim key As String
    key = "admin"
    users(key) = "Fredrik"
    users("guest") = "Guest"
    users(key) = "Changed"
    Print users("admin")
    Print users("guest")
    numbers(7) = 40
    numbers("7") = numbers(7) + 2
    Print numbers("7")
    items("empty") = Empty
    items("null") = Null
    Print IsEmpty(items("empty"))
    Print IsNull(items("null"))
    Call Managed()
    Call Managed()
End Sub
Sub Managed()
    On Error Resume Next
    Dim values List As Long
    Print values("missing")
    Print Err()
    values("missing") = 3
    Print values("missing")
End Sub
```

Expected output:

```text
Changed
Guest
42
True
True
9
3
9
3
```

## List iteration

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

The native loop follows the reference LSList.Aliases snapshot-key behavior. Existing array ForAll retains its separate value-snapshot semantics.

## ListCount

The XPScriptExt extension `ListCount(list)` returns a Long containing the number of stored entries. It uses HashMap::len in constant time. Null and Empty values count as entries; replacing an existing key leaves the count unchanged. Erase updates the count through the same map. See [ListCount](functions/listcount.md).

## List parameters

```xps
Sub Change(items List As Long)
    items("key") = 2
End Sub
Sub Main()
    Dim items List As Long
    items("key") = 1
    Call Change(ByVal(items))
    Print items("key")
    Call Change(items)
    Print items("key")
End Sub
```

Expected output: 1 then 2. See [Parameter copying](parameter-copy.md). Explicit collection ByVal copying intentionally differs from XPscript's shared LSList and array parameter lowering. The reference's scalar ByRef call rewriter only wraps simple variable names; indexed list element references are a native extension following the existing array element slot design. Whole-list Variant values and list returns remain unsupported pending reference and object-model work.

## Persistent lists

```xps
Public sharedItems List As Long
Sub Main()
    Call Update()
    Call Update()
    Print sharedItems("key")
End Sub
Sub Update()
    Static visits List As Long
    If Not IsElement(visits("key")) Then
        visits("key") = 0
    End If
    visits("key") = visits("key") + 1
    sharedItems("key") = visits("key")
End Sub
```

Expected output:

```text
2
```

Module lists initialize before Main/Initialize. Each static list initializes once at first procedure entry, even when a nested declaration is not reached. Static declarations have procedure scope; local declarations and parameters may shadow module lists. Erase clears the shared list without replacing its descriptor. Explicit ByVal still creates an independent copy. The pinned XPscript ModuleGlobalsPreprocessor and CoreCompatibilityTranspiler.DiscoverStaticLocals do not explicitly lower list descriptors for these storage forms. Native persistent list support extends the existing state model; reference execution parity is not claimed.

## Reference verification

See [Reference list parity](reference-list-parity.md) for pinned fixtures, the opt-in executable comparison harness and documented deviations. Native regression tests do not establish full reference parity.

For Type elements, indexed member access can read and write a live entry, including nested fields and scalar array elements. See [Indexed Type list members](types.md#indexed-type-list-members).
