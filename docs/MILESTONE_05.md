# Milestone 5 — Expressions and type rules

Status: Complete

Add a tokenized expression parser with precedence and scalar type checking.

- Arithmetic, comparison, boolean, and integer bitwise operators.
- Numeric promotions, float division, and explicit sys.cast(target, expression).
- Type compatibility checks for declarations, assignments, and function arguments.
- Typed sys.out formatting and line-numbered expression diagnostics.

The outer statement grammar remains line-oriented. Control-flow conditions and their scopes are handled in Milestone 6.
