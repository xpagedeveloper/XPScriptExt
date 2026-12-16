# Select Case

```xps
Sub Main()
    Dim value As Long
    value = 4
    Select Case value
    Case 0, 1
        Print "low"
    Case 2 To 5
        Print "range"
    Case Is >= 6
        Print "high"
    Case Else
        Print "other"
    End Select
End Sub
```

Expected output:

```text
range
```

The selector is evaluated once per execution of the selection. A Case may contain a single expression, a comma-separated condition list, an inclusive ascending range, or an Is comparison (=, <>, <, <=, >, >= and lexer-supported aliases). Conditions are tested in source order; the first matching condition selects its arm without fallthrough. Later conditions and arms are not evaluated. Case Else is optional and must be last. Empty selections, empty arms and an Else-only selection are accepted. Nested selections and block-local declarations are supported.

Comparison follows the XPscript LSCoreCompare model: Empty sorts before nonempty values, numeric text can match numeric values, dates compare by date value, and other values compare as text. Native integral and Currency comparisons retain their available precision instead of coercing everything to Double. Text comparison is ordinal UTF-16 until locale/Option Compare support. Null is distinct from Empty and follows text conversion for non-date comparisons. Range endpoints are evaluated once when reached.

The native direct generator uses a scoped selector. The CFG generator retains a hidden selector slot, including in continuation snapshots. A failed selector or Case test resumes after the whole selection under Resume Next; a failure in an arm resumes at the following statement. Resume retries the faulting selector or Case header, preserving an already evaluated selector. Error inspection retains the original physical file and line in both normal and debug modes. Existing label restrictions still apply; colon-separated inline statements are not implemented.

References: [HCL LotusScript Select Case](https://help.hcl-software.com/dom_designer/14.0.0/basic/LSAZ_SELECT_CASE_STATEMENT.html), XPscript CoreCompatibilityTranspiler.cs and CoreCompatibilityRuntimeSource.cs. The native implementation uses first-match short-circuit evaluation as specified by HCL; the reference XPscript preprocessor can emit eager logical Or for comma lists. Exact culture-dependent behavior and the full reference corpus are pending.
