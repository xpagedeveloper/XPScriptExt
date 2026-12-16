# Loops

```vb
Dim i As Long
For i = 1 To 5 Step 2
    Print i
Next i
```

Output: 1, 3, 5. The start, end and step expressions are evaluated once in that order. The range uses signed 64-bit integers, including ties-to-even conversion of fractional inputs, following the XPscript Range helper. Step defaults to 1. Negative steps count down. A zero step fails before executing the body. The loop variable must be declared with a numeric or Variant type. Each iteration assigns the yielded value; changes to the loop variable in the body do not alter the range. After the loop the variable retains its last assigned value. A range that never executes leaves it unchanged. Overflow at the signed 64-bit endpoints terminates the range instead of wrapping. Next may omit its variable or name the matching For variable.

```vb
While condition
    Print "while"
Wend

Do While condition
    Print "pre-test while"
Loop

Do Until condition
    Print "pre-test until"
Loop

Do
    Print "post-test while"
Loop While condition

Do
    Print "post-test until"
Loop Until condition

Do
    Exit Do
Loop
```

Pre-test conditions may skip the body; post-test conditions execute the body at least once. Conditions reuse the If conversion and comparison-based short-circuit rules. Nested loops and block-local declarations are supported. Exit For, Exit Do and Exit While leave the nearest enclosing loop of the named kind; an unmatched exit is a compile-time error. Unlike XPscript's unlabelled C# break emission, matching exits can leave an outer loop of a different kind. Exit Sub and Exit Function retain their procedure semantics. Do not combine pre-test and post-test conditions in one Do block.

Reference: XPscript AdvancedXPScriptTranspiler.cs, XPScriptRuntimeSource.cs Range, docs/language-reference.md and samples/statement-layout-audit.xps. ForAll, Select Case and full reference parity remain pending.
