<p align="center">
  <img src="docs/assets/revo-logo.png" alt="REVOLANG Logo" width="96" height="96" />
</p>

<h1 align="center">REVOLANG</h1>

<p align="center">
  <strong>Code in English. Think in Logic.</strong><br />
  An independent, open-source, English-first programming language built in Rust.
</p>

<p align="center">
  <a href="https://revolang.srdigitaltelugu.in/"><img src="https://img.shields.io/badge/website-revolang.srdigitaltelugu.in-d4af37.svg" alt="Website" /></a>
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-d4af37.svg" alt="License" /></a>
  <a href="https://github.com/techabbayi/revolang/releases"><img src="https://img.shields.io/badge/release-v0.1.0--beta-blue.svg" alt="Release" /></a>
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/built%20with-Rust-orange.svg" alt="Built with Rust" /></a>
</p>

<p align="center">
  <a href="https://revolang.srdigitaltelugu.in/">Website</a> ·
  <a href="https://revolang.srdigitaltelugu.in/download">Download</a> ·
  <a href="https://revolang.srdigitaltelugu.in/guide">Learning Guide</a> ·
  <a href="docs/REVOLANG-OVERVIEW-AND-LEARNING-GUIDE.md">Full Handbook</a> ·
  <a href="ROADMAP.md">Roadmap</a>
</p>

---

REVOLANG (`.revo`) combines Python-inspired readability, standardized English keywords, Java-style `{ }` block delimiters, and whitespace-independent parsing with a **26-crate Rust compiler workspace** (25 crates strictly `unsafe_code = "forbid"`).

It is **not** a Python wrapper or transpiler. One shared frontend powers:
- **Interactive REPL** (`revo`)
- **AST Interpreter** (`revo run`)
- **Bytecode Virtual Machine** (`revo run --engine vm`)
- **Native Compilers** — **Cranelift** & **LLVM `-O3`** (`revo build`)
- **REVOLANG IDLE** — Custom Obsidian & Gold desktop IDE

![REVOLANG IDLE Desktop IDE](docs/assets/revo-idle-editor.png)

## Quick Example

```text
remember language as "REVOLANG"
remember age as 19

if age is at least 18 {
    show "Welcome to " plus language
} otherwise {
    show "Access denied"
}

match age {
    case 19 { show "Builder tier unlocked" }
    otherwise { show "Standard tier" }
}

create a function called fib with n : Integer returns Integer {
    if n is at most 1 { return n }
    return (fib using n minus 1) plus (fib using n minus 2)
}

show fib using 10
```

Single-line formatting is equally valid:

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
    +----------------------+----------------------+
    |                      |                      |
    v                      v                      v
AST Interpreter       Bytecode VM      Native Compiler (Cranelift / LLVM)
    |                      |                      |
    +----------------------+----------------------+
                           |
                           v
           REVO Runtime, CycleCollector & Stdlib
```

## Measured Cross-Language Benchmarks

Workload: recursive `fib(24)` + loop `sum(1..10000)` · Intel Core i7-13620H · Windows 11 · Warm-up: 1 · Runs: 5 (end-to-end median including process startup):

| Runtime | Median (ms) | Min (ms) | Max (ms) |
|---|---:|---:|---:|
| C (`gcc -O3`) | **63.39** | 62.55 | 67.82 |
| **REVOLANG Native (Cranelift)** | **80.64** | 68.52 | 125.38 |
| **REVOLANG Native (LLVM `-O3`)** | **87.84** | 82.76 | 92.51 |
| Node.js (V8) | 264.89 | 234.73 | 276.59 |
| Python 3.x | 505.45 | 462.08 | 598.24 |
| REVOLANG AST Interpreter | 825.71 | 775.06 | 876.41 |
| REVOLANG Bytecode VM | 1139.86 | 1128.31 | 1193.62 |

See [docs/benchmarks.md](docs/benchmarks.md) for methodology.

## Installation & CLI

Download the installer or release archive for your system at **[revolang.srdigitaltelugu.in/download](https://revolang.srdigitaltelugu.in/download)**:

- **Windows x64:** Branded Setup Wizard (`REVOLANG-Setup-0.1.0.exe` — includes `revo`, `revo-lsp`, **REVOLANG IDLE**, automatic `PATH`, `.revo` file type, Right-Click → New → REVOLANG File, and VS Code extension)
- **Linux (`x86_64` / `ARM64`):** Release `.tar.gz` or `scripts/install.sh`
- **macOS (Apple Silicon / Intel):** Homebrew (`brew install techabbayi/tap/revolang`) or release `.tar.gz`

```text
revo                                  # Interactive REPL
revo program.revo                     # Run a .revo file directly
revo -c 'show "Hello, REVOLANG!"'     # Execute an inline snippet

