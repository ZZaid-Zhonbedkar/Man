# Milestone 6 — Branching and matching

Status: Complete

Add typed conditional branching and integer selection.

- IF, ELSE IF, and ELSE blocks require boolean conditions.
- Each branch has a lexical scope; branch-local values do not escape.
- SWITCH accepts integer values with CASE integer labels and an optional DEFAULT.
- Each CASE arm exits automatically, preventing accidental fallthrough.
- Duplicate labels and malformed branches produce source-line diagnostics.

Enum matching and exhaustiveness checks are deferred until enum types are introduced.
