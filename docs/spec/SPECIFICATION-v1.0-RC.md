# REVOLANG Language Specification v1.0-RC

**Status:** Release Candidate (frozen core syntax & semantics; pre-`v1.0.0`)  
**Author:** techabbayi (<https://github.com/techabbayi>)  
**Organization:** Sr Digital Telugu — Telugu Developer Community (on behalf of [AI Lab School India](https://github.com/AI-LAB-SCHOOL-INDIA))  
**Copyright:** © 2026 techabbayi | Sr Digital Telugu — AI Lab School India  
**Source extension:** `.revo`  
**CLI binary:** `revo`  
**Implementation language:** Rust (26-crate workspace; 25 crates `unsafe_code = "forbid"`)  

---

This specification promotes [SPECIFICATION-v0.1.md](SPECIFICATION-v0.1.md) to Release Candidate status under the rules in [STABILITY-POLICY.md](STABILITY-POLICY.md).

## Frozen Core Constructs (All 4-Way or Multi-Engine Verified)

| Construct | AST Interpreter | Bytecode VM | Cranelift Native | LLVM `-O3` |
|---|---|---|---|---|
| `remember` / `define` / `update` | Yes | Yes | Yes | Yes |
| `Integer` (`i64`), `Number` (`f64`), `Boolean`, `Text` | Yes | Yes | Yes | Yes (`i64`/`f64`/`bool`/`Text` literal) |
| English & symbolic operators | Yes | Yes | Yes | Yes |
| `if` / `otherwise if` / `otherwise` | Yes | Yes | Yes | Yes |
| `match` / `case` / `otherwise` | Yes | Yes | Yes | Yes |
| `repeat ... times`, `repeat from ... to ...`, `while`, `break`, `continue` | Yes | Yes | Yes | Yes |
| Functions, recursion, `using` & `(...)` calls | Yes | Yes | Yes | Yes |
| `List` & `Map` literals/indexing | Yes | Yes | Yes | Planned |
| `try` / `catch` / `finally` / `throw` | Yes | Yes | Yes | Planned |
| `class`, `constructor`, `this`, `extends` | Yes | Yes | Planned | Planned |
| `import` / `export` multi-file modules | Yes | Yes | Planned | Planned |
| `async` / `await` (threaded `spawn_task` for Send-safe calls) | Yes | Sequential fallback | Sequential lowering | Sequential lowering |
| `CycleCollector` + `HeapStats` | Yes | Planned | N/A (C shim) | N/A |

## Security & Capability Contract

- **Deny by default:** `fs.read`, `fs.write`, `env.read`, and `net.connect` require explicit CLI flags (`--allow-fs-read`, `--allow-fs-write`, `--allow-env`, `--allow-net`).
- **SSRF protection:** `http_get` validates URLs via `revo_stdlib::validate_http_url` blocking non-HTTP(S) schemes, loopback, cloud metadata (`169.254.*`), and RFC1918 private IPs.
- **OS isolation:** `--os-sandbox` executes untrusted programs inside Windows Job Objects (`revo-sandbox-os`).
- **Resource limits:** Step caps, recursion depth caps, wall-clock timeouts, and tracked heap limits are enforced at runtime.

## Compatibility Guarantee

Changes to any frozen construct above require a formal RFC, a deprecation warning for at least one minor release, and an entry in `CHANGELOG.md`.
