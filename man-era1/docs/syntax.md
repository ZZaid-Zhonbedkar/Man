# Era 1 syntax

This document records syntax implemented in ManBase and the planned Era 1 surface. New syntax becomes implemented only when its milestone is completed.

## Implemented declarations

Top-level declarations are visible throughout the program. Declarations inside functions and SCOPE blocks are local.

    let sys.int count = 10
    let MOV sys.int total = 0
    const sys.str title = "Man"
    final sys.bool ready = true

Variables are immutable unless declared with let MOV. const and final declare immutable values. They currently have the same compile-time mutation rule; compile-time evaluation is planned separately.

## Implemented lexical blocks

    let sys.int value = 5

    SCOPE {
        let sys.int value = 10
        sys.out(value)
    }

    sys.out(value)

The inner value shadows the outer value only until the matching brace. Names declared in a block cannot be used after it closes. Nested SCOPE blocks are supported.

## Implemented functions

    let sys.int x = 33

    FUN multiply(x) -> {
        let sys.int y = 3
        sys.out(sys.op(x * y))
    }

    CALL FUN(multiply)

Function parameters are passed by value. A bare call uses same-named top-level variables as arguments for compatibility with the original DevNotes. Explicit arguments are also accepted: CALL FUN(multiply(x)).

The current function ABI is void-returning with scalar parameters. Return values, recursion rules, and function values are scheduled for later milestones.

## Expressions and I/O

    sys.out("Hello from MAN!")
    sys.out(sys.op(10 + 8))
    let MOV sys.obj answer = ()
    answer = sys.in("Answer: ")
    sys.out(answer)

The current scalar types are sys.int, sys.float, sys.str, sys.bool, and sys.obj. The frontend emits C and uses cc for native compilation.

## Planned syntax

Milestone documents specify the planned grammar for primitive widths and literals, control flow, functions with return types, arrays, tuples, structs, enums, pointers, modules, classes, closures, generics, traits, error handling, concurrency, and compile-time metaprogramming.


## Primitive widths and literals (Milestone 4)

Man supports sys.i8, sys.i16, sys.i32, sys.i64 and sys.u8, sys.u16, sys.u32, sys.u64 integer types. sys.int remains an alias for signed 64-bit. sys.f32 and sys.f64 define floating-point widths; sys.float remains an alias for sys.f64. sys.char stores one ASCII character.

Integer literals are checked against their declared width. String escapes include newline (\\n), carriage return (\\r), tab (\\t), null (\\0), backslash (\\\\), and escaped quote characters. Raw strings use r"..." and preserve backslashes literally.


## Expressions and type rules (Milestone 5)

Expressions support arithmetic (+, -, *, /, %), comparisons (==, !=, <, <=, >, >=), boolean operators (&&, ||, !), and integer bitwise operators (&, |, ^, <<, >>, ~). Operator precedence is parsed before C generation. Integer division produces a floating-point result.

Use sys.cast(sys.i16, expression) for an explicit numeric cast. Assignments and initializers reject incompatible types; numeric widening and in-range integer literals are accepted.
