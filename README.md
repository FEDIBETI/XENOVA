# XENOVA

**Pronounced:** ZENOVA  
**Current version:** 0.1.0 — early language prototype  
**License:** Apache-2.0

XENOVA is an ambitious general-purpose programming language and development ecosystem designed around one idea:

> Easy to read. Easy to write. Difficult to misuse. Extremely powerful.

The long-term vision includes a native compiler, runtime and engine, visual development environment, Android-first mobile tooling, and later Windows and Linux support.

## Current status

XENOVA is at the beginning of development. Version 0.1.0 is a small Rust-based interpreter prototype, not yet the final native compiler or full engine.

The current prototype can:
- Read `.xeno` source files.
- Tokenize and parse XENOVA statements.
- Print strings, numbers and booleans.
- Declare and update variables.
- Evaluate basic arithmetic and comparisons.
- Run `if / else / end` conditions.
- Recognize and register `when (...) : event` declarations.
- Report lexer, parser and runtime errors with useful context.

**Important:** Event declarations are currently recognized and registered as declarations only. They are not connected to real game, player, application or UI event sources yet. The `const` keyword is also accepted but is not immutable in this prototype.

## Run XENOVA

You need the Rust toolchain installed.

Run an example:

```sh
cargo run -- run examples/hello.xeno
```

Check syntax without executing:

```sh
cargo run -- check examples/basics.xeno
```

Show the compiler version:

```sh
cargo run -- --version
```

## Example

```xeno
var username = "Developer"
var score = 8

score = score + 4

print("Welcome, " + username)
print(score)

if (score >= 10)
    print("You passed!")
else
    print("Keep going!")
end

when (anyplayer) : joins
    print("Welcome to the game!")
end
```

## Repository layout

- `src/` — XENOVA interpreter prototype.
- `docs/` — language specification and design notes.
- `examples/` — sample XENOVA programs.
- `.github/workflows/` — automated build and test workflow.

## Development direction

1. Establish and test the language syntax.
2. Expand the lexer, parser, diagnostics and semantic analysis.
3. Introduce a typed intermediate representation and stronger type safety.
4. Build the runtime, standard library and real event system.
5. Develop native compilation and optimization.
6. Build the XENOVA Engine, Workspace and Studio.
7. Deliver Android tooling first, then Windows and Linux.

The stages above are a roadmap, not claims that those features already exist.

## Documentation

See [the XENOVA v0.1.0 language specification](docs/LANGUAGE_SPEC.md).

## Contributing

The language is still evolving. Please open an issue before making large syntax or architecture changes so that proposed changes can be discussed first.
