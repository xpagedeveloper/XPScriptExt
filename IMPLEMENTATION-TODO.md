# Compiler implementation TODO

Reference only: [XPscript](https://github.com/xpagedeveloper/XPscript/tree/eb47a0680091334edabee8f566db6dd0c6c0beb0). Never write to that repository. Reference CLI: docs/cli-reference.md and src/XPScript.Compiler/XPScriptCompilerCommandLine.cs; grammar: docs/language.md, docs/language-reference.md and samples/byval-copy-semantics.xps.

Each item requires positive and negative tests; unsupported features must fail explicitly. Do not mark parity complete until tested against the reference.

## Normative references and compatibility

- XPscript: read-only reference for XPscript-specific behavior, extensions, application/runtime APIs and CLI parameters. Keep its existing behavior where it intentionally differs from LotusScript; record divergences explicitly rather than silently changing compatibility.
- XPScriptExt: independent Rust implementation. Write original documentation, code and tests.

For each language feature, record the reference topic, expected behavior, XPscript deviations if any, implementation status and positive/negative regression tests. Verify scalar type widths, defaults, overflow, conversions and parameter passing first. In particular, do not assume the bootstrap Integer/Long widths match LotusScript or XPscript. Keep unresolved differences open until verified.

## Language
- [ ] 01 Lexer implemented for ASCII identifiers, comments, escaped strings, CRLF/LF and physical line numbers. Full spans and reference parity pending.
- [ ] 02 Initial AST and parser implemented; verify compatibility: Option Declare, Dim, assignment, Print, scalar types, arithmetic, Sub Main, Function, Call, ByVal, ByRef (default), function-name return.
- [ ] 03 Initial semantic validation, local symbols, native Rust backend and scalar runtime implemented; CI verification pending.
- [ ] 04 Numeric conversion parity, Byte/Integer/Long/Single/Double/Boolean/String, Currency, Date, Variant and Object; default values, overflow and coercion.
- [ ] 05 Optional parameters, Exit Sub/Function, comparison and logical operators, If/ElseIf/Else.
- [x] 06 For/Next, Do/Loop, While/Wend, Select Case (initial implementation).
- [ ] 07 Constants, module state, Static, arrays, lists, types/classes, property and object semantics.
- [ ] 08 Includes, source maps, error handling, GoTo/GoSub and compiler diagnostics. Initial Include and error origin implementation added; restricted source roots and full reference parity pending.
- [ ] 09 Standard library functions in reference order; filesystem, archives, images, HTTP, SMTP/IMAP, databases, desktop.
- [ ] 10 Native FFI, dependency audit/license/SBOM, packaging, CI targets and compatibility corpus.

## Revised control-flow priority

Before Select Case, arrays, filesystem and further library expansion:

- [x] 12a Procedure-local labels, CFG lowering, GoTo, GoSub and Return. Initial implementation merged and Linux verified; reference parity pending.
- [x] 12b Structured runtime errors, explicit Error statement and error numbers/descriptions with physical source locations. Initial implementation merged and Linux verified.
- [x] 12c Procedure-local On Error GoTo handler and On Error GoTo 0, error propagation across Function/Sub calls. Initial implementation merged and Linux verified.
- [x] 12d On Error Resume Next, Resume, Resume Next and Resume label, including nested statement/loop continuation targets. Initial implementation merged and Linux verified.
- [x] 12e Err, Error/Error$, Erl and native error regression corpus. Initial implementation complete; full external reference parity is tracked separately.
- [x] 13 Select Case. Initial implementation; locale and full reference parity pending.
- [x] 14 Arrays and remaining language/library work (initial implementation; reference parity tracked separately).
  - [x] 14a Native declared arrays, Option Base, ReDim/Preserve, Erase, indexed access and bounds/inspection.
  - [x] 14b Array-valued assignment, parameters, Variant returns, ByRef elements and one-dimensional ForAll (initial implementation).
  - [x] 14c Array creation, Split/Join and XPscript array library (initial implementation, Linux verified).

Keep ordinary procedures on direct Rust code generation. Procedures requiring arbitrary control transfer use a native CFG; add structured error edges rather than treating Rust panics as script exceptions. No interpreter dependency. Do not mark reference parity complete before testing.

## CLI parity (implement individually, no silent no-op)
| Reference argument | Status / acceptance |
|---|---|
| compile SOURCE, bare SOURCE, xpscriptc SOURCE | implemented initial native build; xpscriptc alias pending |
| run SOURCE | implemented isolated compile/run and process exit propagation; CI pending |
| -o / --output PATH | implemented output path; refuses existing output in bootstrap |
| --Args STRING | reference quote splitting and process forwarding implemented; Application.Args/ArgCount/CommandLine pending |
| Application.ExitCode | pending writable exit status |
| --info | pending quiet run default, progress to stderr; security warn implication |
| --platform / --rid RID | pending six desktop RIDs and toolchain validation |
| --runtime true/false | pending define native equivalent (no .NET runtime) |
| --single-file / --singlefile true/false | pending native packaging semantics |
| --result-format text/json/xml | pending diagnostic schema parity |
| validate SOURCE / --stdin / --filename | file validation implemented; --stdin/--filename pending |
| --debug | Initial native diagnostic mode: compiler phases, Rust error sites and backtraces; normal script error handling unchanged |
| --no-daemon | pending cache semantics |
| --security off/warn/strict | pending actual Cargo and native dependency audit |
| --restricted / repeatable --source-root | pending include sandbox |
| --preprocessor SPEC | pending explicit trusted preprocessing design |
| --target webiis / --embed-assets | pending deployment and assets |
| dependencies / security / patch | pending Cargo-backed dependency governance |
| describe / symbols / explain / mcp | pending machine interface |
| web / fastcgi / service / openapi | pending hosts and scaffolding |

Native backend design: Rust source generation via AST, no interpreter requirement at deployment. Initially no third-party crates. Track unsupported syntax rather than silently accepting it. Reference default parameters are ByRef, not ByVal. CLI flag syntax takes precedence over inconsistent examples in the cheat sheet.

## Build and verification
- [ ] Ubuntu GitHub Actions: locked release compilation and unit/integration tests; verify successful run.
- [ ] Windows PowerShell build and compile scripts: local validation on Windows MSVC toolchain pending.
- [ ] Verify numeric widths, boolean conversion, formatting, mixed string arithmetic and ByRef temporary semantics against XPscript. Bootstrap uses Byte=u8, Integer=i32, Long=i64, Single=f32, Double=f64; these are provisional until parity tests pass.
- [ ] Complete source-span diagnostics and reject unsupported language features with dedicated errors.
- [ ] Add runtime Application members, then --info, platform/RID and remaining options individually.

## Built-in library and editor metadata

- [BUILTINS-TODO.md](BUILTINS-TODO.md): individual LotusScript functions, XPscript extensions and editor inventory candidates.
- [Machine-readable API inventory](docs/api-inventory.md): reference editor generation and compiler-owned inventory architecture.
- [ ] Initial built-in string/math functions and symbol JSON export: verify Linux CI and complete reference parity.

## Mandatory cross-platform filesystem contract

All file handling must work on Linux, Windows and macOS. See [filesystem portability contract](docs/filesystem-portability.md) for implementation rules, platform differences, test matrix and completion gates. Linux remains the regular CI platform. Native Windows and macOS evidence is required before claiming three-platform filesystem compatibility.

## Encoding policy

UTF-8 without BOM is the project-wide default for text. Option Charset overrides the program default. Byte-string offsets count bytes in the selected charset. Future file APIs must honor the program charset and explicit overrides; binary I/O is unchanged. See README and the filesystem portability contract. This is an intentional compatibility deviation from XPscript.

Task 7a implements Variant locals/parameters/results, distinct Null and Empty, initial dynamic arithmetic and inspection helpers. Currency and Date remain separate tasks; Nothing is reserved for object references. See BUILTINS-TODO.md for limitations.

Task 7b adds decimal Currency, CCur and typed decimal arithmetic. Full CLR decimal intermediate range and culture parity remain open; see BUILTINS-TODO.md. Date follows.

Task 7c adds the Date type, CDate/CDat/CVDate, IsDate, OLE Automation conversions and ISO formatting. Date/time functions, locale and comparison parity remain pending. All project documentation must be written in English; Ponytail full mode is required for implementation choices.

Shared BOM-aware text input decoding is implemented and used by compiler source loading. UTF-8/UTF-16 BOMs override fallback decoding; malformed Unicode and unsupported UTF-32 BOMs fail. Future text file readers must reuse the decoder; stream/preamble writing tests remain pending. Binary and Base64 payloads are not stripped.

Task 8a implements initial date/time library, normalized constructors, component getters and host-local clock adapters. Task 8b covers Weekday, WeekdayName, MonthName, DateAdd, DateDiff, DatePart and Timer. See BUILTINS-TODO.md.

Task 8b adds calendar functions and ISO Week/WeekOfYear. See BUILTINS-TODO.md and docs/calendar-functions.md. Comparison/logical operators follow.

## Task 9: Comparison and logical operators

Implemented relational =, <>, <, <=, >, >= (including XPscript reversed spellings), logical Not/And/Or/Xor/Eqv/Imp, Boolean and signed 64-bit bitwise forms, and explicit expression precedence. Comparisons support Date, numeric, String and Variant operands; Null comparison results remain Null. Locale comparison and full coercion parity remain open. Conditional statements, Like, object identity and exponentiation are separate tasks. See docs/operators.md.

## Task 10: Conditional statements

Implemented multiline If/Then/ElseIf/Else/End If, inline If with optional Else, nested conditionals, inline ElseIf arm statements, early procedure exits, and block-local declarations. Comparison-based And/Or conditions short-circuit; ordinary logical expressions retain the eager Boolean/bitwise runtime semantics. Null and Empty are false as conditions. Invalid condition values fail explicitly. See docs/conditionals.md. Loops and Select Case follow. Full reference corpus parity remains pending.

## Task 11: Loops

Implemented For/To/Step/Next (optional matching variable), While/Wend, unconditional Do/Loop and pre-test/post-test While/Until forms, nested loops, and Exit For/Do/While. For evaluates bounds and step once, uses checked signed 64-bit iteration and assigns each yielded value to the declared variable. Zero step fails. A zero-iteration range leaves the variable unchanged. Loop conditions reuse the If condition runtime. Matching labelled exits are validated at compile time. Select Case, ForAll, fractional-step loops and full reference parity remain pending. See docs/loops.md.

## Task 12a: Native jump control flow

Initial procedure-local named labels, GoTo, GoSub, Return, compile-time label resolution and native CFG lowering. Structured If/For/While/Do statements lower to explicit branches and continuation edges in jump procedures. Per-call GoSub continuation stacks preserve loop state and active nested locals; procedure variables remain shared. Ordinary procedures retain direct Rust code generation. Labels inside structured blocks, numeric labels and error edges are pending. See docs/control-flow.md.

## Task 12b: Structured runtime errors

Implemented a typed ScriptError carrying number, description, procedure and physical line. Native unwinding transports only explicitly raised script errors; catch_script returns Result and rethrows unrelated Rust panics. Error number [, description] uses the reference default messages. Core numeric conversions, arithmetic overflow/division, Currency errors, selected Date/condition conversions, zero For step and unmatched Return now raise typed errors. Source frames restore caller locations, direct branches and loops set physical condition lines, and CFG nodes set their source line. Unhandled typed errors print a stable diagnostic and exit with status 1. Remaining built-in validation sites still use native panics and require explicit migration before claiming complete recoverable error parity. Next: procedure-local handlers and resume edges.

## Task 12c: Procedure-local handlers

Implemented On Error GoTo label, On Error GoTo 0, and the XPscript numbered-handler forms On Error number GoTo label/0. Specific handlers take precedence over general handlers. Handler state is invocation-local; errors cross native call boundaries with their original typed payload. A handler cannot catch its own errors while active. Compile-time label checks apply even to unreachable handlers. Resume and error inspection follow in tasks 12d/12e. Existing unmigrated runtime panics are not recoverable.

## Task 12d: Error continuation

Implemented On Error Resume Next, Resume/Resume 0, Resume Next and Resume label. CFG nodes retain explicit after-statement edges for failed conditions, nested blocks and loop headers. Handler continuation frames preserve active nested locals, counted range state and GoSub stacks; completed side effects and procedure-level handler changes are not rolled back. Retry of a failed For value assignment does not advance the range. Resume without a saved error raises 20. Disabling all handlers or setting automatic Resume Next discards pending resume frames, following the reference. Error inspection and remaining validation migration follow.

## Task 12e: Error inspection and validation normalization

Implemented Err, Erl, Error and Error$ (bare and callable forms; Error/Error$ accept an optional lookup number). Captured errors preserve the originating procedure's physical line across calls. Explicit Resume clears error inspection state; automatic Resume Next retains it. Migrated remaining user-facing scalar/string/math/date/encoding/random validation failures to typed script errors, preserving invariant failures as native Rust failures. Native regression tests cover error state, lookups, BOM/CRLF physical lines, recoverable validation failures and metadata/arity. Full external reference corpus parity, future APIs, source maps and updated Windows/macOS evidence remain open.

## Source includes and error origin inspection

Implemented compile-time Include with native relative and absolute .xps paths, nested include expansion, include-once identity, cycle rejection, BOM-aware input and file-local source mapping. ErrFunc and ErrFile return the original failing procedure spelling and source file name; Erl remains physical and include-local. All CLI compilation modes use the same path-aware loader. See docs/source-includes.md. Restricted source roots, complete multi-file diagnostic spans and native Windows/macOS verification remain pending.

## Native debug diagnostics

Initial --debug for compile, run, validate, and bare-source compilation. Compiler diagnostics include Rust source file/line/column, native rustc diagnostics remain visible, and failed native builds retain generated Rust locally. Debug executables include native debug symbols and an unexpected-panic hook. Typed script errors, error numbers, handlers, resume targets and error origin APIs are unchanged. See docs/debug.md. The --info, dependency auditing, daemon/cache and complete reference CLI parity tasks remain pending.

## Task 13: Select Case

Implemented native Select Case with value lists, inclusive ranges, relational comparisons, Case Else, nested selections and direct/CFG lowering. Selector evaluation happens once. Case tests and statements retain physical source locations. Retry uses the saved selector, and Resume Next after a failed selector or Case test exits the selection. Added native regressions and four language keyword symbols. Locale/Option Compare, colon-separated statements and full reference parity remain pending.

## Task 14a: Native arrays

Implemented one-to-eight-dimensional fixed/dynamic arrays, explicit and Option Base bounds, typed indexed reads/writes, checked ReDim and ReDim Preserve, Erase, LBound, UBound and IsArray. Array metadata extends TypeName/DataType/IsScalar/IsNumeric. Runtime errors and source origin work in direct and CFG execution. Bounds follow XPscript; total allocation is capped and failed resize preserves prior storage. Documentation and JSON API inventory updated. See docs/arrays.md. Whole-array value operations and array library functions follow in 14b/14c.

## Task 14b: Array values and iteration

Implemented shared whole-array assignment, typed array parameters, array results through Variant, live scalar ByRef element slots, and one-dimensional ForAll/Exit ForAll in direct and CFG lowering. Array parameter rebinding is local; element mutations are shared. ForAll takes a stable entry snapshot and preserves continuation state. Regression fixtures cover error propagation and source origins, repeated aliases, nested loops, ByVal copies and invalid type/rank. Three ForAll keywords added to API inventory. Exact mutation-during-enumeration parity and the remaining array library follow separately.

## Rust safety and release build policy

The compiler workspace forbids unsafe Rust; every project crate must inherit the workspace lint. Cargo release builds and direct rustc builds use optimization level 3, fat LTO, one codegen unit and enabled overflow checks. Debug mode adds diagnostic information without weakening these settings. No new dependencies.

### Low-priority deferred runtime hardening (late backlog)

The owner has assigned this migration low priority in the late implementation backlog. Continue with Task 14c and the remaining core language, standard library and CLI implementation milestones before scheduling this hardening task. It is not a completion gate for Task 14 or the next implementation milestone. Reassess priority if a concrete security defect or release requirement emerges. The current workspace lint and release policy remain mandatory; do not introduce new project-owned unsafe Rust.

- [ ] Replace the existing emitted local-clock FFI in src/local_clock_runtime.rs with a reviewed safe cross-platform Rust API, preserve host-local time and TZ behavior, and retain native standalone executable deployment. Do not introduce runtime shell commands as a substitute.
- [ ] Once the local-clock migration is complete, enforce forbid(unsafe_code) in all generated Rust source, including normal and debug executables. Verify all native targets and add a negative lint regression.

- [ ] Evaluate Jiff (including `TimeZone::try_system()`) or another safe API, review licenses and security advisories, lock dependencies, and preserve static native deployment and release/debug settings. Preserve millisecond precision, fractional offsets, DST, and typed script errors. Review the exploratory tests on `feature/safe-local-time` before reusing them; they are not yet verified.

The Cargo workspace lint does not cover runtime fragments embedded as text and passed directly to rustc. The two existing local-clock unsafe blocks are not yet eliminated; the compiler's own crate policy is enforced immediately. See docs/rust-build-policy.md.

## Task 14c: Native array library

All ten scoped functions (Array, Split, Join, ArrayAppend, ArrayGetIndex, ArrayReplace, ArrayUnique, ArraySlice, ArraySplice and ArraySort) are implemented, documented and covered by native regression tests. Linux branch CI 201 and pull request CI 202 passed. See docs/arrays.md and docs/functions/README.md. Full reference parity remains open: locale collation, general Option Compare semantics, allocated empty results, fixed-array splice resizing and reference-corpus verification. This milestone closes initial implementation, not those parity tasks. Native Windows and macOS verification remains pending.

## Task 15: Constants and persistent state

- [x] 15a: Initial native constants. Procedure-local and module-level declarations, inferred and explicit scalar types, compile-time scalar expressions, immutable reads, earlier constant aliases and ByRef temporary copies. Linux implementation CI run 49777961002 passed.
- [x] 15b: Initial module-level scalar variables and fixed/dynamic arrays. Persistent shared slots, compile-time fixed bounds and native debug coverage. Linux CI run 49785068580 passed; merged in PR #35.
- [x] 15c: Initial Static declarations. Individual procedure-level scalar and array declarations retain storage across calls. Linux CI run 49787496377 passed; merged in PR #36.
- [x] 15d: Static Sub/Function modifiers. Procedure-level Dim variables use persistent slots; parameters and function results retain per-call semantics. Linux CI run 49792889718 passed; merged in PR #37.
- [x] 15e: Procedure-local constant bounds for static arrays, preserving textual Include order. Linux CI run 49799907668 passed; merged in PR #38.
- [x] 15f: Nested static declarations with procedure scope, following XPscript CoreCompatibilityTranspiler.DiscoverStaticLocals at the pinned reference revision. Existing checked fixed-array allocation is retained. Linux CI run 49803339495 passed; merged in PR #39.
- [x] 15g: Module symbol shadowing by local Dim, Const, Static and parameter declarations. Linux CI run 49805917630 passed; merged in PR #40.
- [x] 15h: Reference state compatibility. Add Public/Private module declarations, Initialize entry fallback and pinned reference fixtures. Linux CI run 49808398821 failed only at the reference Null fixture's incorrect runtime-error expectation. Corrected the test to require source validation, consistent with the pinned XPscript implementation record. Linux CI run 49810534612 passed; merged in PR #41. Reference execution comparison and remaining deviations are tracked in docs/reference-state-parity.md.

See docs/constants.md. Calls, Variant constants, Null/Empty and full reference parity remain open. Native Windows and macOS verification remains pending. The existing local-clock adapter is isolated as an emitted-only fragment without changing its code.

## Task 16: Native Lists

- [x] 16a/16b: Procedure-local typed List declarations and indexed read/write, using HashMap with separate insertion order. Linux CI run 49814893843 passed; merged in PR #42.
- [x] 16c: IsElement and Erase (whole list and element). Linux CI run 49817931367 passed; merged in PR #43.
- [x] 16d: ForAll aliases, ListTag and mutation semantics. Linux CI run 49821836171 passed; merged in PR #44.
- [x] 16d.1: ListCount(list) extension, O(1) checked Long count via HashMap::len. Linux CI run 49821836171 passed; merged in PR #44.
- [x] 16e: Typed list parameters, indexed ByRef elements, same-type list assignment and explicit ByVal(expression) argument copying for existing scalar, Variant, array and list types. Deduplicate declaration and call-site copies. Linux CI run 49834859795 passed; merged in PR #45. Future object copying and whole-list Variant returns remain open.
- [x] 16f: Module and persistent static lists. Linux CI run 49838645663 passed; merged in PR #46. Pinned reference preprocessors do not explicitly lower these storage forms.
- [x] 16g: Reference fixtures and differential verification. Latest native CI run 49846618610 and pinned reference comparison run 49846618609 passed (six fixtures, 12 stdout/exit-code comparisons); merged in PR #47. Remaining differences documented in docs/reference-list-parity.md.

## Task 17: User-defined Types

- [x] 17a: Named Type declarations with scalar fields, typed member access, value assignment, local/module/static storage, typed parameters and returns. Linux CI run 49850125354 passed; merged in PR #48.
- [x] 17b: Nested Type fields, forward type resolution, cycle detection, recursive value copies and full-path ByRef aliases. Linux CI run 49864269192 passed; merged in PR #49.
- [x] 17c: Fixed and dynamic scalar array fields, checked constant bounds, ReDim/Preserve/Erase, indexed ByRef arguments, detached whole-Type copies and pinned fixtures. Linux CI run 49874200054 passed; merged in PR #50.
- [x] 17d: Collection elements and Variant/object integration where reference semantics permit.
  - [x] 17d.1: Typed lists of Type values, value snapshots, deep ByVal list copies, indexed ByRef and ForAll member aliases. Native extension; Linux CI run 49880426923 passed; merged in PR #51.
  - [x] 17d.2: Direct indexed member paths and typed arrays of Type values; bound aggregate allocations and verify reference behavior.
    - [x] 17d.2a: Direct Type list indexed member reads/writes, nested scalar array elements and ByRef/ByVal arguments. Linux CI run 49887941668 passed; merged in PR #52.
    - [x] 17d.2b: Typed arrays of Type, indexed array member paths, bounded eager default expansion, typed ForAll and indexed field ReDim/Erase. Native extension; Linux CI run 49909258189 passed; merged in PR #53. Type arrays inside Type fields and dynamic aggregate memory accounting remain deferred.
  - [x] 17d.3: Variant/object integration; keep unsupported reference semantics explicit.
    - [x] 17d.3a: Verify scalar Variant fields, descriptor bounds, rejected scalar writes and direct Type/Variant diagnostics in Linux CI. Passed run 49923737706, PR #54.
    - [x] 17d.3b: IsObject classification for Type values, scalars and arrays. Reference run 50011548511 identified two owner-approved differences for default Type-array elements (including Variant descriptor access). Exact per-implementation regression expectations added; Linux compiler run 50012361739 and reference run 50012361727 passed; merged in PR #56.
- [x] 17e: Pin nine Type fixtures and verify separate native and AST outcomes. See [Type parity](docs/reference-type-parity.md).

## Deferred Task 17f: Recursive Types and object model design

- [ ] 17f.1: Resolve recursive type graph components and nullable recursive fields.
- [ ] 17f.2: Typed nullable record storage, explicit initialization and Null reset.
- [ ] 17f.3: Bounded deep value copies, transactional assignment and self-copy.
- [ ] 17f.4: Member paths, ByRef aliases, ByVal deduplication and typed Null errors.
- [ ] 17f.5: Integrate arrays, lists, module and static slots.
- [ ] 17f.6: Bound depth, allocations, copy and destruction; preserve safe Rust.
- [ ] 17f.7: Reference comparisons, documentation and regression tests.

Deferred by owner. Do not implement as part of 17e. See [recursive Type and Class design](docs/recursive-type-class-design.md).

## AST reference migration

- [x] Compare Type and List fixtures against XPscript investigate-ast-compiler at eb47a0680091334edabee8f566db6dd0c6c0beb0. Retain independent native checks and documented AST differences.

## Task 18 Classes and objects

- [x] 18a: [Class declarations](docs/classes.md), field visibility metadata, forward and self references, collision checks and Linux AST comparison.
- [x] 18b.1: Direct local Class slots, Nothing, Set, New, shared identity and scalar field visibility.
- [x] 18b.2a: Procedure-level Class references across jumps, GoSub, error handlers and Resume.
- [x] 18b.2b: Nested flow locals, static and module objects.
- [x] 18b.2c: Inspect typed Class variables before New, after allocation and after Set to Nothing.
- [x] 18b.2d: Class reference fields, chained Set/member access and tracing heap ownership for self/mutual cycles. Native positive/negative regression fixtures and Linux CI run 50173201144 passed. Methods, lifecycle and graph-aware ByVal remain Task 18c.
- [ ] 18c: Methods, lifecycle, properties and inheritance. Verify ByRef and graph-aware ByVal separately.
  - Graph-aware ByVal Class method parameters: Linux CI run 50485239686 passed for graph identity, cycles, deep chains, collection, mutation isolation, incompatible arguments and sibling Function calls. Additional Nothing/rebinding regression verified in merged PR #82. Reference AST execution and non-Linux platforms remain unverified.
  - [ ] Inheritance follow-up (separate feature branch after graph-aware ByVal): use XPscript main AST as reference; verify `Class Child Extend Base` and automatic base construction with executable probes.
    - [x] Single inheritance, transitive upcasts, inherited fields and cycle rejection. Linux CI run 50518646460 passed, including negative assignment/visibility tests and inherited reference aliases.
    - [x] Inherited methods and Protected visibility. Linux CI run 50532903396 passed native transitive inheritance and access rejection tests.
    - [x] `Virtual`/`Override`/`Final` modifiers, signature checks and concrete-type dispatch for methods; virtual Property Get/Let dispatch and accessor signature validation. Native positive/negative coverage passes; XPscript reference and non-Linux verification remain pending.
    - [x] Explicit Parent method calls before, after or between subclass statements; bypass virtual dispatch for the selected parent implementation.
    - [ ] Preserve concrete runtime class, inherited fields, sharing and cycles in graph-aware ByVal copies. Document divergence from XPscript reference-snapshot ByVal. Native implementation and regressions passed Linux CI #467; reference verification pending.
    - [x] Abstract classes and methods. Abstract class allocation rejection, bodyless abstract methods, concrete implementation validation, virtual dispatch, Parent-call rejection and protected abstract Function hooks passed Linux CI #486. XPscript reference and non-Linux verification remain pending.
    - [x] Parameterless constructors and destructors. Root-to-leaf construction, automatic base construction, leaf-to-root `Delete` order, per-class field reset, repeated deletion and caller clearing after script errors have native regression coverage. Constructor arguments, scope-exit cleanup and finalizers remain deferred; reference and non-Linux verification are pending.
    - [x] Verify non-virtual public entry points with protected virtual hooks for mandatory validation. Native positive and negative regressions cover concrete override dispatch through a base reference, rejected submissions, forbidden public entry-point overrides and protected-hook access. XPscript reference and non-Linux verification remain pending.
    - [x] Scalar `Property Get` accessors with ByVal scalar arguments, zero-argument paired `Property Let`, inherited reads/writes, signature/visibility checks and documentation. `Property Set`, indexed `Property Let` and virtual Property Get/Let dispatch have native positive/negative tests; reference parity remains pending.
    - [x] Add positive/negative native tests and documentation for the implemented class features. Reference probes are skipped by owner instruction; reference parity remains pending. Multiple inheritance and automatic before/after modifiers are deferred.

  - Native sibling Class Function scalar ByRef: private field mutation, return values, default ByRef, repeated aliases and incompatible storage diagnostics. Linux CI run 50468153451 passed. XPscript AST parity and non-Linux platforms remain unverified.
