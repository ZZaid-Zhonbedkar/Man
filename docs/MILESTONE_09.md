# Milestone 9 — Fixed arrays and tuples

Status: Complete

- Fixed-size arrays of scalar types use `sys.TYPE[N]` declarations and exact-length typed initializers.
- Array reads and writes use runtime checks for negative and out-of-range indices.
- Heterogeneous scalar tuples use `sys.tuple(TYPE, ...)`, tuple literals, checked positional access, and mutable field writes.
- Arrays and tuples use inline C storage and the host C ABI layout.

Dynamic arrays, slices, and compound values in function parameters or returns are follow-up Era 1 work tracked under Milestone 20's completion checklist. Safe heap ownership and borrowing remain in Era 2.
