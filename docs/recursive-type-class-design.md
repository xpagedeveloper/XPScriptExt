# Deferred design: recursive Types and Classes

The owner selected this design for later implementation. It is not a description of currently supported syntax or runtime behavior.

## Type value semantics

Retain owned records, independent deep value assignment, and existing eager initialization of nonrecursive fields. Detect strongly connected components in the declared Type graph, including self-edges. Make direct Type fields within cyclic components nullable, retaining their declared type metadata even when the value is Null. All other fields retain current default semantics. Resolve forward declarations independent of source order.

Example of intended syntax:

```xps
Type NodeInfo
    Value As Long
    NextNode As NodeInfo
End Type
Sub Main()
    Dim first As NodeInfo
    Dim second As NodeInfo
    Dim third As NodeInfo
    first.Value = 10
    second.Value = 20
    first.NextNode = second
    third = first
    first.NextNode.Value = 99
    Print first.NextNode.Value
    Print second.Value
    Print third.NextNode.Value
    first.NextNode = Null
End Sub
```

Expected output: 99, 20, 20 on separate lines. The recursive field defaults to Null. Explicit assignment copies an initialized matching record. Null assignment clears the recursive field. No implicit allocation on member reads or writes. IsNull tests actual Null; IsObject tests actual records, not possible future contents. Member access through Null raises a typed script error; evaluate error 91 against the reference error contract before selecting its number.

Reuse the existing owned record field vector and slot aliases if sufficient. An optional owned indirection is an alternative, not a required extra allocation. No shared mutable records. ByRef aliases the original slot or member path; ByVal produces one detached deep copy even when requested at both call site and declaration. Specify passing Null to typed parameters, return semantics and alias invalidation before implementation. Preserve collection descriptor semantics and deep record copies in typed arrays/lists, module and static storage.

## Class reference semantics (future milestone)

Classes have fields, methods, constructors/destructors, visibility, properties, and inheritance subject to reference verification. Assignment shares object identity; Set and New syntax are to be verified against XPscript and HCL. ByRef aliases the variable slot. Explicit ByVal deep object copies are an owner-selected extension rather than conventional reference-copy semantics. A graph-aware clone must preserve internal sharing and cycles without sharing mutable state with the original. Specify lifecycle, destructor ordering, resource ownership and failure behavior before implementing.

Rc<RefCell<Object>> with nullable references is a candidate representation, not a final memory-management decision. Strong reference cycles must not leak: evaluate ownership and cycle collection, rather than arbitrarily converting strong language references to Weak. Preserve safe Rust and existing runtime error rules.

## Resource limits and acceptance

Bound runtime recursive depth and aggregate allocation/copy work; retain checked eager initialization limits. Validate copies before replacing destination, including self-assignment. Ensure deep destruction cannot overflow the native stack. Resource exhaustion must follow the typed script error contract where recoverable. Add normal/debug tests for direct and mutual recursion, Null inspection/reset/access, independent copies, ByRef/ByVal, collections, recursion limits and failure atomicity. No new dependencies or unsafe Rust without the existing project review requirements.

Keep native rejection of cyclic Type declarations until this entire contract is supported. Pinned XPscript revision 394720a6 compiled the cycle fixture in CI run 50015776743; its runtime behavior is unverified. Do not modify the reference repository.
