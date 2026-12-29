# XENOVA Language Specification — v0.1.0

**Status:** Initial prototype specification  
**Pronunciation:** ZENOVA  
**File extension:** `.xeno`

XENOVA aims to be easy to read, easy to write, difficult to misuse, and powerful enough for serious software. This document records the syntax implemented by the first prototype and separates it from planned language features.

## 1. First prototype capabilities

The v0.1.0 interpreter supports:

- String, number and boolean literals.
- Mutable variables declared with `var`.
- Immutable constants declared with `const`; reassignment is rejected at runtime.
- Duplicate variable/constant declarations in the same runtime scope are rejected.
- Variable reassignment.
- `print(...)` output.
- Arithmetic: `+`, `-`, `*`, `/`.
- Comparisons: `==`, `!=`, `>`, `>=`, `<`, `<=`.
- `if (...)`, optional `else`, and `end`.
- `while (...)` loops with `end`.
- `for name in Range(start, end)` loops with an inclusive start and exclusive end; ranges are limited to 1,000,000 iterations.
- Functions with named parameters, argument passing, isolated local call scopes, and early `return` statements.
- Event declarations using `when (...) : event` and `end`.
- Comments beginning with `#` or `//`.

## 2. Functions (prototype)

Functions can currently accept named parameters and be called as standalone statements:

```xeno
function Greet(name)
    print(name)
end

Greet("Hello from XENOVA!")

function GetAnswer()
    return(42)
end

GetAnswer()
```

Functions can return a value with `return(expression)`. Returning immediately exits the function, including when used inside an `if` block. A `return` at top level is rejected. Function calls are currently standalone statements, so returned values are not yet assignable to variables or usable inside larger expressions. Function calls use isolated local variable environments; parameters are available inside the function body and do not leak into the caller's scope.

## 3. Syntax examples

### Output

```xeno
print("Hello, XENOVA!")
```

### Variables and assignment

```xeno
var username = "Developer"
var score = 10
score = score + 5
print(score)
```

### Conditions

```xeno
if (score >= 10)
    print("Requirement reached!")
else
    print("Keep progressing!")
end
```

### For loops

`Range(start, end)` counts upward from `start` and stops before `end`. Both bounds must be whole numbers. Equal or descending bounds produce zero iterations. The loop variable is scoped to the loop and any previous variable with the same name is restored afterward.

```xeno
for number in Range(1, 4)
    print(number)
end
```

This prints `1`, `2`, and `3`. Ranges larger than 1,000,000 iterations are rejected to prevent accidental runaway work.

### Events

```xeno
when (anyplayer) : joins
    print("Welcome!")
end
```

An event declaration is recognized and registered by the v0.1 prototype. It does **not** connect to a real player/game event source yet. That integration belongs to the future engine and event API.

## 4. Syntax conventions

- Parentheses are used for command arguments and conditions.
- A single `=` assigns a value.
- `==` compares two values.
- Text uses double quotes.
- Blocks end with `end`.
- Indentation is recommended for readability; block structure is determined by keywords, not indentation.
- Names are case-sensitive.

## 5. Compiler pipeline

The initial implementation uses a small interpreter pipeline:

1. **Lexer:** converts source text into tokens and records line/column positions.
2. **Parser:** builds a structured syntax tree and reports syntax errors.
3. **Runtime:** evaluates supported statements and expressions.

This is an intentional first milestone. A typed intermediate representation, semantic analysis, optimizer, native code generation, package manager, and platform backends are future work.

## 6. Planned language features (not implemented yet)

- Static type system and type inference.
- Function return values in expressions, modules, classes and structured data.
- Richer collections and iteration features beyond integer `Range` loops.
- Application and file declarations.
- Full property access and object model.
- Real event dispatch and asynchronous tasks.
- Safe memory model and concurrency.
- Standard library and package system.
- Native compilation and debugging support.

## 7. Design principle

**Easy to read. Easy to write. Difficult to misuse. Extremely powerful.**

The language is being designed as a general-purpose language. The early interpreter is a learning and validation milestone, not the final performance architecture.
