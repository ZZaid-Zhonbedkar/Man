# Milestone 11 — Enums, tagged unions, and patterns

Status: Complete

- C-style enums have unique explicit or automatic signed 32-bit discriminants and typed `EnumName.Variant` values.
- `MATCH` and enum `SWITCH` validate variants, reject duplicates, require exhaustive coverage or `DEFAULT`, and reject unreachable defaults.
- Tagged unions support unit, scalar, enum, tuple, struct, and nested tagged payloads with typed constructors.
- Match arms bind scalar and aggregate payloads, destructure tuple positions, and recursively destructure nested struct fields with optional aliases.
- Enum and tagged values work as function parameters and return types. Struct values also pass and return by value.
- The C backend emits named enums and tag-plus-union structs. Compound definitions are dependency ordered and recursive by-value layouts are diagnosed.

C enums use signed 32-bit discriminants. Tagged payloads use the host C ABI layout. Sum types use by-value C calling conventions; ownership and borrowing rules remain in Era 2.
