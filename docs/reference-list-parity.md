# Reference list parity

Pinned reference: [XPscript commit 394720a6a7fd7ee3c9be1dba78d051682758306f](https://github.com/xpagedeveloper/XPscript/tree/394720a6a7fd7ee3c9be1dba78d051682758306f). The reference repository is read-only.

## Source audit

- [XPScriptListRuntimeSource.cs](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/src/XPScript.Compiler/XPScriptListRuntimeSource.cs): typed LSList dictionary, separate insertion order, current-culture tag normalization, snapshot-key aliases with live value access, and missing-key KeyNotFoundException.
- [AdvancedXPScriptTranspiler.cs](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/src/XPScript.Compiler/AdvancedXPScriptTranspiler.cs): list parameter descriptors, indexed access, ForAll aliases, ListTag, IsElement and Erase lowering.
- [CoreCompatibilityTranspiler.cs](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/src/XPScript.Compiler/CoreCompatibilityTranspiler.cs): excludes list parameters from scalar ByRef rewriting; indexed scalar ByRef list arguments are an XPScriptExt extension.
- [ModuleGlobalsPreprocessor.cs](https://github.com/xpagedeveloper/XPscript/blob/394720a6a7fd7ee3c9be1dba78d051682758306f/src/XPScript.Compiler/ModuleGlobalsPreprocessor.cs) and DiscoverStaticLocals do not explicitly lower persistent list descriptors. Native persistent lists extend the existing state model.

## Fixtures

| Fixture | Provenance | Coverage |
| --- | --- | --- |
| null-array-list-runtime.xps | Unmodified reference sample | Variant Null and Empty values and mutations; array preservation |
| forall-multidim-error.xps | Unmodified reference sample | Invalid array iteration |
| lists-classes-list-only.xps | List-only excerpt of lists-classes.xps | String tags, membership, ordered iteration and removal |
| forall-iterable-array-list-only.xps | Array/list excerpt of forall-iterable.xps with a narrower success marker | Iteration count for arrays and lists |
| list-mutation-and-parameters.xps | Native comparison fixture derived from reference runtime behavior | Live alias writes, removal during iteration, insertion order, shared list parameter |
| list-missing-key.xps | Native comparison fixture | Missing key error and termination |

The ordinary Rust test suite executes these fixtures in normal and debug modes. Expected outputs are source-derived, not recorded from XPscript execution. Negative native tests also require successful compilation and the expected typed error, so compiler rejection does not count as a runtime match.

## Executable comparison

Use an already-built XPscript compiler DLL from the pinned revision and an installed .NET 10 runtime. The harness neither checks out nor builds the reference repository. It copies fixture inputs into isolated temporary directories and compiles reference executables there, using the reference compiler's documented -o and --runtime=false arguments. It compares exact process exit codes and stdout (CRLF normalized), printing both diagnostics for negative cases. A reference compile failure, output difference, or exit-code difference fails the test. Diagnostics are reported, not compared byte for byte because formatting differs.

```bash
export XPSCRIPT_REFERENCE_COMPILER=/absolute/path/to/xpscriptc.dll
cargo test --locked --test reference_lists -- --ignored --nocapture
```

PowerShell:

```powershell
$env:XPSCRIPT_REFERENCE_COMPILER = 'C:\absolute\path\to\xpscriptc.dll'
cargo test --locked --test reference_lists -- --ignored --nocapture
```

The caller must supply the pinned compiler build for local execution. The harness itself does not verify its build provenance. The differential test is explicitly ignored in ordinary compiler CI; absence of a reference compiler does not count as a differential pass.

The dedicated [Linux list reference comparison](../.github/workflows/list-reference-comparison.yml) workflow runs on pushes to feature/list-reference-parity and supports manual dispatch. It fetches the exact public reference commit into an isolated runner temporary checkout, verifies HEAD, builds with .NET 10, and runs the ignored differential test. The workflow token has read-only contents permission; no checkout credentials are persisted, no reference repository pushes or mutations are performed, and the original source repository is not used as an output directory. .NET dependencies are confined to the comparison job and do not become XPScriptExt runtime or Cargo dependencies. A separate ordinary Linux compiler CI gate remains mandatory.

## Remaining differences

- Invariant tag conversion and exact string equality versus current-culture conversion and comparison. Unicode/culture parity is not established.
- Native missing-key error 9 versus the reference KeyNotFoundException; reference error-number normalization and process exit behavior require executable comparison.
- ListCount, explicit ByVal copying, indexed ByRef list elements and module/static lists are native extensions; they are covered by native regression tests rather than assumed to be reference-compatible.
- Whole-list Variant values, nested collections, list-returning functions and class/object element semantics remain open.
- Reference executable comparison and native Windows/macOS verification have not yet been performed. Both Linux native fixture CI and the dedicated reference comparison workflow are pending.
