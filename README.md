# Man Era 1: The Core
<img src = "../logo/logo.png">

ManBase is the Rust compiler and C transpiler for the Man language. It currently targets Linux and uses the system C compiler (cc) to produce native programs.

## Build

From this directory:

```bash
manip --version
```
The Linux launcher builds ManBase with Cargo on first use. It uses /tmp/manbase-target because this checkout's parent directory contains a colon.

## Use
```bash
manip run examples/hello.man
manip build examples/operations.man
manip transpile examples/hello.man -o hello.c
manip run examples/hello.man
```
run transpiles to C, compiles with cc, and runs the program. build compiles a native executable without running it. Generated C and binaries go into target/ under the current working directory.

The manip launcher is intended for global installation. After the Core folder is placed under ~/.local/share and its launcher is linked from ~/.local/bin, use commands such as manip run /path/to/program.man from any working directory.

## Implemented syntax

- sys.out(...) for string and scalar output
- let sys.int|float|str|bool|obj and width-specific integer/float/char declarations
- let MOV ... for variables that can be reassigned
- const and final declarations for immutable values
- SCOPE { ... } blocks with lexical lookup and shadowing
- IF / ELSE IF / ELSE and integer SWITCH / CASE
- WHILE, DO WHILE, FOR, BREAK, CONTINUE, void RETURN, LABEL, and constrained GOTO
- arithmetic expressions inside sys.op(...)
- sys.in(prompt) into mutable string or object variables
- FUN name(parameters) -> { ... } function declarations
- CALL FUN(name(arguments)) calls, with bare parameters resolved to same-named globals
- ## ... ## comments, including comments after a statement

Functions use i64 parameters and have local scopes. A bare call such as CALL FUN(multiply) passes global variables matching the function's parameter names, preserving the original DevNotes example. Variables declared in a SCOPE block are hidden after that block closes; inner declarations may shadow outer names.

Imports/exports as module linking and array storage remain to be implemented. Unsupported statements are reported with their source line.
