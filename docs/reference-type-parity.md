# Type reference parity

## Active AST reference

The owner selected XPscript branch `investigate-ast-compiler`, pinned to [eb47a06](https://github.com/xpagedeveloper/XPscript/tree/eb47a0680091334edabee8f566db6dd0c6c0beb0). Use explicit `ast-compile source.xps -o output` and execute `dotnet output/Generated.dll`. Existing native expected outputs are unchanged. Legacy observations below are historical only. Linux run [50034956536](https://github.com/xpagedeveloper/XPScriptExt/actions/runs/50034956536) matched six positive fixtures and rejected nonconstant bounds with exit 2 and XPS1012. AST returned False for both indexed records where native IsObject returns True. AST emitted a DLL for the cyclic Type. Never run it. Native validation rejects the cycle to prevent unbounded initialization. New differences fail the comparison until reviewed and documented. Never degrade native correctness, functionality, safety, validation or performance to match the reference.

## Historical legacy baseline

Reference revision: [394720a6](https://github.com/xpagedeveloper/XPscript/tree/394720a6a7fd7ee3c9be1dba78d051682758306f). The reference repository is read-only. The Linux workflow builds a detached temporary checkout and executes copies of fixtures in isolated temporary directories.

## Comparison scope

- [type-value-copy.xps](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/samples/type-value-copy.xps)
- [type-nested-value-copy.xps](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/samples/type-nested-value-copy.xps)
- [type-array-members.xps](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/samples/type-array-members.xps)
- [type-array-option-base.xps](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/samples/type-array-option-base.xps)
- [module-nested-type-value-copy.xps](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/samples/module-nested-type-value-copy.xps)
- [module-type-values.xps](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/samples/module-type-values.xps)
- Invalid declarations: type-cycle-error and type-array-nonconstant-bound-error.
- IsObject: native extension fixture with the two owner-approved default Type-array element differences from PR #56.

Native positive cases check exact stdout and exit code 0 in normal and debug modes, even when reference compilation fails. Reference outcomes are independently asserted, including the exact observed stdout or compile exit 2, diagnostic XPS1012, specific rejected statement and absence of an executable. Run 50023742518 passed all native tests; reference run 50023742401 established the following baseline differences.

| Fixture | Pinned XPscript outcome | Native contract |
| --- | --- | --- |
| isobject | Two default Type-array element results are False | True, owner-approved |
| type-value-copy | SECOND=:0 after assignment | SECOND=Alice:40 |
| type-nested-value-copy | Rejects nested ReDim | Deep value copy |
| type-array-members | Rejects indexed field assignment | Typed array fields |
| type-array-option-base | Rejects field ReDim | Option Base preserved |
| module-nested-type-value-copy | Rejects indexed module field assignment | Detached nested value copy |
| module-type-values | BUILD=XPScript:42 | Same output |
| type-cycle-error | Compiles; runtime not executed | Rejects until deferred 17f |
| type-array-nonconstant-bound-error | Exit 2, XPS1012, nonconstant bound diagnostic | Rejects |

These baseline differences do not relax native semantics or imply that the reference implementation is fixed. Native negative cases require their existing diagnostic categories in both modes. These observations concern only the legacy compiler; they are not AST expectations.

## Intentional differences and open boundaries

Native Type arrays eagerly initialize independent records; typed lists and arrays use detached record value snapshots. Reference collection copy semantics are not established. Native Type nesting, eager allocation budgets, constant expressions in bounds and checked arithmetic are retained. Dynamic aggregate memory budgeting, Type array fields containing Type elements, direct Type/Variant boxing, dynamic member resolution, record TypeName/DataType, classes, Set and object lifecycle remain outside this milestone. See [Type documentation](types.md) for detailed behavior. Windows and macOS have not been verified by this Linux workflow.
