# REVOLANG Cross-Language Benchmarks

Measured live via `scripts/bench-compare.ps1` using equivalent implementations (`benchmarks/bench.revo`, `benchmarks/bench.py`, `benchmarks/bench.js`, `benchmarks/bench.c`).

## Workload
- Recursive `fib(24)` (`46368`)
- Loop summation `1..10000` (`50005000`)

## Environment
- **CPU:** 13th Gen Intel(R) Core(TM) i7-13620H
- **OS:** Windows 11 (`x86_64`)
- **Methodology:** 1 warm-up run + 5 timed end-to-end process runs (includes startup overhead)

## Results

| Runtime | Median (ms) | Min (ms) | Max (ms) |
|---|---:|---:|---:|
| C (`gcc -O3`) | 63.39 | 62.55 | 67.82 |
| REVOLANG Native (Cranelift) | 80.64 | 68.52 | 125.38 |
| REVOLANG Native (LLVM `-O3`) | 87.84 | 82.76 | 92.51 |
| Node.js | 264.89 | 234.73 | 276.59 |
| Python | 505.45 | 462.08 | 598.24 |
| REVOLANG AST | 825.71 | 775.06 | 876.41 |
| REVOLANG VM | 1139.86 | 1128.31 | 1193.62 |

> **Note:** End-to-end timings include OS process startup. Larger compute-bound workloads and memory (peak RSS) measurements should be added before making micro-benchmark throughput claims.
