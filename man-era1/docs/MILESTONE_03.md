# Milestone 3 — Lexical scopes and constants

Status: Complete

Add nested lexical blocks and explicit immutable declarations.

- SCOPE { ... } creates a nested lexical scope.
- Inner names may shadow visible outer names.
- Names created in a block are unavailable after its closing brace.
- const and final declarations are immutable.
- A block-local declaration remains local even when it shadows a top-level variable.

const and final currently share immutable assignment semantics. Compile-time evaluation and constant folding are planned separately.
