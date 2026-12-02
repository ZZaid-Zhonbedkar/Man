# Era 1 architecture

Era 1 grows ManBase into a complete general-purpose programming language. Its compiler is written in Rust and currently transpiles Man source to C, then invokes the host C compiler.

## Current pipeline

    .man source
       |
       v
    line-oriented statement parser plus tokenized, precedence-aware expression parser
       |
       v
    C source generation
       |
       v
    cc -> Linux executable

The current frontend handles scalar declarations, typed expressions, input/output, functions, lexical SCOPE blocks, IF/ELSE branching, integer SWITCH selection, loops, and validated jumps. It tracks declared names, types, and mutability while emitting C; the expression parser validates operators and assignment compatibility before C generation. Generated C is written under target/ relative to the compiler's working directory.

## Era 1 target architecture

    .man source
       |
       v
    lexer -> parser -> source-spanned AST
       |
       v
    name resolution -> type checking -> control-flow IR
       |
       v
    C backend -> system C compiler -> native executable

The Rust frontend will be split into lexer, parser, AST, diagnostics, semantic analysis, and backend modules as those milestones are implemented. C remains the initial portable native backend. Rust remains the compiler implementation language.

## Era boundaries

- Era 1 — The Core: language syntax, types, functions, data abstractions, modules, and general-purpose programming features.
- Era 2 — Memory: native memory model, safe heaps, ownership, borrowing, and lifetime checking.
- Era 3 — Ecosystems: package manager, dependency resolution, and project CLI.
- Era 4 — Kernels: real-time builds, x86_64 kernel compilation, and operating-system support.
- Era 5 — AI: neural-network and AI-oriented systems.

Era 1 may expose raw pointer syntax as an explicitly unsafe low-level feature. Safe heap ownership and borrow checking belong to Era 2.

## Milestone map

See MILESTONE_01.md through MILESTONE_20.md. The first two record the existing compiler foundation. Milestone 3 establishes nested lexical scopes and immutable declarations. The remaining milestones define the Era 1 completion path.

## Function calling (Milestone 8)

Function signatures carry scalar parameter and result types through semantic checking and C generation. The compiler emits prototypes before function bodies, so recursive and forward calls resolve. Parameters use C's by-value stack calling convention; return expressions and calls in expressions are checked against the declared signature. Pointer arguments and safe borrowing are reserved for Era 2.

## Fixed array representation (Milestone 9, in progress)

A fixed array declaration lowers to a C array with the declared element type and length. The expression checker tracks the element type and extent. Each subscript lowers through a runtime bounds-check helper before C indexing; Era 1 currently supports scalar elements. Dynamic storage and slice views remain on the Milestone 20 completion checklist. Scalar tuples lower to inline anonymous C structs whose positional fields use `_0`, `_1`, etc. Array and tuple function ABI support remains pending.


## Struct representation (Milestone 10)

Named Man structs lower to `struct Man_Name` in generated C, with fields emitted in declaration order. The host C ABI supplies padding and alignment. Nested struct definitions are ordered before their containing definitions; recursive by-value layouts are diagnosed. Field access is type checked, including chained nested fields. Binding mutability controls field writes.
