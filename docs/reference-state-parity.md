# Reference state parity

Reference: XPscript commit `394720a6a7fd7ee3c9be1dba78d051682758306f` (read-only). No changes to the reference repository.

## Source audit

- [ModuleGlobalsPreprocessor.cs](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/src/XPScript.Compiler/ModuleGlobalsPreprocessor.cs): module Public/Private scalar and array declarations become static fields.
- [CoreCompatibilityTranspiler.cs](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/src/XPScript.Compiler/CoreCompatibilityTranspiler.cs): DiscoverStaticLocals scans the full procedure; generated names isolate procedure-local static fields.
- [AdvancedXPScriptTranspiler.cs](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/src/XPScript.Compiler/AdvancedXPScriptTranspiler.cs): Main takes precedence over Initialize; either is an entry Sub.
- [DefaultVisibilityPreprocessor.cs](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/src/XPScript.Compiler/DefaultVisibilityPreprocessor.cs): default module and procedure visibility uses Option Public or Private.

## Pinned fixtures

The four fixtures in tests/fixtures/reference-state use the reference samples. The constants fixture uses a neutral application path and matching constant name. The regression harness tests them with XPScriptExt in normal and debug modes. Expected values are derived from the source and inspected runtime behavior, not captured from a reference executable. Reference execution is still required before claiming differential parity.

| Reference sample | Expected behavior |
| --- | --- |
| const-statements.xps | Typed and inferred scalar constants, conversions and concatenation. |
| module-globals.xps | Shared Public and Private scalar state across calls. |
| variant-global-static-empty.xps | Initialize entry, Empty module and static Variant defaults, retained static value. |
| null-module-global-assignment-error.xps | Reject a literal Null assignment to a typed module scalar during source validation, before native compilation. |

visibility-arrays.xps is an original XPScriptExt fixture for Public fixed arrays and Private dynamic arrays using Initialize.

The reference [Null/Empty implementation record](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/todo/done/null-empty-nothing-semantics.md) explicitly requires rejection before generated C# compilation. Initial Linux CI run 49808398821 passed the three positive reference fixtures and visibility array test but failed the negative fixture because it incorrectly expected a runtime error. The corrected test asserts compile-time rejection through the compiler API and CLI in normal and debug modes. Existing type validation remains unchanged.

## Remaining differences and verification

- The compiler uses a single expanded module. Public/Private module variable declarations share visibility within it; separate module visibility, Option Public/Private and procedure visibility modifiers are not implemented.
- Module fixed bounds support checked constant expressions; the reference module preprocessor accepts integer literal bounds. Static fixed arrays retain checked fixed allocation rather than the reference's dynamic descriptor.
- Ordinary locals retain declaration-order and lexical-block visibility. Module-array shadowing is resolved by the native symbol table instead of the reference's textual rewrite.
- Constant calls, Variant constants and Null/Empty constant initializers remain unsupported.
- Reference executable comparison and native Windows/macOS tests remain pending. Linux feature-branch CI run 49810534612 passed; merged in PR #41.
