# REVOLANG Stability & Backwards Compatibility Policy

**Author:** techabbayi (<https://github.com/techabbayi>)  
**Organization:** Sr Digital Telugu — Telugu Developer Community (on behalf of [AI Lab School India](https://github.com/AI-LAB-SCHOOL-INDIA))  
**Copyright:** © 2026 techabbayi | Sr Digital Telugu — AI Lab School India  
**Status:** Pre-1.0 Stabilization Policy (targeting `v1.0.0`)

## 1. Semantic Versioning

REVOLANG follows [Semantic Versioning 2.0.0](https://semver.org/):

- **Pre-1.0 (`0.y.z`):** Minor bumps (`0.y`) may introduce new features or controlled breaking changes documented in `CHANGELOG.md`. Patch bumps (`0.y.z`) contain backwards-compatible bug and security fixes only.
- **Post-1.0 (`1.y.z`):**
  - **MAJOR (`x.0.0`):** Breaking changes to core language syntax, type semantics, or stable stdlib APIs (only through an explicit edition or migration window).
  - **MINOR (`1.y.0`):** Backwards-compatible language, compiler, runtime, and stdlib additions.
  - **PATCH (`1.y.z`):** Backwards-compatible bug fixes, diagnostics improvements, and security patches.

## 2. Stability Tiers

| Tier | Guarantee | Examples |
|---|---|---|
| **Stable** | Backwards-compatible across `1.x` | Variables (`remember`/`define`), control flow, loops, functions, classes, `import`/`export`, `try`/`catch`/`finally`, core stdlib |
| **Experimental** | May change with notice in minor releases | New native IR backends, AI adapter traits, registry protocol drafts |
| **Internal** | No external compatibility guarantee | `revo-ir` internal JSON layout, bytecode opcode numbering across major revisions |

## 3. Deprecation Window

1. Deprecated syntax or stdlib functions emit a clear lint/semantic warning for **at least one minor release** before removal.
2. Removal notes must include a concrete replacement example in `CHANGELOG.md`.
3. Security-critical removals (e.g., unsafe defaults) may be expedited with an explicit security advisory.

## 4. Engine Parity Contract

The AST interpreter, Bytecode VM, Cranelift backend, and LLVM backend share one frontend and language specification. Observable behavior differences on supported constructs are treated as compiler bugs.

## 5. Beta Exit Criteria for `v1.0.0`

- Core grammar frozen with zero unresolved ambiguity.
- Cycle-safe memory model verified under stress tests.
- True parallel `async`/`await` semantics verified.
- Cross-platform CI green across Windows, Linux, and macOS.
- At least 5–10 non-trivial community `.revo` apps validated by beta testers.
