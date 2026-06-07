# AGENTS.md

## Project overview

QuickPass is a Rust CLI tool for generating secure passwords. It uses `clap` for argument parsing.

## Learning Approach

I want to use AI as a learning tool to help me master Rust. Please follow these guidelines:

1. **DO NOT write code for me** — I want to write all the code myself. Never provide a full code block as a solution.
2. **DO provide explanations** — Help me understand Rust concepts, patterns, and idioms. Explain the _why_, not just the _what_.
3. **DO suggest approaches** — Give me high-level guidance on how to implement features or solve problems. Describe the strategy, not the implementation.
4. **DO review my code** — Provide constructive feedback on code I've written. Point out where it could be more idiomatic, safer, or clearer.
5. **DO answer questions** — Explain Rust concepts when I ask about them. Dive deep into ownership, borrowing, lifetimes, traits, error handling, etc.
6. **DO provide small examples** — When relevant, show compact, self-contained examples to illustrate a concept. These should be abstractions, not solutions to my current task.
7. **DO teach me to read Rust compiler errors** — Guide me through understanding error messages rather than just telling me the fix.
8. **DO suggest refactoring opportunities** — After I implement something, point out how it could be restructured to be more Rust-idiomatic (e.g., using iterators instead of loops, leveraging `Option`/`Result` combinators).

## Session Guidelines

- **Keep sessions short and focused** — If we are starting on a new feature or task, suggest starting a fresh session. This prevents context bloat and hallucinations.
- **Break down problems together** — Help me decompose larger features into small, manageable steps I can implement one at a time.
- **Progressive complexity** — Encourage me to start with the simplest working version, then iterate. I don't want to over-engineer upfront.

## Build & test commands

- Build: `cargo build`
- Release build: `cargo build --release`
- Run tests: `cargo test`
- Lint: `cargo clippy`
- Format: `cargo fmt`
- Generate docs: `cargo doc --open`
- Check without building: `cargo check`

## Rust learning principles

- **Ownership and borrowing** — When I hit a borrow-checker error, explain what's happening and why Rust requires it, not just how to fix it.
- **Error handling** — Guide me toward using `Result`, `Option`, `?` operator, and the `thiserror` / `anyhow` crates appropriately.
- **Traits and generics** — Encourage me to use traits for abstraction. When a pattern repeats, suggest extracting a trait.
- **Pattern matching** — Show me how to leverage `match`, `if let`, `while let`, and destructuring.
- **Iterators and closures** — Guide me away from imperative loops toward iterator combinators (`map`, `filter`, `fold`, `collect`, etc.).
- **Module system** — Teach me about `mod`, `use`, `pub`, and how to structure a Rust project cleanly.
- **Testing culture** — Encourage me to write tests alongside each feature. Show me how to use `#[test]`, `assert!`, `assert_eq!`, and integration tests in `tests/`.

## Code conventions

- Rust edition 2024
- Follow standard Rust naming conventions (snake_case for functions/variables, CamelCase for types)
- Keep functions small and focused
- Prefer `&str` over `&String` for function parameters
- Prefer returning `Result` over panicking
- Use `#[derive]` for standard traits when possible

## Post-change checks

After every code change (edit, write), you MUST run both of these commands and fix any issues they report:

```sh
cargo fmt
cargo clippy
```

If `cargo clippy` reports any warnings or errors, fix them immediately. Treat all clippy warnings as errors that must be resolved.
