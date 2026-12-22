# Changelog

All notable changes to REVOLANG are documented in this file.

## [0.1.0] — 2026-12-22

### Added
- **Phase 0 (Foundation):** Specification v0.1, EBNF grammar, ADR-0001/0002/0003, `SECURITY.md`, `CONTRIBUTING.md`, `ROADMAP.md`.
- **Phase 1 (Frontend):** `revo-source`, `revo-diagnostics` (`miette`), `revo-token`, `revo-lexer` (`logos`), `revo-ast`, `revo-parser` (whitespace-independent recursive-descent + Pratt parser with contextual `a`).
- **Phase 2 (Semantics):** `revo-types` (no silent coercions), `revo-semantic` (scoping, immutability, loop/return checks, forward top-level functions, type checking).
- **Phase 3 (Interpreter):** `revo-runtime` (RC environments, capabilities, resource limits), `revo-interpreter` (AST evaluator), `revo` CLI.
- **Phase 4 (Bytecode VM):** `revo-bytecode` (compiler, serializer, validator), `revo-vm` (stack VM with scoped frames & exception unwinding), interpreter/VM conformance tests.
- **Phase 5 (Native Compiler):** `revo-ir` (`REVOIR`, verifier, constant folding/DCE optimizer), `revo-compiler` (pluggable backend + Cranelift native codegen linked via `gcc`), 3-way conformance test (`AST == VM == Native EXE`).
- **Phase 6 (Standard Library):** `revo-stdlib` shared by interpreter & VM (`core`, `collections`, `text`, `math`, `time`, `json`, `paths`, capability-gated `files` & `environment`).
- **Phase 7 (Security & Benchmarks):** `revo-security` (`PermissionPolicy`, path traversal defense, env allowlist), adversarial security tests, `benchmarks/bench.revo`, `scripts/bench.ps1`.
- **Phase 8 (Tooling):** `revo-format`, `revo-lint`, `revo-lsp` (stdio JSON-RPC 2.0), `vscode-extension`, expanded CLI (`format`, `lint`, `new`, `bytecode`, `ir`, `mcp-tools`).
- **Phase 9 (AI Ecosystem):** `revo-ai` (provider-independent configs/trait, mandatory validation pipeline, diagnostic prompt builder, sandboxed MCP tools).
- **Phase 10 (Docs & Release):** Complete Programming Guide, CLI reference, stdlib reference, GitHub Actions CI & Release workflows, release build & SHA-256 verification.

### Known Limitations (Planned for v0.2+)
- OOP (`class`, inheritance, interfaces) and multi-file `import`/`export` modules.
- Optional LLVM backend (`revo-backend-llvm`).
- OS-level sandboxing (Linux namespaces/seccomp, Windows Job Objects, WASI) and `cargo-fuzz` targets.
- `async`/`await`, channels, and multi-threaded concurrency.
