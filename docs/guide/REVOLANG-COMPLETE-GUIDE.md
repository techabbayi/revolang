# REVOLANG — The Complete Programming Guide (v0.1.0)

**Code in English. Think in Logic.**

This guide documents **only features implemented and tested in v0.1.0**. Planned future features (OOP classes, multi-file `import`/`export`, async/concurrency, and LLVM backend) are clearly marked as *Planned*.

---

## 1. What is REVOLANG?

REVOLANG (`.revo`) is an independent, English-first, general-purpose programming language built in Rust. It features:
- Standardized English keywords with Java-style `{ }` block delimiters.
- Whitespace-independent parsing (indentation never determines control flow).
- A shared compiler frontend (`revo-lexer`, `revo-parser`, `revo-semantic`, `revo-types`).
- Three execution modes: **AST Interpreter**, **Bytecode VM**, and **Cranelift Native Compiler**.
- Zero runtime dependency on any AI service.

---

## 2. Building & Installing from Source

Requires Rust (`stable`) and a C linker (`gcc` / `cc` / WinLibs MinGW-W64 on Windows).

```text
cargo build --release -p revo-cli -p revo-lsp
```

The built executables are located at:
- `target/release/revo` (`target\release\revo.exe` on Windows)
- `target/release/revo-lsp` (`target\release\revo-lsp.exe` on Windows)

Verify your environment:

```text
revo doctor
```

---

## 3. Your First REVOLANG Program

Create `hello.revo`:

```text
remember application_name as "REVOLANG"
remember age as 19

show "Welcome to " plus application_name

if age is at least 18 {
    show "Eligible user"
} otherwise {
    show "Minor user"
}
```

Run it with either the AST interpreter or bytecode VM:

```text
revo run hello.revo
revo run --engine vm hello.revo
```

---

## 4. Variables, Constants & Types

```text
remember count as 0
remember price as 49.95
remember title as "REVOLANG"
remember active as true
define max_attempts as 5
```

Explicit type annotations:

```text
remember age : Integer as 19
remember score as Integer = 100
```

- `remember` declares a mutable variable.
- `define` declares an immutable constant (mutation fails at compile time with `E2005`).
- No silent type conversions: `1 plus "2"` is a compile-time error (`E2015`). Use `to_text(1) plus "2"`.

---

## 5. Operators

| Category | English Form | Symbolic Form |
|---|---|---|
| Arithmetic | `plus`, `minus`, `multiplied by`, `divided by`, `remainder of` | `+`, `-`, `*`, `/`, `%` |
| Comparison | `is equal to`, `is not equal to`, `is greater than`, `is less than`, `is at least`, `is at most` | `==`, `!=`, `>`, `<`, `>=`, `<=` |
| Logical | `and`, `or`, `not` | `&&`, `\|\|`, `!` |

`and` and `or` short-circuit at runtime in both the interpreter and bytecode VM.

---

## 6. Conditionals & Loops

Both multi-line and single-line `{ }` blocks are identical:

```text
if age is at least 18 { show "Adult" }
```

Loops:

```text
repeat 3 times {
    show "Hello"
}

repeat i from 1 to 5 {
    if i is equal to 3 {
        continue
    }
    show i
}

repeat for each item in ["a", "b", "c"] {
    show item
}

remember n as 0
while n is less than 3 {
    update n by adding 1
}
```

---

## 7. Functions & Closures

```text
create a function called add with a : Integer and b : Integer returns Integer {
    return a plus b
}

remember result as add using 10 and 20
show result
```

Both `add using 10 and 20` and `add(10, 20)` are supported. Default parameter values (e.g., `with amount = 1`) and recursion are supported.

---

## 8. Collections & Error Handling

```text
remember nums as [1, 2, 3]
remember user as { "name": "Aarav", "score": 92 }

try {
    show 10 divided by 0
} catch err {
    show err.kind plus ": " plus err.message
} finally {
    show "Done"
}
```

---

## 9. Native Compilation (`revo build`)

Compile supported programs (integers, booleans, text literals, arithmetic, comparisons, conditionals, loops, recursion, `show`) into standalone native executables via **REVOIR** and **Cranelift**:

```text
revo build examples/fibonacci_native.revo --release -o fib.exe
./fib.exe
```

Inspect the intermediate representation or bytecode:

```text
revo ir examples/fibonacci_native.revo --release
revo bytecode examples/hello.revo
```

---

## 10. Security & Capability Controls

Filesystem and environment access are **deny-by-default**:

```text
revo run app.revo --deny-stdin --max-steps 50000 --timeout-ms 1000
revo run app.revo --allow-fs-read --allow-env
```

---

## 11. Tooling & AI Integration

- **Formatter:** `revo format file.revo --write` (or `--check`)
- **Linter:** `revo lint file.revo`
- **Project scaffold:** `revo new my-project`
- **LSP server:** `revo-lsp` (paired with `vscode-extension/`)
- **AI/MCP tools:** `revo mcp-tools` exposes `revo_check`, `revo_format`, and `revo_run_sandboxed` enforced by `PermissionPolicy`.

---

## 12. Planned Features (Not Yet Implemented)

- Classes, inheritance, interfaces, abstract classes, and static members.
- Multi-file `import`/`export` module resolver and package manager.
- `async`/`await`, channels, and multi-threaded concurrency.
- Optional LLVM optimizing backend (`revo-backend-llvm`).
- OS-level sandbox isolation (Linux namespaces/seccomp, Windows Job Objects, WASI).
