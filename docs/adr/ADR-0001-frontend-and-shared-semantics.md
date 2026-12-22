# ADR-0001: Compiler Frontend & Shared Semantics

- **Status:** Accepted (Phase 0)
- **Date:** 2026-12-22

## Context

REVOLANG requires three execution paths: an AST interpreter, a bytecode VM, and a native compiler. Implementing separate parsers or semantic rules per execution path causes subtle behavioral drift. Additionally, REVOLANG uses standardized multi-word English operator phrases (`is at least`, `multiplied by`, `is not equal to`) alongside curly-brace `{ }` blocks.

## Decision

1. **Lexer:** Use `logos` (zero-copy DFA lexer in Rust) to tokenize source text with byte spans (`revo-source` + `revo-token` + `revo-lexer`).
2. **Parser:** Use a handcrafted recursive-descent + Pratt expression parser (`revo-parser`). Multi-word English keywords are combined into single semantic operator tokens/AST nodes with exact precedence and zero ambiguity.
   - *Why not parser combinators alone?* Recursive descent produces dramatically clearer error diagnostics (with `miette` spans and recovery), handles multi-word phrase lookahead trivially, and avoids deep generic compile-time bloat.
3. **Shared IR:** Both interpreter, bytecode VM, and native compiler consume the **same** validated, type-checked AST and lowered `REVOIR` (`revo-semantic`, `revo-types`, `revo-ir`).
4. **Diagnostics:** Use `miette` for rich, source-annotated compile-time and runtime error reports.

## Consequences

- Guaranteed front-end parity across all execution modes.
- High-quality error recovery and IDE/LSP readiness from day one.
- Requires disciplined versioning of `REVOIR` as new language features are added.
