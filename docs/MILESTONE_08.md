# Milestone 8 — Typed functions, return values, and recursion

Status: Complete

- Functions accept typed scalar parameters (`name: sys.TYPE`) and default to `sys.i64` for legacy untyped parameters.
- Function declarations can name a scalar result type after `->`; `-> {` keeps the legacy void form.
- Value-returning calls work inside expressions, including recursive calls. Calls check argument count and compatible types.
- RETURN expressions are checked against the declared result type; void functions reject returned values, and value functions reject bare RETURN.
- Parameters are passed by value and live in the generated C function's stack frame. Pass-by-reference and pointer safety are left for later memory work.

Example: `FUN factorial(n: sys.int) -> sys.int { ... }`.
