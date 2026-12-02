# Milestone 10 — Structs and layout

Status: Complete

- `STRUCT Name { field: sys.TYPE }` declarations for scalar fields and nested struct fields.
- Named struct literals must initialize every field exactly once; field types are checked.
- Named field reads and mutable writes, including chained nested access.
- Nested by-value layout ordering and diagnostics for unknown fields/types and recursive by-value layouts.
- Structs lower to C `struct Man_Name` definitions. Field order follows the source declaration; padding and alignment follow the host C ABI.
- A struct value is mutable only when declared with `let MOV`; immutable bindings reject field writes.
- Struct methods and struct values in function parameters/returns remain later work.
