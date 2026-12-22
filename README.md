# REVOLANG

**Code in English. Think in Logic.**

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-d4af37.svg)](LICENSE-MIT)
[![Release](https://img.shields.io/badge/release-v0.1.0--beta-blue.svg)](https://github.com/techabbayi/revolang/releases)
[![Built with Rust](https://img.shields.io/badge/built%20with-Rust-orange.svg)](https://www.rust-lang.org)
[![GitHub](https://img.shields.io/badge/repo-techabbayi%2Frevolang-181717.svg)](https://github.com/techabbayi/revolang)

REVOLANG (`.revo`) is an independent, English-first, general-purpose programming language engineered in Rust for both humans and AI agents.

It combines Python-inspired readability, structured English keywords, Java-style explicit `{ }` block delimiters, and whitespace-independent parsing with a shared compiler frontend powering an interpreter, a bytecode virtual machine, and a native compiler backend.

> **Status: Phases 0–14 Complete — 26-Crate Workspace 100% Verified**
>
> All **26 Rust crates** pass `cargo test --workspace --offline` and `cargo clippy --workspace --all-targets --offline -- -D warnings` with zero warnings (25 crates strictly `unsafe_code = "forbid"`, with only `revo-sandbox-os` isolating Win32 Job Object FFI). Includes **AST Interpreter**, **Bytecode VM**, **Cranelift native compiler** (6 conformance tests: `i64`, `f64`, `Text` concat, `List`, `Map`, `try`/`catch`/`finally`/`throw` + `async`/`await`), **LLVM 23.1.7 `clang -O3` backend** (`revo-backend-llvm`), **Windows Job Object OS sandbox** (`revo-sandbox-os`), `wasm32-wasip1` target, `revo-stdlib`, `revo-modules`, `revo-package-manager`, `revo-concurrency`, `revo-lsp`, `revo-ai` (live HTTP + sandboxed MCP tools), `vscode-extension`, docs, and CI/CD workflows.

## Core Design Principles

- **Independent language** — Own grammar, lexer, parser, AST, semantic analyzer, IR (`REVOIR`), interpreter, bytecode VM, compiler, runtime, and standard library. Not a Python wrapper or translator.
- **No AI runtime dependency** — `.revo` programs execute completely offline and deterministically without any AI service.
- **Whitespace-independent blocks** — `{` opens a block and `}` closes it. Indentation is purely stylistic and never changes program meaning.
- **Standardized English keywords** — Predictable, deterministic grammar. The compiler never guesses intent.
- **Shared semantics** — One frontend feeds the AST interpreter, bytecode VM, and native compiler so observable behavior stays in parity.
- **Security by default** — Capability-based runtime permissions, resource limits, and isolated execution for untrusted and AI-generated code.

## Example

```text
remember application_name as "REVOLANG"
remember age as 19

if age is at least 18 {
    show "Welcome to " plus application_name

    if age is at least 21 {
        show "Advanced access granted"
    }
}
otherwise {
    show "Access denied"
}
```

Single-line formatting has identical semantics:

```text
if age is at least 18 { show "Eligible" }
```

## Architecture Pipeline

```text
REVO Source (.revo)
    |
    v
Source Loader -> Lexer -> Parser -> AST
    |
    v
Name Resolution -> Semantic Analysis -> Type Checking
    |
    v
REVOIR (Intermediate Representation)
    |
    +---------------------+---------------------+
    |                     |                     |
    v                     v                     v
AST Interpreter      Bytecode VM          Native Compiler
    |                     |                     |
    +---------------------+---------------------+
                          |
                          v
                   REVO Runtime & Stdlib
```

## Documentation Index

- [Language Specification v0.1](docs/spec/SPECIFICATION-v0.1.md)
- [Formal EBNF Grammar](docs/spec/grammar.ebnf)
- [ADR-0001: Frontend & Shared Semantics](docs/adr/ADR-0001-frontend-and-shared-semantics.md)
- [ADR-0002: Memory Management Model](docs/adr/ADR-0002-memory-management-model.md)
- [ADR-0003: Compiler Backend Strategy](docs/adr/ADR-0003-compiler-backend-strategy.md)
- [Implementation Roadmap](ROADMAP.md)
- [Security Architecture](SECURITY.md)
- [Contributing & Quality Rules](CONTRIBUTING.md)

## CLI Usage

```text
revo                                        # Launch interactive REPL
revo program.revo                           # Run a .revo file directly
revo -c 'show "Hello, REVOLANG!"'           # Execute an inline snippet

revo run program.revo [--engine ast|vm] [--os-sandbox] [--allow-fs-read] [--allow-fs-write] [--allow-env] [--allow-net] [--deny-stdin] [--max-steps N] [--timeout-ms MS] [--max-heap-mb MB]
revo build program.revo [--backend cranelift|llvm] [--release | --debug] [-o out.exe]
revo check program.revo
revo format program.revo [--check]
revo lint program.revo
revo new my-project
revo tokens program.revo
revo ast program.revo
revo bytecode program.revo
revo ir program.revo
revo mcp-tools
revo version
revo doctor
```

### Standard Library Highlights

- **Core / Text / Math / Collections:** `len`, `to_text`, `to_int`, `to_number`, `upper`, `lower`, `split`, `join`, `trim`, `contains`, `replace`, `abs`, `sqrt`, `pow`, `min`, `max`, `push`, `pop`, `sort`, `reverse`, `keys`, `values`
- **Time / Date / Random / Data:** `time_now_ms`, `date_today`, `datetime_now`, `random_int`, `random_number`, `json_parse`, `json_stringify`, `csv_parse`, `csv_stringify`
- **Capability-Gated Host Access:** `file_read` / `path_exists` (`--allow-fs-read`), `file_write` (`--allow-fs-write`), `env_get` (`--allow-env`), `http_get` (`--allow-net`)

## Stability & Security

- [Stability & Backwards Compatibility Policy](docs/spec/STABILITY-POLICY.md)
- [Security Architecture & Disclosure SLA](SECURITY.md)

## Copyright & Attribution

© 2026 **techabbayi** ([GitHub](https://github.com/techabbayi))  
**Organization:** Sr Digital Telugu — Telugu Developer Community  
**On behalf of:** [AI Lab School India](https://github.com/AI-LAB-SCHOOL-INDIA)  
Licensed under **MIT OR Apache-2.0** (see [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), and [NOTICE](NOTICE)).
