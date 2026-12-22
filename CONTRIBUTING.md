# Contributing to REVOLANG

## Mandatory Engineering Rules

1. **No fake functionality** — Never present stubs, mocks, or hardcoded outputs as working language features.
2. **No translation-only shortcuts** — REVOLANG compiles and executes through its own frontend, IR, interpreter, VM, and compiler.
3. **No silent errors or silent coercions** — Use explicit `Result` types and rich diagnostics (`miette`).
4. **Shared semantics** — Never duplicate language rules independently between interpreter, VM, and compiler.
5. **Minimal `unsafe` Rust** — Any `unsafe` block must be strictly necessary, minimized, and justified with a `// SAFETY:` comment.
6. **Honest status reporting** — Only mark features complete in `ROADMAP.md` after they compile and pass automated tests.
7. **No hardcoded secrets** — Keep credentials and API keys out of source control.

## Development Workflow

Once the Rust workspace is initialized (Phase 1+):

1. Write or update the relevant spec/ADR for any semantic change.
2. Implement the change cleanly within the proper crate boundary.
3. Add unit tests, integration tests, and (where applicable) conformance tests.
4. Run formatting, linting, and tests:
   - `cargo fmt --check`
   - `cargo clippy --workspace --all-targets -- -D warnings`
   - `cargo test --workspace`
5. Update `ROADMAP.md` and docs truthfully.

## Architecture Decision Records (ADRs)

Significant design choices live in `docs/adr/` as numbered markdown files (`ADR-XXXX-title.md`) documenting Context, Decision, and Consequences.
