# Rust safety and release build policy

The root Cargo manifest is a workspace with the compiler package inheriting its Rust lints:

```toml
[workspace.lints.rust]
unsafe_code = "forbid"

[lints]
workspace = true

[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
overflow-checks = true
```

All future workspace packages must inherit the lint. Do not weaken the lint or introduce project-owned unsafe Rust.

The compiler's generated programs use a direct rustc invocation, not the Cargo release profile. The native compiler command therefore explicitly supplies `-C opt-level=3 -C lto=fat -C codegen-units=1 -C overflow-checks=yes` in compile, run and validate. Debug mode additionally supplies debuginfo without changing optimization or error semantics.

Overflow checks are a defense against accidental integer wrapping in implementation code. They do not replace checked script arithmetic and typed XPScript error 6. Unexpected Rust failures remain distinct from recoverable script errors. On Error, Resume, Err and source-origin inspection must continue to behave as before.

## Existing native runtime safety blocker

The compiler's own Rust crate is covered by the workspace lint. The generated runtime is currently assembled from text fragments, so Cargo's lint does not inspect those fragments. The existing host-local clock implementation in src/date_runtime.rs calls localtime_r on Linux/macOS and GetLocalTime on Windows through two unsafe Rust blocks. These blocks have not been removed in this policy change. A separate migration must use a reviewed safe Rust API, preserve local time and timezone behavior, and retain native standalone executable deployment. Do not substitute external shell commands for native local-clock access. Enforce forbid(unsafe_code) at the root of generated Rust after the migration, and verify native Linux, Windows and macOS execution.

Fat LTO may increase build time; CI retains its native regression and release smoke checks with an expanded timeout. The existing machine-readable language API is unchanged. No Cargo dependencies or lockfile changes are introduced by this policy.
