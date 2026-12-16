# Compiler implementation TODO

Reference only: [XPscript](https://github.com/xpagedeveloper/XPscript/tree/394720a6a7fd7ee3c9be1dba78d051682758306f). Never write to that repository. Reference CLI: docs/cli-reference.md and src/XPScript.Compiler/XPScriptCompilerCommandLine.cs; grammar: docs/language.md, docs/language-reference.md and samples/byval-copy-semantics.xps.

Each item requires positive and negative tests; unsupported features must fail explicitly. Do not mark parity complete until tested against the reference.

## Language
- [ ] 01 Lexer, source spans, case-insensitive identifiers, comments, escaped strings, newline statements.
- [ ] 02 AST and parser: Option Declare, Dim, assignment, Print, scalar types, arithmetic, Sub Main, Function, Call, ByVal, ByRef (default), function-name return.
- [ ] 03 Semantic validation, scoped symbols, native Rust backend and scalar runtime; test compile and execute.
- [ ] 04 Numeric conversion parity, Byte/Integer/Long/Single/Double/Boolean/String, Currency, Date, Variant and Object; default values, overflow and coercion.
- [ ] 05 Optional parameters, Exit Sub/Function, comparison and logical operators, If/ElseIf/Else.
- [ ] 06 For/Next, Do/Loop, While/Wend, Select Case.
- [ ] 07 Constants, module state, Static, arrays, lists, types/classes, property and object semantics.
- [ ] 08 Includes, source maps, error handling, GoTo/GoSub and compiler diagnostics.
- [ ] 09 Standard library functions in reference order; filesystem, archives, images, HTTP, SMTP/IMAP, databases, desktop.
- [ ] 10 Native FFI, dependency audit/license/SBOM, packaging, CI targets and compatibility corpus.

## CLI parity (implement individually, no silent no-op)
| Reference argument | Status / acceptance |
|---|---|
| compile SOURCE, bare SOURCE, xpscriptc SOURCE | pending native build |
| run SOURCE | pending isolated compile/run, exit propagation |
| -o / --output PATH | pending output path |
| --Args STRING | pending reference quote splitting; Application.Args/ArgCount/CommandLine |
| Application.ExitCode | pending writable exit status |
| --info | pending quiet run default, progress to stderr; security warn implication |
| --platform / --rid RID | pending six desktop RIDs and toolchain validation |
| --runtime true/false | pending define native equivalent (no .NET runtime) |
| --single-file / --singlefile true/false | pending native packaging semantics |
| --result-format text/json/xml | pending diagnostic schema parity |
| validate SOURCE / --stdin / --filename | pending semantic validation |
| --debug / --no-daemon | pending debugging and cache semantics |
| --security off/warn/strict | pending actual Cargo and native dependency audit |
| --restricted / repeatable --source-root | pending include sandbox |
| --preprocessor SPEC | pending explicit trusted preprocessing design |
| --target webiis / --embed-assets | pending deployment and assets |
| dependencies / security / patch | pending Cargo-backed dependency governance |
| describe / symbols / explain / mcp | pending machine interface |
| web / fastcgi / service / openapi | pending hosts and scaffolding |

Native backend design: Rust source generation via AST, no interpreter requirement at deployment. Initially no third-party crates. Track unsupported syntax rather than silently accepting it. Reference default parameters are ByRef, not ByVal. CLI flag syntax takes precedence over inconsistent examples in the cheat sheet.
