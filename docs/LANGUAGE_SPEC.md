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
- Event declarations using `when (...) : event` and `end`.
- Comments beginning with `#` or `//`.

## 2. Functions (prototype)

Functions can currently be declared without parameters and called as standalone statements:

```xeno
function SayHello()
    print("Hello from XENOVA!")
end

SayHello()
```

Current limitations: functions do not yet accept parameters or return values, and their statements currently share the runtime's global variable environment. These are planned improvements.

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

### Events

```xeno
when (anyplayer) : joins
    print("Welcome!")
end
```

An event declaration is recognized and registered by the v0.1 prototype. It does **not** connect to a real player/game event source yet. That integration belongs to the future engine and event API.

## 3. Syntax conventions

- Parentheses are used for command arguments and conditions.
- A single `=` assigns a value.
- `==` compares two values.
- Text uses double quotes.
- Blocks end with `end`.
- Indentation is recommended for readability; block structure is determined by keywords, not indentation.
- Names are case-sensitive.

## 4. Compiler pipeline

The initial implementation uses a small interpreter pipeline:

1. **Lexer:** converts source text into tokens and records line/column positions.
2. **Parser:** builds a structured syntax tree and reports syntax errors.
3. **Runtime:** evaluates supported statements and expressions.

This is an intentional first milestone. A typed intermediate representation, semantic analysis, optimizer, native code generation, package manager, and platform backends are future work.

## 5. Planned language features (not implemented yet)

- Static type system and type inference.
- Functions, modules, classes and structured data.
- Loops and richer collections.
- Application and file declarations.
- Full property access and object model.
- Real event dispatch and asynchronous tasks.
- Safe memory model and concurrency.
- Standard library and package system.
- Native compilation and debugging support.

## 6. Design principle

**Easy to read. Easy to write. Difficult to misuse. Extremely powerful.**

The language is being designed as a general-purpose language. The early interpreter is a learning and validation milestone, not the final performance architecture.
