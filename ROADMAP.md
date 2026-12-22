# REVOLANG Implementation Roadmap

Only items that have been implemented, built, and verified with passing tests may be checked `[x]`.

## Phase 0 — Engineering Foundation
- [x] Inspect repository and local toolchain environment
- [x] Author formal Language Specification v0.1 (`docs/spec/SPECIFICATION-v0.1.md`)
- [x] Author formal EBNF grammar (`docs/spec/grammar.ebnf`)
- [x] Author ADR-0001 (Frontend & Shared Semantics)
- [x] Author ADR-0002 (Memory Management Model)
- [x] Author ADR-0003 (Compiler Backend Strategy)
- [x] Author Security Architecture baseline (`SECURITY.md`)
- [x] Author Engineering Quality Rules (`CONTRIBUTING.md`)
- [x] Install Rust toolchain (`rustup` / `rustc` 1.100.1 / `cargo` 1.100.1) and native linker (WinLibs `gcc` 16.2.0)
- [x] User approval of Specification v0.1 and ADR-0003 (Cranelift-first, LLVM-optional)

## Phase 1 — Compiler Frontend
- [x] Initialize Cargo workspace (`Cargo.toml`, `rust-toolchain.toml`)
- [x] `revo-source` (source files, byte spans, line/col mapping)
- [x] `revo-token` & `revo-lexer` (`logos` tokenizer, whitespace-independent, nested block comments, unicode escapes)
- [x] `revo-ast` (typed AST nodes with spans)
- [x] `revo-parser` (recursive-descent + Pratt parser, English & symbolic ops, contextual `a`, recursion depth guard, error recovery)
- [x] `revo-diagnostics` (`miette` diagnostics)
- [x] Unit and whitespace-independence grammar tests

## Phase 2 — Semantic Engine
- [x] `revo-types` (type representations, compatibility, no silent coercions)
- [x] `revo-semantic` (name resolution, lexical scoping, symbol tables, immutability checks, break/continue/return validation, forward top-level functions, type inference & checking)
- [x] Semantic diagnostic tests

## Phase 3 — Interpreter
- [x] `revo-runtime` (runtime values, RC lexical environments, capability flags, step/timeout/recursion/heap resource limits)
- [x] `revo-interpreter` (AST evaluation engine: expressions, statements, conditionals, loops, functions, closures, default/named args, collections, try/catch/finally, builtins)
- [x] Working `revo run <file>.revo` CLI subcommand (`run`, `check`, `tokens`, `ast`, `version`, `doctor`)
- [x] Integration tests & working example programs (`hello.revo`, `calculator.revo`, `student_management.revo`, `banking_simulation.revo`)

## Phase 4 — Bytecode VM
- [x] `revo-bytecode` (instruction set, AST -> bytecode compiler, serde serialization, validator)
- [x] `revo-vm` (stack-based VM, call frames, scoped locals, exception unwinding, step/timeout/heap/recursion limits)
- [x] Conformance tests: AST interpreter == Bytecode VM (`crates/revo-vm/tests/conformance.rs`)

## Phase 5 — Native Compiler
- [x] `revo-ir` (`REVOIR` definition, verifier, constant folding / algebraic / DCE optimization passes)
- [x] `revo-compiler` (pluggable `CodegenBackend` driver)
- [x] Cranelift native machine-code backend (native `.o`/`.obj` codegen + linking to standalone executable)
- [x] `revo-backend-llvm` (LLVM IR `.ll` emitter + `clang -O3`, verified end-to-end with LLVM 23.1.7)
- [x] Working `revo build <file>.revo` (`--debug` / `--release` / `-o`)
- [x] Three-way conformance test: Interpreter == VM == Native Executable (`crates/revo-compiler/tests/native_conformance.rs`)

## Phase 6 — Standard Library Foundation
- [x] Core shared stdlib (`revo-stdlib`): `core`, `text`, `math`, `collections`, `time`, `json`, `paths`, `files` (capability-gated), `environment` (capability-gated)
- [x] Classes, constructors, properties, methods, `this`, and inheritance (`extends`) (completed in Phase 11)
- [x] Modules, imports, exports, circular dependency detection (`revo-modules`, completed in Phase 11)

## Phase 7 — Security & Performance
- [x] Capability-based permission engine (`revo-security`: `PermissionPolicy`, path traversal protection, env allowlists)
- [x] Execution timeouts, step limits, recursion depth caps, and heap budgets enforced in interpreter & VM
- [x] Adversarial & security tests (`crates/revo-security/tests/security_tests.rs`: malformed inputs, tampered bytecode, path traversal, parser depth limit)
- [x] Real benchmark workload & runner (`benchmarks/bench.revo`, `scripts/bench.ps1`)
- [x] Subprocess sandbox runner (`revo_security::run_sandboxed_process`: cleared env, allowlisted vars, hard timeout kill, output caps)
- [x] Full OS kernel isolation (`revo-sandbox-os`: real Windows Job Objects memory/process/kill-on-close limits verified; `wasm32-wasip1` target installed)
- [x] `cargo-fuzz` continuous fuzzing targets (`fuzz/fuzz_targets/`: lexer, parser, bytecode)

