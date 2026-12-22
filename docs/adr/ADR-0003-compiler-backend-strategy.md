# ADR-0003: Native Compiler Backend Strategy

- **Status:** Proposed (Pending User Confirmation)
- **Date:** 2026-12-22

## Context

The master specification calls for real native executable compilation with LLVM as the primary backend and Cranelift evaluated separately.

Environment inspection on Windows 11 (2026-12-22) found:
- `rustc` / `cargo`: **Not installed**
- `llvm-config` / `clang`: **Not installed**
- Visual Studio C++ Build Tools (`cl`): **Not installed**

## Options

1. **LLVM (`inkwell`) first:**
   - Pros: Industry-leading optimization passes (inlining, vectorization, LTO).
   - Cons: Requires installing a matching prebuilt LLVM version (hundreds of MB to GB), `llvm-config`, C++ linker, and exact version alignment per OS (Windows/Linux/macOS). Slow CI and fragile local setup.
2. **Cranelift (`cranelift-codegen` + `cranelift-object`) first, LLVM second:**
   - Pros: Pure Rust dependency, zero external LLVM binary dependency, fast compile times, generates real native object files (`.obj`/`.o`) that link to real standalone executables.
   - Cons: Peak optimization throughput slightly behind LLVM `-O3` on numeric-heavy loops.

## Recommendation

Design `revo-compiler` with a **pluggable backend trait** fed by `REVOIR`:
- **Initial native backend (`revo-backend-cranelift`):** Fast, reproducible, zero-C++-dependency native executable generation across Windows, Linux, and macOS.
- **Optimizing release backend (`revo-backend-llvm`):** Added behind a Cargo feature flag (`--features llvm`) once LLVM dev libraries are provisioned locally and in CI.

## Consequences

- Real native executables (`revo build`) ship reliably in Phase 5 without blocking contributors on LLVM setup.
- LLVM optimization passes remain a clean, first-class backend option for `--release` builds.
