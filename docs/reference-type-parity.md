# Type reference parity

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

Positive cases check exact stdout and exit code 0 for each compiler, with native normal and debug modes. Negative cases require native rejection with specific diagnostic categories. For nonconstant bounds, reference rejection without an executable is expected but remains unverified. Run 50015776743 confirmed reference compile success for the cyclic Type fixture; the test now asserts that compile-only outcome without executing the reference binary. Native cycle rejection remains required until the deferred recursive Type design is implemented. No claim is made about reference execution of cyclic values. Diagnostic text need not match across compilers. Linux compiler run 50015776598 passed; reference run 50015776743 failed on the cycle compile expectation. Updated comparison CI is pending; the earlier IsObject comparison passed in run 50012361727.

## Intentional differences and open boundaries

Native Type arrays eagerly initialize independent records; typed lists and arrays use detached record value snapshots. Reference collection copy semantics are not established. Native Type nesting, eager allocation budgets, constant expressions in bounds and checked arithmetic are retained. Dynamic aggregate memory budgeting, Type array fields containing Type elements, direct Type/Variant boxing, dynamic member resolution, record TypeName/DataType, classes, Set and object lifecycle remain outside this milestone. See [Type documentation](types.md) for detailed behavior. Windows and macOS have not been verified by this Linux workflow.
