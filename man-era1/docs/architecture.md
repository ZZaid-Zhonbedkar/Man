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

The current frontend handles scalar declarations, typed expressions, input/output, functions, and lexical SCOPE blocks. It tracks declared names, types, and mutability while emitting C; the expression parser validates operators and assignment compatibility before C generation. Generated C is written under target/ relative to the compiler's working directory.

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