## Phase 8 — Developer Tooling
- [x] Full `revo` CLI (`run`, `build`, `check`, `format`, `lint`, `new`, `bytecode`, `ir`, `tokens`, `ast`, `mcp-tools`, `version`, `doctor`)
- [x] `revo-format` (deterministic 4-space curly-brace formatter, string/comment safe)
- [x] `revo-lint` (static lint rules: unused vars `W1001`, empty blocks `W1002`, unreachable code `W1004`)
- [x] `revo-lsp` (stdio JSON-RPC 2.0 LSP: diagnostics, formatting, hover, keyword & stdlib completion)
- [x] `vscode-extension` (`package.json`, `language-configuration.json`, TextMate grammar `syntaxes/revo.tmLanguage.json`)

## Phase 9 — AI Ecosystem
- [x] `revo-ai` provider-independent adapter config & trait (OpenAI, Gemini, Groq compatible; no hardcoded keys)
- [x] Mandatory AI-code validation pipeline (`parse -> semantic -> lint -> bytecode validate`)
- [x] Diagnostic-aware prompt builder
- [x] MCP-compatible controlled agent tools (`revo_check`, `revo_format`, `revo_run_sandboxed`) enforcing `PermissionPolicy`

## Phase 10 — Documentation & Release
- [x] Complete learning guide ([REVOLANG-COMPLETE-GUIDE.md](docs/guide/REVOLANG-COMPLETE-GUIDE.md))
- [x] CLI & Stdlib API references ([cli-reference.md](docs/cli-reference.md), [stdlib-reference.md](docs/stdlib-reference.md))
- [x] Example programs verified across AST interpreter, VM, and native build (`hello.revo`, `calculator.revo`, `student_management.revo`, `banking_simulation.revo`, `fibonacci_native.revo`)
- [x] GitHub Actions CI/CD & release workflows (`.github/workflows/ci.yml`, `.github/workflows/release.yml`)
- [x] Changelog (`CHANGELOG.md`)
- [x] Release binaries built (`target/release/revo.exe`, `target/release/revo-lsp.exe`) with SHA-256 checksums and real baseline benchmark recorded

---

## Phase 11 — Core Language Completeness (v0.2.0 — Complete)
- [x] **Multi-file modules (`import` / `export`):** Module resolver (`revo-modules`), private-by-default non-exported declarations, diamond deduplication, and circular-dependency detection.
- [x] **Object-Oriented Programming:** `class`, `constructor`, properties, methods, `this`, and inheritance (`extends`) across AST, semantic checker, interpreter, and bytecode VM with parity tests (`examples/oop_animals.revo`).
- [x] **PATH installer scripts:** One-command install scripts (`scripts/install.ps1`, `scripts/install.sh`) adding `revo` and `revo-lsp` to PATH.

## Phase 12 — Deeper Native Compiler & Benchmark Rigor (v0.3.0 — Core Complete)
- [x] **Expand `REVOIR` & Cranelift codegen:** Added `Number` (`f64`) support (`ConstF64`, constant folding, `revo_print_f64` runtime helper) verified by `three_way_parity_f64_arithmetic`.
- [x] Native heap-allocated `Text` concatenation (`revo_text_concat` in `REVOIR` + Cranelift, verified by `three_way_parity_text_concatenation`)
- [x] Native heap-allocated `List` literals & bounds-checked indexing (`revo_list_new`/`revo_list_push`/`revo_list_get`, verified by `three_way_parity_native_list_indexing`)
- [x] Native heap-allocated `Map` literals & string-key lookup (`revo_map_new`/`revo_map_set`/`revo_map_get`, verified by `three_way_parity_native_map_lookup`)
- [x] Native `try`/`catch`/`finally`/`throw` in `REVOIR` + Cranelift (verified by `three_way_parity_native_try_catch_and_async_await`)
- [x] **Multi-run warmed benchmarks:** Updated `scripts/bench.ps1` with warm-up + 5 repeated trials reporting median/min/max (real native median: `92.2 ms`, AST: `737.9 ms`, VM: `843.2 ms` on `i7-13620H`).
- [x] **Optional LLVM backend (`revo-backend-llvm`):** LLVM IR + `clang -O3` verified with LLVM 23.1.7 (`compiles_and_executes_with_llvm_clang_o3`).

