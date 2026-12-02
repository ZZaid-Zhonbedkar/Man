# Man Era 1 changelog

## 2026-12-02 — Milestone 10: Structs and layout

- Added named structs, typed literals, field access, and field mutation through `let MOV`.
- Added nested struct literals and chained field access.
- Added dependency ordering and a diagnostic for recursive by-value layouts.
- Documented C ABI field order, padding, and alignment.
- Emit the array bounds helper only when a source file declares a fixed array, removing unused-function warnings from programs such as `hello.man`.
- Verified the hello, arrays, and nested structs examples; no unused `man_index` warning appeared for hello.

## 2026-12-02 — Milestone 9: Fixed arrays and tuples

- Marked fixed arrays and tuples complete; moved dynamic arrays, slices, and compound function ABI work to Milestone 20's Era 1 completion checklist.

## 2026-11-29 — Milestone 9: Fixed arrays and tuples

- Added fixed-size scalar array declarations and exact-length typed initializers.
- Added element reads and mutable element writes with runtime bounds checks.
- Added an arrays example and documented the supported C representation.
- Added heterogeneous scalar tuples with initialization, checked positional access, and mutable field writes.
- Fixed declaration parsing so whitespace inside tuple types such as `sys.tuple(sys.int, sys.str)` is accepted.
- Dynamic arrays, slices, and compound function parameters/returns are tracked for the Era 1 completion checklist in Milestone 20.

## 2026-11-29 — Milestone 8: Typed functions and return values

- Added typed scalar parameters and scalar result types while preserving legacy void functions.
- Added value-returning calls in expressions, recursion, and arity/type checks.
- Added RETURN expression validation and clarified pass-by-value stack behavior; reference semantics stay in later memory work.
- Added a recursive factorial syntax example and marked Milestone 8 complete.


## 2026-11-27 — Milestone 7: Loops and jumps

- Added WHILE, DO ... WHILE, and FOR loops with boolean-condition checks.
- Added validated BREAK, CONTINUE, and void RETURN statements.
- Added function-local labels and GOTO with lexical-scope validation.


## 2026-11-27 — Milestone 6: Branching and matching

- Added boolean IF / ELSE IF / ELSE blocks with branch-local scopes.
- Added integer SWITCH with CASE and DEFAULT arms.
- Added diagnostics for invalid conditions, duplicate labels, and malformed branches.
- Deferred enum matching until enum support.


## 2026-11-27 — Milestone 5: Expressions and type rules

- Added a tokenizing precedence parser for scalar expressions.
- Added typed arithmetic, comparisons, boolean and bitwise operators.
- Added assignment compatibility checks and sys.cast(target, expression).
- Added typed printing for expression results.


## 2026-11-27 — Milestone 4: Primitive types and literals

- Added signed and unsigned integer widths from 8 to 64 bits with literal range checks.
- Added f32/f64, ASCII char literals, escaped strings, and raw r"..." strings.
- Mapped the expanded types to stable C integer and floating types.


## 2026-11-27 — Milestone 3: Lexical scopes and constants

- Added nested SCOPE blocks with lexical lookup and shadowing.
- Added immutable const and final declarations.
- Added a scope example that checks nested shadowing and visibility after block exit.
- Created the Era 1 architecture, syntax, changelog, and 20-milestone documentation set.
- Added the manip command entry point for the Core compiler.

## 2026-11-27 — Milestone 2: Scalar values and basic functions

- Added scalar declarations, mutability checks, sys.out, arithmetic, and sys.in.
- Added FUN declarations and CALL FUN(...) calls with local variables and scalar parameters.
- Added Linux man launcher and function examples.

## 2026-11-27 — Milestone 1: ManBase bootstrap

- Added the Rust ManBase command.
- Added a C transpilation and host compilation pipeline for Linux.
- Added run, build, and transpile commands.
