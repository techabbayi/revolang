# REVOLANG — Complete Programming Overview & Learning Guide

![REVOLANG Logo](assets/revo-logo.png)

> **Tagline:** *Code in English. Think in Logic.*  
> **Version:** `v0.1.0` Public Beta / Developer Preview  
> **Author:** [techabbayi](https://github.com/techabbayi)  
> **Organization:** Sr Digital Telugu — Telugu Developer Community (on behalf of [AI Lab School India](https://github.com/AI-LAB-SCHOOL-INDIA))  
> **Copyright:** © 2026 techabbayi | Sr Digital Telugu — AI Lab School India  
> **File Extension:** `.revo` · **CLI:** `revo` · **Desktop IDE:** `REVOLANG IDLE`  
> **License:** MIT OR Apache-2.0

---

## Table of Contents

1. [What Is REVOLANG?](#1-what-is-revolang)
2. [Architecture & Execution Engines](#2-architecture--execution-engines)
3. [Installation Guide](#3-installation-guide)
4. [REVOLANG IDLE (Desktop Application)](#4-revolang-idle-desktop-application)
5. [Complete Learning Guide (with Code Snapshots)](#5-complete-learning-guide-with-code-snapshots)
   - [5.1 Hello World](#51-hello-world)
   - [5.2 Variables, Constants & Data Types](#52-variables-constants--data-types)
   - [5.3 Operators (English & Symbolic)](#53-operators-english--symbolic)
   - [5.4 Conditionals (`if` / `otherwise`)](#54-conditionals-if--otherwise)
   - [5.5 Pattern Matching (`match` / `case`)](#55-pattern-matching-match--case)
   - [5.6 Loops (`repeat`, `for each`, `while`)](#56-loops-repeat-for-each-while)
   - [5.7 Functions, Recursion & Closures](#57-functions-recursion--closures)
   - [5.8 Collections (`List` & `Map`)](#58-collections-list--map)
   - [5.9 Object-Oriented Programming (`class`, `extends`, `this`)](#59-object-oriented-programming-class-extends-this)
   - [5.10 Multi-File Modules (`import` / `export`)](#510-multi-file-modules-import--export)
   - [5.11 Error Handling (`try` / `catch` / `finally` / `throw`)](#511-error-handling-try--catch--finally--throw)
   - [5.12 Async & Concurrent Execution (`async` / `await`)](#512-async--concurrent-execution-async--await)
   - [5.13 Standard Library Quick Reference](#513-standard-library-quick-reference)
6. [Native Compilation & Benchmarks](#6-native-compilation--benchmarks)
7. [Security, Sandboxing & Supply-Chain Integrity](#7-security-sandboxing--supply-chain-integrity)
8. [CLI & Developer Tooling Reference](#8-cli--developer-tooling-reference)
9. [Mini Projects for Students](#9-mini-projects-for-students)
10. [What Makes REVOLANG Different?](#10-what-makes-revolang-different)

---

## 1. What Is REVOLANG?

**REVOLANG** is an independent, English-first, general-purpose programming language engineered from scratch in **Rust** (26 crates, with 25 crates enforcing `unsafe_code = "forbid"`).

It is **not** a Python wrapper and **not** an English-to-Python translator. It owns its complete compiler pipeline:

- Deterministic EBNF grammar & whitespace-independent `{ }` blocks.
- Lexer (`logos`), recursive-descent + Pratt parser, typed AST, semantic analyzer, and type checker.
- Custom Intermediate Representation (`REVOIR`) with constant folding & dead-code elimination.
- **Four execution modes** sharing one frontend: Interactive REPL, AST Interpreter, Bytecode VM, and Native Compilers (**Cranelift** & **LLVM `-O3`**).
- Zero AI dependency at runtime — programs execute fully offline and deterministically.

---

## 2. Architecture & Execution Engines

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
   +----+-------------------------+-------------------------+
   |                              |                         |
   v                              v                         v
AST Interpreter            Bytecode VM          Native Compiler (Cranelift / LLVM)
   |                              |                         |
   +------------------------------+-------------------------+
                                  |
                                  v
                     REVO Runtime, CycleCollector & Stdlib
```

```mermaid
flowchart LR
    Src["source.revo"] --> FE["Shared Frontend (Lexer + Parser + Semantic)"]
    FE --> AST["AST Interpreter (revo run)"]
    FE --> VM["Bytecode VM (revo run --engine vm)"]
    FE --> IR["REVOIR + Optimizer"]
    IR --> CL["Cranelift Native (.exe)"]
    IR --> LLVM["LLVM clang -O3 (.exe)"]
```

---

## 3. Installation Guide

### Windows 10 / 11 (Recommended)
1. Download **`REVOLANG-Setup-0.1.0.exe`** (`6.32 MB`, SHA-256: `E5E525A4D4F897E426AE238D71E6D4471E05AF2D7F6286DCE688C7FF9E784A81`).
2. Run the multi-step Setup Wizard (Welcome → License → Info → Destination → Components → Tasks → Install).
   - If Windows SmartScreen warns (pre-EV code signing), click **More info → Run anyway**.
3. The installer automatically configures:
   - `revo.exe`, `revo-lsp.exe`, and **`revo-idle.exe`** in `%LOCALAPPDATA%\REVOLANG\bin`.
   - User `PATH` so `revo` works in any terminal.
   - `.revo` system file type & **Right-Click → New → REVOLANG File**.
   - Desktop shortcut for **REVOLANG IDLE** and the **VS Code extension**.

### Linux (`x86_64`)
```bash
chmod +x scripts/install.sh
./scripts/install.sh
```
Installs `revo` and `revo-lsp` into `~/.local/bin`.

### macOS (Apple Silicon & Intel)
Homebrew formula ready at `packaging/homebrew/revolang.rb`:
```bash
brew install techabbayi/tap/revolang
```

### Verify Installation
```powershell
revo version
revo doctor
```

---

## 4. REVOLANG IDLE (Desktop Application)

REVOLANG ships with its own lightweight **Obsidian Black & Metallic Gold** desktop IDE — **REVOLANG IDLE** — modeled after Python's IDLE for instant learning and editing.

![REVOLANG IDLE Desktop Editor](assets/revo-idle-editor.png)

> *Note: The screenshot above shows an early preview build of REVOLANG IDLE. The latest `v0.1.0` installer upgrades this with a Windows 11 dark title bar, single clean menu bar, multi-tab editing (`Ctrl+T` / `Ctrl+W`), real-time error line highlighting, autocomplete popup (`Ctrl+Space`), interactive `stdin >` box for `ask`, and an Obsidian & Gold About dialog.*

### Keyboard Shortcuts in REVOLANG IDLE

| Shortcut | Action |
|---|---|
| `F5` | Run current file (AST Interpreter) |
| `F6` | Run on Bytecode VM |
| `F7` | Check syntax & types (`revo check`) |
| `F8` | Lint code (`revo lint`) |
| `F9` | Build standalone native `.exe` |
| `Ctrl+Space` | Autocomplete keywords & stdlib functions |
| `Ctrl+T` / `Ctrl+W` | New tab / Close tab |
| `Ctrl+Shift+F` | Format code (canonical 4-space `{ }` style) |

---

## 5. Complete Learning Guide (with Code Snapshots)

### 5.1 Hello World

```text
# Save as hello.revo and run: revo hello.revo
show "Hello, REVOLANG!"
```

Or run interactively from any terminal:

```powershell
revo -c 'show "Hello, REVOLANG!"'
```

### 5.2 Variables, Constants & Data Types

```text
remember name as "Vijay"           # Text (mutable)
remember age as 19                 # Integer (i64, mutable)
remember score as 92.5             # Number (f64, mutable)
remember active as true            # Boolean (mutable)
remember nothing as null           # Null

define MAX_ATTEMPTS as 5           # Immutable constant

show "Name: " plus name
show "Age: " plus to_text(age)
show "Score: " plus to_text(score)
show "Active: " plus to_text(active)
show "Max: " plus to_text(MAX_ATTEMPTS)
```

> **Type Safety:** REVOLANG never silently converts types (`1 plus "2"` is a compile-time error). Use `to_text()`, `to_integer()`, or `to_number()`.

### 5.3 Operators (English & Symbolic)

| Purpose | English Keyword | Symbolic |
|---|---|---|
| Add / Concat | `plus` | `+` |
| Subtract | `minus` | `-` |
| Multiply | `multiplied by` | `*` |
| Divide | `divided by` | `/` |
| Remainder | `remainder of` | `%` |
| Equal | `is equal to` | `==` |
| Not equal | `is not equal to` | `!=` |
| Greater / Less | `is greater than` / `is less than` | `>` / `<` |
| At least / At most | `is at least` / `is at most` | `>=` / `<=` |
| Logical | `and`, `or`, `not` | `&&`, `\|\|`, `!` |

```text
show 10 plus 5
show 10 multiplied by 3
show 17 remainder of 5
show (10 is greater than 5) and (3 is at most 3)
```

### 5.4 Conditionals (`if` / `otherwise`)

Indentation is **optional** — curly braces `{ }` define every block.

```text
remember marks as 85

if marks is at least 90 {
    show "Grade A+"
}
otherwise if marks is at least 75 {
    show "Grade A"
}
otherwise {
    show "Keep practicing"
}

# Single-line form is equally valid:
if marks is at least 50 { show "Passed" }
```

### 5.5 Pattern Matching (`match` / `case`)

```text
remember role as "student"

match role {
    case "admin" { show "Full access" }
    case "student" { show "Learning workspace unlocked" }
    otherwise { show "Guest access" }
}
```

### 5.6 Loops (`repeat`, `for each`, `while`)

```text
repeat 3 times {
    show "REVOLANG rocks!"
}

remember sum_val as 0
repeat i from 1 to 10 {
    if i remainder of 2 is equal to 0 {
        continue
    }
    update sum_val by adding i
}
show "Odd sum 1..10 = " plus to_text(sum_val)

remember count as 0
while count is less than 3 {
    update count by adding 1
}
show "While ended at: " plus to_text(count)
```

### 5.7 Functions, Recursion & Closures

```text
create a function called add with a and b {
    return a plus b
}

show add using 10 and 20
show add(100, 200)

create a function called fib with n : Integer returns Integer {
    if n is at most 1 {
        return n
    }
    return (fib using n minus 1) plus (fib using n minus 2)
}

show "fib(10) = " plus to_text(fib using 10)
```

### 5.8 Collections (`List` & `Map`)

```text
remember nums as [30, 10, 20, 40]
show "Sorted: " plus to_text(sort(nums))
show "Sum: " plus to_text(list_sum(nums))
show "Avg: " plus to_text(list_avg(nums))
show "Unique: " plus to_text(unique([1, 2, 1, 3]))

remember user as { "name": "Aarav", "role": "student" }
show user["name"]
show json_stringify(user)
```

### 5.9 Object-Oriented Programming (`class`, `extends`, `this`)

```text
class Animal {
    remember name as "Creature"

    create a function called speak {
        show this.name plus " makes a sound"
    }
}

class Dog extends Animal {
    constructor with name {
        update this.name to name
    }

    create a function called speak {
        show this.name plus " barks"
    }
}

remember pet as new Dog("Rex")
pet.speak()
```

### 5.10 Multi-File Modules (`import` / `export`)

`math_lib.revo`:
```text
export create a function called square with x {
    return x multiplied by x
}
```

`main.revo`:
```text
import "math_lib.revo"
show square(6)
```

### 5.11 Error Handling (`try` / `catch` / `finally` / `throw`)

```text
try {
    remember x as 10 divided by 0
    show x
} catch error {
    show "Caught: " plus error.kind plus " - " plus error.message
} finally {
    show "Cleanup always runs"
}
```

### 5.12 Async & Concurrent Execution (`async` / `await`)

Send-safe scalar/text function calls awaited via `await` execute on real OS worker threads with propagated resource limits (`max_steps`, `max_call_depth`, `timeout`, `max_heap_bytes`):

```text
create a function called compute with a and b {
    return (a multiplied by b) plus 2
}

remember answer as await compute(8, 5)
show "Async answer: " plus to_text(answer)
```

### 5.13 Standard Library Quick Reference

| Category | Functions |
|---|---|
| **Core** | `length`, `to_text`, `to_integer`, `to_number`, `type_of` |
| **Text** | `uppercase`, `lowercase`, `trim`, `split`, `join`, `replace`, `starts_with`, `ends_with`, `substring` |
| **Math** | `abs`, `sqrt`, `floor`, `ceil`, `round`, `min`, `max`, `pow`, `sin`, `cos` |
| **Collections** | `push`, `pop`, `keys`, `values`, `contains`, `range`, `reverse`, `sort`, `slice`, `unique`, `zip`, `list_sum`, `list_avg`, `flatten`, `chunk` |
| **Data & Time** | `json_parse`, `json_stringify`, `csv_parse`, `csv_stringify`, `unix_timestamp_ms`, `date_today`, `datetime_now`, `random_int`, `random_number` |
| **Encoding & Crypto** | `base64_encode`, `base64_decode`, `sha256` (pure-Rust FIPS 180-4), `constant_time_eq` |
| **Concurrency** | `task_sleep` |
| **Files & Env** *(capability-gated)* | `path_join`, `path_exists`, `file_read`, `file_write`, `file_append`, `file_write_atomic`, `file_delete`, `dir_list`, `env_get` |
| **HTTP** *(capability-gated + SSRF guard)* | `http_get`, `is_safe_url` |

---

## 6. Native Compilation & Benchmarks

Compile any supported `.revo` file to a standalone native executable:

```powershell
# Pure-Rust Cranelift backend (default)
revo build examples\fibonacci_native.revo --release -o fib.exe

# LLVM clang -O3 backend
revo build examples\fibonacci_native.revo --backend llvm --release -o fib_llvm.exe
```

### Measured Cross-Language Benchmark

**Workload:** recursive `fib(24)` + loop `sum(1..10000)`  
**Hardware:** Intel Core i7-13620H · Windows 11 (`x86_64`) · Warm-up: 1 · Runs: 5 (end-to-end median including process startup):

| Runtime | Median (ms) | Min (ms) | Max (ms) |
|---|---:|---:|---:|
| C (`gcc -O3`) | **63.39** | 62.55 | 67.82 |
| **REVOLANG Native (Cranelift)** | **80.64** | 68.52 | 125.38 |
| **REVOLANG Native (LLVM `-O3`)** | **87.84** | 82.76 | 92.51 |
| Node.js (V8) | 264.89 | 234.73 | 276.59 |
| Python 3.x | 505.45 | 462.08 | 598.24 |
| REVOLANG AST Interpreter | 825.71 | 775.06 | 876.41 |
| REVOLANG Bytecode VM | 1139.86 | 1128.31 | 1193.62 |

---

## 7. Security, Sandboxing & Supply-Chain Integrity

- **Deny-by-default capabilities:** `fs.read`, `fs.write`, `env.read`, and `net.connect` are blocked unless explicitly enabled (`--allow-fs-read`, `--allow-fs-write`, `--allow-env`, `--allow-net`).
- **OS-level sandbox:** `revo run script.revo --os-sandbox` isolates untrusted programs inside Windows Job Objects (memory cap, active-process cap, kill-on-close).
- **SSRF protection:** `http_get` validates URLs and blocks non-HTTP(S) schemes, `localhost`, loopback (`127.*`/`::1`/`0.0.0.0`), cloud metadata (`169.254.*`), and private RFC1918 networks.
- **Resource limits:** Step limits, recursion caps, timeouts, and tracked heap limits (`max_heap_bytes`).
- **Cycle-safe memory:** Pure-Rust `CycleCollector` breaks unreachable reference cycles in `List`, `Map`, and `Object`.
- **Zero-subprocess SHA-256:** `revo-package-manager` and `revo-stdlib` use pure safe Rust FIPS 180-4 SHA-256 verified against NIST test vectors.

---

## 8. CLI & Developer Tooling Reference

```text
revo                                  # Interactive REPL
revo app.revo                         # Run file directly
revo -c 'show "Hi"'                   # Run inline snippet
revo run app.revo [--engine ast|vm] [--os-sandbox] [--allow-fs-read] [--allow-fs-write] [--allow-env] [--allow-net]
revo build app.revo [--backend cranelift|llvm] [--release | --debug] [-o out.exe]
revo check app.revo                   # Syntax + semantic type check
revo test [path]                      # Run *_test.revo test suite
revo format app.revo [--check|--write]
revo lint app.revo                    # Static warnings (W1001, W1002, W1004)
revo verify-lock [revo.lock]          # Verify pinned SHA-256 digests
revo clean                            # Remove cache/build dirs
revo new my-app                       # Scaffold starter project
revo doctor                           # Environment diagnostics
revo version                          # Show version
```

**Language Server (`revo-lsp`):** Supports `didOpen`/`didChange` diagnostics, `formatting`, `completion`, `hover`, `documentSymbol`, `definition`, `references`, `rename`, `codeAction`, and `workspace/symbol`.

---

## 9. Mini Projects for Students

1. **Grade Calculator** — Ask for student name & 5 subject marks, compute average (`list_avg`), print grade using `if`/`otherwise`.
2. **CSV Expense Tracker** — Parse expenses with `csv_parse`, total with `list_sum`, save summary with `file_write_atomic`.
3. **Bank Account OOP Simulation** — Build a `BankAccount` class with `deposit`, `withdraw`, and `try`/`catch` overdraft protection.
4. **Native Fibonacci CLI** — Compile `fib` to a standalone `.exe` with both Cranelift and LLVM `-O3` and compare runtime speed.

---

## 10. What Makes REVOLANG Different?

| Feature | Python | Java / C++ | **REVOLANG** |
|---|---|---|---|
| English-first readable syntax | Partial | No | **Yes** |
| Whitespace-independent `{ }` blocks | No | Yes | **Yes** |
| Built-in Bytecode VM **AND** Native Compiler | No | JVM / Native only | **Both (Cranelift + LLVM)** |
| Deny-by-default capability sandbox | No | No | **Yes** |
| Ships with its own Desktop IDE | IDLE | Separate | **REVOLANG IDLE (Obsidian & Gold)** |
| Zero runtime AI dependency + MCP tools | Manual | Manual | **Built-in** |

---

*© 2026 [techabbayi](https://github.com/techabbayi) · **Sr Digital Telugu** — Telugu Developer Community, on behalf of [AI Lab School India](https://github.com/AI-LAB-SCHOOL-INDIA). Licensed under MIT OR Apache-2.0.*
