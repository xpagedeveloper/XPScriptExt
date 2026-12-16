# Filesystem portability contract

All XPScriptExt filesystem and file I/O features must support Linux, Windows and macOS. This applies to compiler input/output, generated executables, runtime file functions and statements, archives, temporary files, and future filesystem APIs. XPscript and its editor extension are read-only references.

## Implementation rules

- Use Rust std::path::Path/PathBuf and std::fs/OpenOptions for path handling and I/O. Do not construct native paths by concatenating separators. Preserve native OsStr/OsString values internally; document conversion boundaries where the language requires String.
- Define script-level separator, relative-path/current-directory, root, drive and UNC behavior explicitly. Compare against the XPscript reference. Never treat a Windows drive or UNC path as a valid local Unix path by accident. Do not normalize away symlink-sensitive parent components.
- Keep case sensitivity, Unicode normalization and filename restrictions filesystem-dependent. Do not assume case-insensitive lookup, case-sensitive lookup, or identical Unicode normalization across operating systems.
- Treat text encoding, BOM handling and line-ending behavior as explicit language semantics. Binary I/O must preserve every byte, including NUL and non-UTF-8 values. Use UTF-8 without BOM as the default for text I/O on all three platforms. Honor the program-wide Option Charset and explicit operation-level charset overrides (see text-encoding.md); use the shared BOM-aware decoder at complete text input boundaries. Detect UTF-8/UTF-16LE/BE before fallback decoding, reject unsupported UTF-32 BOMs and malformed Unicode, and preserve embedded U+FEFF. Never strip BOMs from binary data. File stream/output-preamble integration must be tested. This deliberately differs from XPscript's Latin-1 legacy default. Never silently reinterpret existing Latin-1 files as UTF-8.
- Use portable open modes, checked offsets and RAII cleanup. Flush buffered writes before repositioning or closing. Specify one-based BASIC file offsets, random record behavior and EOF semantics.
- Do not silently overwrite files, follow symlinks, or recurse across symlinked directories unless the API contract defines that behavior. Define regular-file versus directory checks, dangling symlinks, recursive traversal and errors. Preserve existing source/output safety checks.
- Define portable error categories and map native errors without assuming numeric OS error values. Use platform-specific adapters only when needed, including file sharing/locking, file attributes, permissions, timestamps and executable permissions.
- Prefer portable file metadata. Unsupported OS-specific operations must return an explicit error, never a false success. Document conditional semantics such as Windows file sharing, Unix mode bits, and macOS volume case sensitivity.
- Use temporary isolated test directories, deterministic fixtures and cleanup. Tests must not depend on administrator privileges, a user's home directory, drive C:, or system-wide configuration.

## Required verification matrix

Linux GitHub Actions remains the ordinary compiler build/test gate as requested. Before claiming filesystem compatibility for all three platforms, run the same filesystem contract tests natively on Linux, Windows and macOS. Add a dedicated filesystem workflow with ubuntu-latest, windows-latest and macos-latest for filesystem implementation changes. This is a separate portability gate, not a replacement for the Linux compiler workflow. Until the user authorizes non-Linux hosted runners, Windows and macOS checks may instead run locally using the same Cargo tests; record the actual OS/toolchain/results. No cross-platform completion claim without evidence.

| Scenario | Linux | Windows | macOS |
|---|---|---|---|
| Relative/absolute paths, spaces and Unicode filenames | required | required | required |
| Create/read/write/append/rename/copy/delete | required | required | required |
| Directory traversal, missing files and wrong object kind | required | required | required |
| Binary data, text encoding, BOM and LF/CRLF | required | required | required |
| File position, EOF and record access | required | required | required |
| Permissions, attributes, timestamps | required | required | required |
| Symlinks and links, platform-supported cases | required | required | required |
| File locking, sharing and concurrent access | required | required | required |
| Compiler output paths, cleanup and overwrite protection | required | required | required |

## Implementation order

- [ ] Portable path and error abstraction plus contract tests.
- [ ] FileExists, DirExists, IsFile, IsDir, FileLen and metadata.
- [ ] ReadFile, ReadLines, ReadBytes, write/append helpers and encoding.
- [ ] Directory creation, enumeration, copy/move/delete and recursive operations.
- [ ] Open/Close/Reset, Print/Write/Input, EOF/LOF/Loc/Seek and FreeFile.
- [ ] Binary/random record modes and locking with platform adapters.
- [ ] Attributes, permissions, file timestamps and drive semantics.
- [ ] Native Windows/macOS test evidence and final compatibility matrix.

All items require tests and documentation; a Linux pass alone does not establish Windows or macOS behavior.
