# Man Era 1 changelog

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
