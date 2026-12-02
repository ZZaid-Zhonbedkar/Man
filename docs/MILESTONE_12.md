# Milestone 12 — Raw pointers and references

Status: Complete

- Raw pointer types use `sys.ptr(TYPE)` and lower to C pointer declarators, including nested pointers and pointers to user-defined types.
- Address-of (`&value`) creates a raw pointer; dereference (`*pointer`) reads or writes the pointed-to value only inside `UNSAFE` blocks.
- `null` is an explicit nullable pointer value. Pointer initialization, assignment, and equality/inequality checks against `null` are type checked.
- Pointer arithmetic (`pointer + integer`, `pointer - integer`, and same-type pointer subtraction) is accepted only inside `UNSAFE` blocks.
- Pointer types work in function parameters, return values, and struct fields with C ABI-compatible declarations.
- Updated the `man` launcher to rebuild when either Rust source module changes.

Raw pointers do not carry ownership or lifetime guarantees. The programmer is responsible for validity, alignment, bounds, aliasing, and keeping pointed-to storage alive. Safe heaps, borrowing, and lifetime checking remain Era 2 work.