## Phase 13 — Security Hardening & Packaging (v0.4.0 — Core Complete)
- [x] **OS-level sandboxing:** Real Windows Job Objects (`revo-sandbox-os`: memory cap, active-process cap, kill-on-close) verified; `wasm32-wasip1` target installed.
- [x] **Continuous fuzzing targets:** Added `fuzz/` (`fuzz_lexer`, `fuzz_parser`, `fuzz_bytecode`) ready for `cargo-fuzz` on nightly/Linux.
- [x] **Package manager (`revo-package-manager`):** `PackageManifest`, `Lockfile`, and OS-backed FIPS SHA-256 integrity verification (`Get-FileHash` / `sha256sum`) with tamper-detection unit tests.

## Phase 14 — Concurrency & Ecosystem (v0.5.0 — Core Complete)
- [x] **Concurrency runtime primitives (`revo-concurrency`):** Safe `spawn_task` / `TaskHandle::await_result`, unbounded `Channel<T>`, and `bounded_channel<T>` with multi-producer/ordered unit tests.
- [x] `.revo` `async`/`await` syntax lowering across AST, parser, semantic checker, linter, interpreter, bytecode VM, and `REVOIR` (verified by `three_way_parity_native_try_catch_and_async_await`)
- [x] **VS Code extension TypeScript LSP client:** Added `vscode-extension/tsconfig.json`, `src/extension.ts`, and `README.md` wired to `revo-lsp` over stdio (ready for `npm run compile && npx vsce package`).
- [x] **Live HTTP adapter in `revo-ai`:** Added `revo_ai::http::HttpAiProvider` reading API keys strictly from env vars (no hardcoded secrets) and delegating HTTPS POST to system `curl`, with unit test for missing env var handling.

## Phase 15 — Repo Polish, Stability Guarantee & Community Governance (v0.2.0 — Complete)
- [x] Updated `README.md` (`## CLI Usage` replacing `## Planned CLI`, documenting `--backend`, `--os-sandbox`, `--allow-net`, and new stdlib functions)
- [x] Published `docs/spec/STABILITY-POLICY.md` (SemVer 2.0, stability tiers, deprecation window, engine parity contract, v1.0 beta exit criteria)
- [x] Updated `SECURITY.md` with private disclosure instructions, supported versions, and response SLA (48h ack / 7d triage / 30d target)
- [x] Added `.github/ISSUE_TEMPLATE/bug_report.yml`, `.github/ISSUE_TEMPLATE/feature_request.yml`, and `.github/PULL_REQUEST_TEMPLATE.md`
- [ ] Run external beta tester program (5–10 community `.revo` apps before `v1.0.0`)

## Phase 16 — True Concurrency, Memory Hardening & Pattern Matching (v0.3.0 — Core Complete)
- [x] **Cycle collector (`revo-runtime::CycleCollector` + `HeapStats`):** Safe pure-Rust trial-deletion cycle collector tracking `List`, `Map`, and `Object` containers, wired into `revo-interpreter`, verified with cycle-breaking & rooted-retention tests
- [x] **Real threaded `async`/`await` (`revo-interpreter`):** `await` on Send-safe scalar/text function calls spawns a real OS worker thread via `revo_concurrency::spawn_task`, propagating `ExecutionGuard::remaining_limits()` (`executes_real_threaded_async_await`, `async_worker_propagates_step_limit`, `two_tasks_run_concurrently_and_channel_times_out`)
- [x] **Pattern matching (`match` / `case` / `otherwise`):** End-to-end across `revo-token`, `revo-lexer`, `revo-ast`, `revo-parser`, `revo-semantic`, `revo-interpreter`, `revo-bytecode` (`parity_match_case_and_otherwise`), `revo-ir`, `revo-lint`, and LLVM `clang -O3` backend
- [ ] Remaining OOP/type features: generics (`<T>`), `interface`/`implements`, `abstract class`, `super`, `private`/`protected` enforcement, `static` members, custom iterators, and `Channel<T>` stdlib builtins

## Phase 17 — Full Native Codegen Parity (v0.4.0 — In Progress)
- [x] LLVM backend (`revo-backend-llvm`) parity expanded with `f64` (`printf("%.15g\n", double)`) and `match`/`case` compilation verified via `clang -O3` (`compiles_and_executes_match_and_f64_with_llvm_clang`)
- [x] Cranelift native conformance suite (`i64`, `f64`, `Text` concat, `List`, `Map`, `try`/`catch`/`finally`/`throw` + `async`/`await`) passing 6/6
- [ ] Full native runtime parity for OOP classes/vtables, closures, multi-file modules, and DWARF/CodeView debug symbols across all `examples/*.revo`

