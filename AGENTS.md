# AGENTS.md

## Repo Snapshot

- Project: `game-warz`
- Language: Rust
- Package manager and build tool: Cargo
- Rust edition: 2024
- Current crate type: single binary crate
- Current entry point: `src/main.rs`
- Existing source is minimal, so follow standard Rust conventions unless the repo establishes a stronger pattern later.

## Instruction Sources

- Checked for Cursor rules in `.cursor/rules/`: none found.
- Checked for a workspace `.cursorrules` file: none found.
- Checked for Copilot instructions in `.github/copilot-instructions.md`: none found.
- This file is the primary agent-facing instruction document for the repository right now.

## Working Agreements For Agents

- Prefer small, targeted changes over speculative refactors.
- Keep the project compiling after each meaningful edit.
- If you introduce a new module, wire it through `main.rs` or `lib.rs` explicitly.
- Favor standard library solutions before adding dependencies.
- Do not add a crate unless it materially improves correctness, ergonomics, or testability.
- If you add a dependency, choose a widely used crate and keep feature flags minimal.

## Build Commands

- Build debug: `cargo build`
- Build release: `cargo build --release`
- Check without producing a binary: `cargo check`
- Clean artifacts: `cargo clean`

## Lint And Format Commands

- Format all code: `cargo fmt`
- Check formatting without changing files: `cargo fmt -- --check`
- Run Clippy: `cargo clippy --all-targets --all-features`
- Treat warnings as errors during linting: `cargo clippy --all-targets --all-features -- -D warnings`

## Test Commands

- Run all tests: `cargo test`
- Run tests and show captured output: `cargo test -- --nocapture`
- Run one test by exact or partial name: `cargo test test_name`
- Run one exact unit test name: `cargo test test_name -- --exact`
- Run tests in a specific test target: `cargo test --test integration_test_name`
- Run tests in a specific module or prefix: `cargo test module_name::`
- Run doc tests only: `cargo test --doc`
- Re-run quickly after edits with less output: `cargo test -q`

## Single-Test Guidance

- For a unit test in the same file or module tree, use `cargo test some_test_name`.
- For an exact match when names overlap, use `cargo test some_test_name -- --exact`.
- For an integration test file like `tests/cli.rs`, use `cargo test --test cli`.
- For a specific integration test case, use `cargo test --test cli test_case_name`.
- If the codebase grows into a workspace later, prefer package-qualified commands like `cargo test -p game-warz some_test_name`.

## Verified Current State

- `cargo build` succeeds.
- `cargo test` succeeds.
- `cargo clippy --all-targets --all-features -- -D warnings` succeeds.
- At the time this file was written, there are no actual test cases yet.

## File And Module Layout

- Keep executable startup logic in `src/main.rs` light.
- Move reusable logic into dedicated modules instead of growing `main.rs` indefinitely.
- If reusable logic becomes substantial, consider adding `src/lib.rs` and testing through the library surface.
- Group related code into modules with a clear responsibility.
- Prefer one conceptual unit per file once the project grows beyond trivial size.

## Imports

- Group imports by standard library, external crates, then local crate modules.
- Keep import lists stable and explicit.
- Prefer importing the specific items used instead of broad globs.
- Avoid `use module::*` unless a macro-heavy test module clearly benefits.
- Remove unused imports rather than suppressing warnings.

## Formatting

- Use `rustfmt` defaults; do not hand-format against the formatter.
- Keep lines readable rather than packing expressions tightly.
- Prefer trailing commas in multiline literals and match arms because they produce cleaner diffs.
- Let `cargo fmt` settle layout for structs, enums, long function calls, and chained methods.

## Types And API Design

- Prefer concrete types when they improve readability.
- Add explicit type annotations where inference becomes hard to follow.
- Use `struct` and `enum` names in `UpperCamelCase`.
- Use functions, variables, and modules in `snake_case`.
- Use constants and statics in `SCREAMING_SNAKE_CASE`.
- Prefer `&str` over `String` for borrowed inputs.
- Prefer slices like `&[T]` over `&Vec<T>` in function signatures.
- Return iterators or collections deliberately; do not expose complexity accidentally.
- Keep public surfaces minimal until a broader API is actually needed.

## Ownership And Borrowing

- Borrow by reference first; clone only when ownership transfer is truly needed.
- Prefer immutable bindings by default.
- Mark variables `mut` only when mutation is required.
- Keep lifetimes elided when obvious; add named lifetimes only when they clarify relationships.

## Error Handling

- Do not use `unwrap()` or `expect()` in production paths unless failure is impossible and the message is meaningful.
- In `main`, prefer returning `Result<(), E>` when operations can fail.
- Propagate errors with `?` instead of manual match boilerplate when no extra context is needed.
- Add context at boundaries where the raw error would be ambiguous.
- Model domain failures with dedicated error types once the project has nontrivial logic.
- In tests, `expect()` is acceptable when it makes failures clearer.

## Control Flow And Logic

- Prefer straightforward control flow over cleverness.
- Keep functions focused on one job.
- Break up long functions before they become difficult to scan.
- Prefer `match` when handling meaningful enum variants.
- Prefer `if let` or `let ... else` for single-pattern happy paths.
- Avoid deeply nested conditionals when early returns make the code clearer.

## Naming Conventions

- Name functions after the action they perform.
- Name booleans like predicates, such as `is_ready`, `has_moves`, or `should_exit`.
- Name collections with plural nouns.
- Avoid abbreviations unless they are standard Rust or domain terminology.
- Favor names that reflect game-domain intent if the project evolves beyond the starter binary.

## Comments And Docs

- Write comments only when intent is not obvious from the code.
- Prefer improving naming and structure instead of explaining weak code with comments.
- Use Rustdoc comments consistently for Rust items you add or change.
- Document modules with `//!` when they have a focused responsibility worth naming.
- Document functions, structs, enums, struct fields, and enum variants with `///`, even when they are private.
- Keep doc comments factual and brief; explain purpose, invariants, and key behavior rather than restating types.
- Keep comments current; stale comments are worse than no comments.

## Testing Expectations

- Put small unit tests near the code they exercise with `#[cfg(test)]`.
- Use integration tests in `tests/` for CLI behavior or public API flows.
- Test observable behavior, not implementation details.
- Cover error paths for parsing, validation, and command handling.
- When fixing a bug, add or update a test that fails before the fix when practical.

## Dependency And Feature Hygiene

- Keep `Cargo.toml` tidy and alphabetized when it becomes longer.
- Prefer default features off when a crate is large and only a subset is needed.
- Avoid duplicate crates that solve the same problem.
- Revisit dependency choices if compile time or binary size becomes a concern.

## CLI And Output Guidance

- Keep user-facing output concise and intentional.
- Use `eprintln!` for error reporting and `println!` for normal output.
- Ensure messages help users understand what happened and what to do next.

## When Editing This Repo

- Run `cargo fmt` after code changes.
- Run `cargo clippy --all-targets --all-features -- -D warnings` after meaningful logic changes.
- Run `cargo test` after behavior changes, even if the suite is small.
- If you touch only one area and tests exist, run the most specific test first, then the full suite if risk is moderate.

## Safe Defaults For Agents

- Assume standard Rust toolchain behavior unless the repo later adds toolchain pinning.
- Assume no hidden workspace members unless new manifest files appear.
- Prefer additive changes over broad renames in a small repo.
- If conventions evolve, update this file so future agents inherit the newer guidance.