revo run program.revo [--engine ast|vm] [--os-sandbox] [--allow-fs-read] [--allow-fs-write] [--allow-env] [--allow-net]
revo build program.revo [--backend cranelift|llvm] [--release | --debug] [-o out.exe]
revo check program.revo               # Parse & type-check
revo test [path]                      # Run *_test.revo suite
revo format program.revo [--check|--write]
revo lint program.revo                # Static lint warnings
revo verify-lock [revo.lock]          # Pure-Rust FIPS 180-4 SHA-256 verification
revo clean                            # Remove local cache/build dirs
revo new my-project                   # Scaffold starter project
revo doctor                           # Environment health check
revo version                          # Display version
```

## Security & Highlights

- **Deny-by-default capabilities:** `fs.read`, `fs.write`, `env.read`, and `net.connect` are denied unless explicitly granted.
- **Built-in SSRF guard:** `http_get` blocks non-HTTP(S) schemes, loopback, cloud metadata (`169.254.*`), and private RFC1918 networks.
- **OS-level sandbox:** `--os-sandbox` isolates untrusted scripts inside Windows Job Objects (`revo-sandbox-os`).
- **Cycle-safe memory & threaded `await`:** Pure-Rust `CycleCollector` + resource limits propagated into worker threads.
- **Zero-subprocess SHA-256:** Pure safe Rust FIPS 180-4 verified against NIST test vectors.
- **Zero AI runtime dependency:** Runs 100% offline; optional `revo-ai` MCP tools strictly validate generated code before execution.

## Documentation

- [Official Website](https://revolang.srdigitaltelugu.in/) · [Online Learning Guide](https://revolang.srdigitaltelugu.in/guide) · [Downloads](https://revolang.srdigitaltelugu.in/download)
- [Complete Programming Overview & Learning Guide](docs/REVOLANG-OVERVIEW-AND-LEARNING-GUIDE.md)
- [Language Specification v1.0-RC](docs/spec/SPECIFICATION-v1.0-RC.md) & [Formal EBNF Grammar](docs/spec/grammar.ebnf)
- [CLI Reference](docs/cli-reference.md) · [Stdlib Reference](docs/stdlib-reference.md) · [Benchmarks](docs/benchmarks.md)
- [Stability Policy](docs/spec/STABILITY-POLICY.md) · [Roadmap](ROADMAP.md) · [Changelog](CHANGELOG.md)
- [Contributing](CONTRIBUTING.md) · [Code of Conduct](CODE_OF_CONDUCT.md) · [Governance](GOVERNANCE.md) · [Security Policy](SECURITY.md) · [Support](SUPPORT.md)

## Copyright & License

© 2026 **[techabbayi](https://github.com/techabbayi)**  
**Organization:** Sr Digital Telugu — Telugu Developer Community  
**On behalf of:** [AI Lab School India](https://github.com/AI-LAB-SCHOOL-INDIA)

Dual-licensed under **[MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE)** (see [NOTICE](NOTICE)).
