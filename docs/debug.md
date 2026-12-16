# Native debug diagnostics

```sh
xpscriptext --debug run program.xps
xpscriptext run program.xps --debug
xpscriptext compile program.xps -o program --debug
xpscriptext validate program.xps --debug
```

Debug is an opt-in compiler diagnostic mode, not a change to the XPScript execution model. The same source, parser, AST, semantic checks, CFG, code generator, optimization level and runtime error semantics apply. Normal script diagnostics and exit status remain intact. On Error, Resume, Err, Error$, Erl, ErrFunc and ErrFile continue to work exactly as in normal mode. Typed ScriptError unwinds do not trigger native panic hooks.

Compiler traces include a Rust source file, line and column, source loading, parse counts, procedure lowering (direct or CFG), generated Rust size, native compiler path, native compilation timing/status and execution status. Explicit frontend error sites in the lexer, parser, source loader and code generator emit their Rust origin in debug mode. Normal diagnostics are still emitted separately with the original XPScript locations. Unexpected compiler Rust panics include their native source location and a forced backtrace. Native rustc output remains unmodified on stderr in both modes.

Debug-generated executables use `-C debuginfo=2` with the same release optimization, fat LTO, single codegen unit and enabled overflow checks as normal native builds. If an unexpected native Rust panic occurs, the hook prints its generated Rust source location, message, original XPScript procedure/file/line if available, and a forced backtrace. The failure is not converted into a catchable script error. Normal typed script failures are unchanged. A compiled debug executable retains this panic hook when executed independently.

On a failed debug native build, or an abnormal non-script exit during debug run, the CLI reports the retained temporary generated-source directory. This is local diagnostic material; it can contain source literals and should be removed after investigation. Unix temporary directories are created with owner-only permissions; other systems use their native directory security defaults. Successful invocations and ordinary script errors use normal temporary-file cleanup. No runtime argument values are printed by debug tracing. Debug logs can reveal source paths and diagnostics, so review them before sharing.

Rust backtrace symbol detail depends on the compiler binary's build symbols. For full symbols in the compiler itself, build with `cargo build --release --config profile.release.debug=2 --locked`. The panic location and explicitly instrumented Rust error sites are available without that setting. Generated Rust source locations are not the same as the Rust implementation's source locations; both are labelled accordingly.

The compiler's existing machine-readable symbols interface is unaffected. Full XPscript --info, dependency auditing and daemon/cache parity are pending.