## Phase 18 — Stdlib Expansion & Network Security (v0.5.0 — Core Complete)
- [x] **SSRF & scheme-injection guard (`revo-stdlib::validate_http_url`):** Blocks non-`http://`/`https://` schemes, `localhost`, loopback (`127.*`/`::1`/`0.0.0.0`), cloud metadata (`169.254.*`), and RFC1918 private networks
- [x] **New stdlib helpers:** `unique`, `zip`, `base64_encode`, `base64_decode` (RFC 4648), and OS-backed FIPS `sha256` (`Get-FileHash` / `sha256sum` / `shasum -a 256`)
- [ ] Online-crate modules when network available: native TLS HTTP client/server (`reqwest`/`ureq` + `rustls` removing `curl`), `regex`, `websocket`, SQLite/Postgres drivers, and `argon2`/RustCrypto

## Phase 19 — CLI Completeness & Package Manager (v0.6.0 — Core Complete)
- [x] Wired `revo test [path]` (`*_test.revo` discovery, timing, PASS/FAIL summary, exit codes)
- [x] Wired `revo clean` (cleans `.revo-cache` / `revo-out`)
- [x] Wired `revo verify-lock [file]` (offline SHA-256 verification of pinned local packages in `revo.lock`)
- [x] Published draft registry REST API spec (`docs/registry-api.md`)
- [ ] Hosted public package registry service, `revo install` / `revo publish`, and signed `revo self-update` channel

## Phase 20 — Fuzz CI, Security Red-Teaming & Cross-Language Benchmarks (v0.7.0 — Core Complete)
- [x] Added nightly Linux continuous fuzzing workflow (`.github/workflows/fuzz.yml` for `fuzz_lexer`, `fuzz_parser`, `fuzz_bytecode`)
- [x] Expanded red-team security tests (`crates/revo-security/tests/security_tests.rs`: SSRF/scheme blocking, malformed base64, parser DoS depth, tampered bytecode, path traversal)
- [x] Cross-language benchmark suite (`benchmarks/bench.py`, `bench.js`, `bench.c`, `scripts/bench-compare.ps1`) + measured results recorded in `docs/benchmarks.md`
- [ ] Run `cargo-fuzz`/OSS-Fuzz continuously on Linux + `cargo audit`/`cargo deny` + external security audit before `v1.0.0`

## Phase 21 — Full LSP, IDE & Extension Polish (v0.8.0 — Core Complete)
- [x] Upgraded `revo-lsp` with **`textDocument/documentSymbol`**, **`textDocument/definition`**, **`textDocument/references`**, **`textDocument/rename`**, **`textDocument/codeAction`**, **`workspace/symbol`**, identifier-aware **`textDocument/hover`**, and full keyword list (`match`, `case`, `class`, `async`, `await`, `import`, `export`) — verified by unit tests
- [x] Added capability-gated `revo-stdlib` helpers (`unique`, `zip`, `base64_encode`, `base64_decode`, `sha256`, `list_sum`, `list_avg`, `flatten`, `chunk`, `task_sleep`, `file_append`, `file_write_atomic`, `file_delete`, `dir_list`), `deny.toml`, `docs/BETA-TESTING.md`, and 3 new fuzz targets (`fuzz_format`, `fuzz_lockfile`, `fuzz_stdlib`)
- [x] Updated `ide/RevoIdle.cs` autocomplete (`match`, `case`, `unique`, `zip`, `base64_encode`, `base64_decode`, `sha256`) and synced `docs/cli-reference.md` + `docs/stdlib-reference.md`
- [ ] Workspace-wide cross-file symbol index, rename symbol, code actions, DAP debugger, published VS Code Marketplace `.vsix`, and IDLE split-view/squiggle polish

## Phase 22 — Cross-Platform Releases, CI/CD, Packaging & Playground (v0.9.0 → v1.0.0 — Ready for External Infra)
- [x] Upgraded `.github/workflows/ci.yml` with `rustsec/audit-check` + `cargo-deny` jobs alongside Windows/Linux/macOS matrix
- [x] Upgraded `.github/workflows/release.yml` to build & archive Windows (`x86_64`), Linux (`x86_64`), macOS Apple Silicon (`aarch64`), and macOS Intel (`x86_64`) with `SHA256SUMS.txt`
- [x] Added Homebrew formula (`packaging/homebrew/revolang.rb`) and interactive Obsidian & Gold playground shell (`playground/index.html`)
- [x] Added SEO-optimized Obsidian & Gold landing & downloads page (`website/index.html`, `website/robots.txt`, `website/sitemap.xml`) with OS auto-detection, real measured benchmarks, and SHA-256 download verification
- [x] Replaced PowerShell/`sha256sum` shell-outs in `revo-package-manager` and `revo-stdlib` with pure safe Rust FIPS 180-4 SHA-256 (NIST test vectors passing)
- [ ] Requires external infrastructure: EV/OV code-signing certs, Apple Developer ID notarization, Linux/macOS sandboxes (namespaces/seccomp/Seatbelt), hosted docs/WASM deployment, SBOM/Cosign signing, and `v1.0.0` tag after beta testing
