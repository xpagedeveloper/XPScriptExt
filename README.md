# XPScriptExt

A new BASIC-style native compiler written in Rust, using [XPscript](https://github.com/xpagedeveloper/XPscript/tree/394720a6a7fd7ee3c9be1dba78d051682758306f) as a read-only language and CLI reference.
The target is to be able to write small embedded software and webassembly tools using this.

## Language reference

XPscript is the read-only compatibility reference for language behavior, extensions, CLI and runtime APIs. See the implementation TODO for compatibility rules.

## Bootstrap

Lexer -> AST parser -> scoped semantic checks -> Rust source generation -> rustc -> native executable.

Initial syntax: Option Declare, typed Dim, Public/Private module declarations, assignment, Print, Sub Main or Sub Initialize, Function with function-name return, Call, explicit ByVal and default ByRef, Exit, basic arithmetic and concatenation, conversion functions. Scalar types: Byte, Integer, Long, Single, Double, Boolean, String. Case-insensitive ASCII identifiers. Full XPScript compatibility is not claimed. No external Cargo dependencies.

See [implementation TODO](IMPLEMENTATION-TODO.md) for individual compatibility and CLI milestones.

## Linux build and tests

Install stable Rust and the system C linker, then:

~~~sh
cargo build --release --locked
cargo test --locked
target/release/xpscriptext run examples/scalars.xps
target/release/xpscriptext compile examples/scalars.xps -o /tmp/xps-ext-example
~~~

For a Codex Linux environment, run `bash .codex/setup-rust.sh` from the repository root. The script installs stable Rust, Cargo, rustfmt, Clippy, Linux ARM cross-compilation targets, common Cortex-M targets and WebAssembly targets (`wasm32-unknown-unknown` and `wasm32-wasip1`). Cross-compilation still needs an appropriate linker or embedded toolchain, and this script does not add WASI SDK, `wasm-bindgen` or firmware flashing tools. The compiler's embedded and WebAssembly runtime support is not implemented yet; installing targets only prepares Rust for compiling compatible Rust crates and future XPScriptExt backends.

GitHub Actions uses only Ubuntu for automated build, unit tests, native compile/run integration tests, and release smoke tests on branch pushes other than main. Merge only after the latest feature branch commit passes CI. Post-merge CI is not required.

## Windows PowerShell

Install Rust stable and Visual Studio C++ Build Tools (MSVC). From the repository root:

~~~powershell
.\scripts\build.ps1
.\scripts\compile.ps1 -Source .\examples\scalars.xps -Output .\scalars.exe
.\scalars.exe
.\target\release\xpscriptext.exe run .\examples\scalars.xps
~~~

The bootstrap refuses to overwrite an existing output file. Use a new output path or explicitly remove a previous output you own.

## Current CLI

~~~text
xpscriptext compile SOURCE [-o OUTPUT | --output OUTPUT]
xpscriptext SOURCE [-o OUTPUT]
xpscriptext run SOURCE [--Args "first second"]
xpscriptext validate SOURCE
~~~

Runtime argument forwarding is implemented; the Application object is pending. Other reference CLI flags are rejected until implemented, including --runtime, --single-file, --security and --platform. This backend emits native binaries; a separate .NET runtime is not required. Cross-target packaging and runtime behavior are not yet implemented.

This is an initial implementation, not verified compatibility with XPscript. Numeric conversions and type widths are provisional. Unsupported constructs fail explicitly where recognized. Source diagnostics preserve physical file locations across Include expansion. See [source includes and error origins](docs/source-includes.md). No changes are made to the original XPscript repository.

## Filesystem portability

All compiler and runtime filesystem functionality targets Linux, Windows and macOS. See [the filesystem portability contract](docs/filesystem-portability.md) for required behavior and platform tests. Linux remains the standard automated compiler test platform; native Windows/macOS verification is required for a full portability claim.

## Coding agent skill

[Ponytail](https://github.com/DietrichGebert/ponytail) is available as a repository-local skill at `.agents/skills/ponytail/SKILL.md` (MIT, pinned upstream revision `c01848810e995f356b91dfcf5d1d24fa8c5dda67`). [AGENTS.md](AGENTS.md) applies its minimal-complete-change rules while preserving project compatibility, regression testing, security and branch/merge requirements. No agent hooks or new Cargo dependencies are installed.

## Text encoding policy

UTF-8 without BOM is the default on Linux, Windows and macOS. Use `Option Charset "iso-8859-1"` or another supported name to select a program-wide text charset. Byte-string functions use the selected charset; partial character slices return replacement characters. Omitted, empty and `default` charset values select the program charset. Explicit `latin1`, `latin-1`, `iso-8859-1` and `ansi` retain Latin-1 behavior for charset-aware functions. This is an intentional deviation from XPscript's legacy Latin-1 default. Source input recognizes UTF-8 and UTF-16 BOMs; malformed Unicode and UTF-32 BOMs are rejected. Future text file I/O follows the same policy; binary data is not transcoded. See [text encoding](docs/text-encoding.md) for all supported names and precedence rules.

## Documentation language

All project documentation and development records are written in English. Use Ponytail full mode when choosing implementations and dependencies, without relaxing project testing, compatibility or security requirements.

## Built-in reference

See the [individual function documentation](docs/functions/README.md) for executable examples, syntax and expected outputs. The [machine-readable API catalog](docs/api.json) is synchronized with `xpscriptext symbols --result-format json`. CI checks registry coverage and executes the documented examples.

## Debug diagnostics

Use `xpscriptext run --debug source.xps`, `xpscriptext compile source.xps --debug`, or `xpscriptext validate source.xps --debug` to diagnose compiler internals. Debug logging goes to stderr, preserves XPScript error semantics and does not change the symbol catalog. See [native debug diagnostics](docs/debug.md).

## Rust safety and release policy

The compiler workspace forbids unsafe Rust. Release builds and generated native programs use optimization level 3, fat LTO, one codegen unit and overflow checks. The existing generated local-clock FFI must be migrated before the emitted Rust can enforce the same unsafe prohibition. See [Rust build policy](docs/rust-build-policy.md).
