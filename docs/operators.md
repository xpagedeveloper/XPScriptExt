# Comparison and logical operators

The compiler uses AST expression precedence. Highest to lowest: unary plus/minus, multiplication/division, integer division, Mod, addition/subtraction, concatenation, comparisons, Not, And, Or, Xor, Eqv, Imp. Parentheses override precedence.

Comparisons: =, <>, <, <=, >, >=. XPscript alternate spellings ><, =< and => are accepted. Results are Boolean, except comparisons with Null propagate Null. Empty compares as zero with numeric values. Typed String pairs use ordinal UTF-16 comparison; Variant numeric strings compare numerically. Date comparisons accept Date, numeric OLE serials and supported date text; Boolean dates and invalid text fail. Long-to-Long comparisons preserve exact integers. Currency-to-Currency and Currency-to-integer comparisons preserve decimal precision; mixed floating comparisons retain normal floating limitations.

Not, And, Or, Xor, Eqv and Imp return Boolean when all operands are Boolean; otherwise they use signed 64-bit bitwise operations. Mixed Boolean/integer logic uses True=1 per the XPscript runtime Convert.ToInt64. Empty propagates through logic; explicit Null numeric logic fails. Expression operands are evaluated eagerly, following the reference expression helpers; comparison-based If conditions now short-circuit top-level And/Or chains. See conditionals.md.

Culture-sensitive comparison, Option Compare, Like, exponentiation and object identity remain pending. No new runtime dependency is introduced.

References: XPscript docs/language-reference.md, TypeCoercionRuntimeSource.cs, OperatorArrayCompatibilityRuntimeSource.cs and OperatorArrayCompatibilityPreprocessor.cs at the pinned reference revision.
