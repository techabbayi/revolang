# ADR-0002: Runtime Memory Management Model

- **Status:** Accepted (Phase 0)
- **Date:** 2026-12-22

## Context

REVOLANG programs support heap-allocated objects, closures capturing mutable state, collections (lists, maps, sets), cyclic object graphs, and future concurrent tasks. Rust's compile-time borrow checker protects the *compiler implementation*, not arbitrary user-written `.revo` programs.

## Decision

Evaluate options:
- **Pure Ownership/Borrowing:** Too restrictive for an English-first, beginner-friendly language.
- **Full Tracing GC (Stop-the-World):** Good throughput for large heaps, but complex FFI/safe-point integration and non-deterministic destructors early on.
- **Arena Allocation:** Great for compiler AST/IR, unsuitable as the sole lifetime model for general-purpose objects.
- **Reference Counting + Cycle Collector:** Deterministic reclamation for acyclic data, simple safe Rust implementation, easy heap-budget accounting, and handles cycles safely via periodic mark-sweep / trial-deletion cycle collection.

**Choice:**
1. **Compiler frontend (AST/IR):** Typed arena / slab allocation for low overhead and fast teardown.
2. **REVO Runtime (v0.x):** Managed `GcHandle` / reference-counted values with explicit heap-byte budget tracking and a cycle collector for mutable containers/closures/objects.
3. **Future evaluation (v1.0+):** Benchmark RC+CC against a tracing generational GC under real workloads (`benchmarks/`) before locking long-term runtime internals.

## Implementation Status (Updated Phase 16)

- **`revo-runtime::CycleCollector`:** Implemented as a safe, zero-`unsafe` pure-Rust trial-deletion cycle collector tracking weak handles (`Weak<RefCell<...>>`) to every `List`, `Map`, and `Object` container allocated by `revo-interpreter`.
- **`revo-runtime::HeapStats`:** Exposes `live_containers`, `collected_cycles`, and `peak_containers`.
- **Verification:** `cycle_collector_breaks_unreachable_object_and_map_cycles` and `cycle_collector_breaks_list_self_cycle_while_keeping_rooted_list` confirm unreachable reference cycles are broken and reclaimed while externally rooted containers remain intact.

## Consequences

- Memory limits (`max_heap_bytes`) are strictly enforceable per runtime instance.
- No silent use-after-free or dangling references in `.revo` programs.
- Cyclic `List`, `Map`, and `Object` graphs are safely broken without leaks.
- Atomic RC (`Arc`) / `Send` snapshots isolate concurrent `await` tasks executed via `revo_concurrency::spawn_task`.
