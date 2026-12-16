# Conditional statements

Multiline syntax:

```vb
If condition Then
    Print "first"
ElseIf otherCondition Then
    Print "second"
Else
    Print "fallback"
End If
```

Only the first matching branch executes. ElseIf and Else are optional; If blocks can be nested. Empty arms are accepted. An ElseIf may also contain its first statement on the same line after Then. Each block-local Dim is scoped to its branch; outer variables remain accessible. Exit Sub and Exit Function retain their procedure semantics inside conditional blocks.

Single-line syntax:

```vb
If amount > 0 Then Print "positive" Else Print "not positive"
```

Single-line If accepts one statement per arm and has no End If. Nested inline If binds Else to the nearest unmatched If. Colon-separated statement lists are not implemented.

Conditions accept Boolean values, nonzero numeric values, and case-insensitive True/False text. Empty and Null are false. Invalid condition strings and Date values fail. Comparisons with Null produce Null and therefore select the false branch.

For compatibility with the XPscript comparison-condition preprocessor, And/Or chains containing a comparison use short-circuit evaluation at the condition level. The right operand is skipped when the left determines the result. Ordinary logical expressions, including integer bitwise operations and conditions without comparisons, remain eager. Function arguments and arithmetic subexpressions retain their expression semantics.

References: XPscript AdvancedXPScriptTranspiler.cs, OperatorArrayCompatibilityPreprocessor.cs, TypeCoercionRuntimeSource.cs and samples/null-boolean-conditions.xps at the pinned reference revision. Culture-specific conversion and broader statement-layout parity remain pending.
