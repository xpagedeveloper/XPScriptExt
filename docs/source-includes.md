# Source includes and error origins

Include is a compile-time directive compatible with the XPscript source preprocessor.

```vb
Include "lib/common.xps"
Include "lib/nested/helper.xps"
```

A relative path resolves against the directory containing the directive, including when that directive appears inside an included file. A fully qualified native absolute path is accepted: `Include "/opt/project/lib/common.xps"` on Linux/macOS, or `Include "C:\project\lib\common.xps"` on Windows. The loader uses native filesystem path semantics. It does not interpret foreign Windows drive or UNC paths as Unix filenames. Spaces, Unicode filenames, case-insensitive directive spelling, and trailing apostrophe comments are supported. Paths must identify regular .xps files. The loader follows canonical source paths and resolves nested relative includes from the canonical file's parent.

The compiler expands included source in declaration order. Repeated files are included once; cycles fail with the include chain. Unix file identity uses device/inode; other platforms use canonical paths. The nesting limit is 128 files. UTF-8 without BOM is the default for every source file, with UTF-8 and UTF-16 BOM detection independently per file. LF, CRLF and lone CR are normalized. Missing files, invalid encodings, malformed directives and cycles are compilation failures. Includes are read-only and are not needed by the generated native executable.

`compile_file(&Path)` is the path-aware Rust API used by compile, run and validate. The original in-memory compile and compile_bytes APIs do not resolve includes. Include is not a runtime function. Option directives remain program-level and must precede procedure declarations.

## Error origin

```vb
Sub Main()
    On Error GoTo Handler
    Call Worker()
    Exit Sub
Handler:
    Print ErrFunc()
    Print ErrFile()
    Print Erl
End Sub
```

ErrFunc() returns the original failing procedure name with its declaration spelling. ErrFile() returns the original file name including extension, not its full path. Erl returns the one-based physical line within that file, counting blank lines and comments. The origin survives native call propagation, including errors inside included statement fragments. For in-memory compilation ErrFile is empty; if no error has been captured, ErrFunc/ErrFile are empty and Erl is zero. Explicit Resume clears the last captured error; automatic Resume Next preserves it. Source-file basenames are embedded in generated executables; absolute build paths are not embedded by the source map. Compiler diagnostics carrying line IDs are mapped to the original source path and line. Unhandled runtime errors also print the source filename and physical line.

## Limitations

This is ordinary unrestricted compilation of trusted source files. Restricted compilation and repeatable --source-root containment are separate pending CLI tasks. Native Windows/macOS tests are still required; canonical path alias behavior on non-Unix filesystems is not yet verified. Files with the same basename in different directories are indistinguishable by ErrFile alone. Full diagnostic spans/include traces, module-specific options, and dependency discovery remain pending.
