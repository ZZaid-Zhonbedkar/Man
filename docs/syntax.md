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


## Branching (Milestone 6)

    IF score >= 10 {
        sys.out("high")
    } ELSE IF score > 5 {
        sys.out("middle")
    } ELSE {
        sys.out("low")
    }

Conditions must have type sys.bool. SWITCH selects on an integer value:

    SWITCH day {
        CASE 1:
            sys.out("one")
        CASE 2:
            sys.out("two")
        DEFAULT:
            sys.out("other")
    }

CASE values are integer literals. Each arm exits at its closing block; fallthrough is not implicit. Enum MATCH is scheduled after enum support.


## Loops and jumps (Milestone 7)

    WHILE count < 3 {
        count = sys.op(count + 1)
    }

    FOR (let MOV sys.int i = 0; i < 3; i = i + 1) {
        IF i == 1 {
            CONTINUE
        }
        sys.out(i)
    }

    DO {
        count = sys.op(count + 1)
    } WHILE count < 5

BREAK and CONTINUE are valid only inside loops (BREAK also exits SWITCH). RETURN exits a void function. LABEL name: and GOTO name are supported only within the same function and lexical block.

## Typed functions and recursion (Milestone 8)

    FUN factorial(n: sys.int) -> sys.int {
        IF n <= 1 {
            RETURN 1
        } ELSE {
            RETURN n * factorial(n - 1)
        }
    }

    sys.out(factorial(6))

A parameter is passed by value. Legacy untyped parameters default to `sys.i64`, and `-> {` declares a void function. Scalar result types follow `->`; RETURN expressions and call arguments are type checked. Returning a value from a void function, or using a void call as an expression, is rejected. Raw pointers and pass-by-reference safety rules remain for later memory milestones.

## Fixed arrays and tuples (Milestone 9, complete)

    let MOV sys.int[4] scores = [10, 20, 30, 40]
    sys.out(scores[2])
    scores[2] = 35

The declared length must be positive and match the number of initializer values. Elements use the declared scalar type. Indexing is checked at runtime; a negative or out-of-range index stops the program with an error. Arrays are inline fixed-size C arrays. Dynamic arrays and slices are scheduled for the Era 1 completion checklist in Milestone 20. Heterogeneous scalar tuples use `sys.tuple(TYPE, ...)`, initialize with `(value, ...)`, and access positions with `.0`, `.1`, and so on:


    let MOV sys.tuple(sys.int, sys.str) item = (7, "seven")
    sys.out(item.0)
    item.0 = 8

Tuple fields use the declared scalar types. Array and tuple function parameters and return values are not implemented yet.


## Structs and layout (Milestone 10)

    STRUCT Point {
        x: sys.int
        y: sys.int
    }

    STRUCT Segment {
        start: Point
        end: Point
    }

    let MOV sys.Segment line = Segment { start: Point { x: 1, y: 2 }, end: Point { x: 8, y: 9 } }
    sys.out(line.start.x)
    line.start.x = 3

Struct literals name every field exactly once, and fields are checked against their declared types. Nested structs use the same literal form. `let MOV` permits writes to fields; `let`, `const`, and `final` values remain immutable. C controls field padding and alignment for the target ABI. Recursive by-value layouts are rejected. Struct methods and structs in function signatures are not available yet.
