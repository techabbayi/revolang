# REVOLANG Language Specification v0.1

**Status:** Draft for Approval (Phase 0 Deliverable)  
**Source extension:** `.revo`  
**CLI binary:** `revo`  
**Implementation language:** Rust  

---

## 1. Purpose and Scope

REVOLANG is an independent, deterministic, English-first, general-purpose programming language. This specification defines the core lexical structure, syntax, type system, runtime semantics, error model, execution pipeline parity rules, and phased feature boundaries for v0.1 through v1.0.

The formal grammar corresponding to this specification lives in [grammar.ebnf](grammar.ebnf).

### Non-Goals

- REVOLANG is **not** a wrapper around or translator to Python, JavaScript, or any other language.
- REVOLANG does **not** permit arbitrary natural-language variations in core source code. Flexible natural-language translation belongs strictly to the optional `revo-ai` layer.
- REVOLANG does **not** use indentation or colons to delimit blocks.

---

## 2. Lexical Structure

### 2.1 Encoding and Whitespace

- Source files MUST be valid UTF-8.
- Horizontal whitespace (space, tab) and line endings (`\n`, `\r\n`) separate tokens and are otherwise insignificant.
- Indentation MUST NEVER alter parse trees or runtime semantics.
- Statements do not require semicolons. An optional `;` may be used as an explicit statement separator when placing multiple statements on a single line.

### 2.2 Comments

- Single-line comments begin with `#` or `//` and extend to the end of the line.
- Block comments begin with `/*` and end with `*/` (nested block comments are supported so commented-out blocks remain valid).

### 2.3 Identifiers

- Identifiers match `[A-Za-z_][A-Za-z0-9_]*`.
- Identifiers are case-sensitive.
- Identifiers MUST NOT be single-word reserved keywords.

### 2.4 Literals

| Literal Type | Examples | Notes |
|---|---|---|
| Integer | `0`, `42`, `1_000_000` | Signed 64-bit integer (`i64`) |
| Number | `3.14`, `0.5`, `1.2e-4` | IEEE 754 binary64 (`f64`) |
| Text | `"Hello"`, `"Line 1\nLine 2"` | UTF-8 string with escapes (`\\`, `\"`, `\n`, `\r`, `\t`, `\0`, `\u{...}`) |
| Character | `'a'`, `'\n'` | Single Unicode scalar value (`char`) |
| Boolean | `true`, `false` | Boolean truth values |
| Null | `null` | Explicit absence of value |

### 2.5 Standardized English Keywords

Single-word and fixed multi-word keyword sequences are reserved and tokenized deterministically:

- **Declarations:** `remember`, `define`, `as`, `type`, `mutable`
- **Mutations:** `update`, `set`, `to`, `by`, `adding`, `subtracting`, `multiplying`, `dividing`
- **I/O:** `show`, `ask`, `with`, `error`
- **Control flow:** `if`, `otherwise`, `repeat`, `times`, `for`, `each`, `in`, `from`, `while`, `break`, `continue`, `return`, `match`, `case`, `default`
- **Functions:** `create`, `a`, `function`, `called`, `using`, `and`, `returns`, `lambda`
- **OOP:** `class`, `extends`, `implements`, `interface`, `abstract`, `static`, `constructor`, `public`, `private`, `protected`, `new`, `this`, `super`
- **Modules:** `module`, `import`, `export`, `from`
- **Exceptions:** `try`, `catch`, `finally`, `throw`
- **Async/Concurrency:** `async`, `await`, `spawn`, `channel`
- **Operators:** `plus`, `minus`, `multiplied`, `divided`, `remainder`, `of`, `is`, `not`, `equal`, `greater`, `less`, `than`, `at`, `least`, `most`, `or`
- **Literals:** `true`, `false`, `null`

Multi-word operator phrases are normalized by the lexer/parser into single AST operator nodes:

| English Form | Symbolic Form | Meaning |
|---|---|---|
| `plus` | `+` | Addition / Text concatenation |
| `minus` | `-` | Subtraction |
| `multiplied by` | `*` | Multiplication |
| `divided by` | `/` | Division |
| `remainder of` | `%` | Remainder / Modulo |
| `is equal to` | `==` | Equality |
| `is not equal to` | `!=` | Inequality |
| `is greater than` | `>` | Greater than |
| `is less than` | `<` | Less than |
| `is at least` | `>=` | Greater than or equal |
| `is at most` | `<=` | Less than or equal |
| `and` | `&&` | Logical AND (short-circuit) |
| `or` | `\|\|` | Logical OR (short-circuit) |
| `not` | `!` | Logical NOT |

> Note: In `remainder of a and b` or infix `a remainder of b`, the v0.1 canonical infix form is `a remainder of b` (matching `a plus b`, `a minus b`, `a multiplied by b`, `a divided by b`).

---

## 3. Type System and Semantics

REVOLANG is **statically typed with local type inference**. Programs without explicit type annotations infer types during semantic analysis; variables declared with explicit types (e.g., `remember age as Integer = 19` or `remember age as 19 : Integer`) are checked strictly at compile time.

### 3.1 Core Types

| Type Name | Representation | Semantics |
|---|---|---|
| `Integer` | `i64` | Checked arithmetic; overflow raises a runtime `OverflowError` (never wraps silently). |
| `Number` | `f64` | IEEE 754 floating point; division by zero raises `DivisionByZeroError`. |
| `Decimal` | Planned (v0.4) | Exact base-10 fixed-precision decimal for financial calculations. |
| `Text` | UTF-8 string | Immutable sequence of Unicode scalar values. |
| `Character` | `char` | Single Unicode scalar value. |
| `Boolean` | `bool` | Strictly `true` or `false`. No truthy/falsy implicit coercion in conditions. |
| `Null` | unit | Only valid for nullable types `T?` (or `Any` during gradual/dynamic checking). |
| `List<T>` | Dynamic array | Mutable ordered sequence. |
| `Array<T, N>` | Fixed-size array | Bounds-checked fixed-capacity sequence. |
| `Map<K, V>` | Hash map | Ordered/deterministic key-value mapping. |
| `Set<T>` | Hash set | Unique element collection. |
| `Tuple<...>` | Fixed heterogeneous tuple | Immutable ordered product type. |
| `Object` / Class | Heap-allocated instance | Reference semantics with cycle-collected RC. |
| `Function` | Closure / function pointer | First-class typed callable. |
| `Any` | Tagged dynamic value | Explicit opt-in only; runtime checks enforced on operations. |

### 3.2 Conversions and Equality

- **No silent type conversions** (e.g., `1 plus "2"` is a compile-time type error; use explicit conversion such as `to_text(1) plus "2"`).
- Mixing `Integer` and `Number` in arithmetic requires explicit conversion in strict mode (`to_number(x)`).
- Equality (`is equal to` / `==`) compares values structurally for primitives, texts, tuples, and collections; objects use identity equality unless an equality method is defined.
- Ordering (`<`, `<=`, `>`, `>=`) is valid for `Integer`, `Number`, `Character`, and lexicographically for `Text`.

### 3.3 Operator Precedence (Highest to Lowest)

| Level | Operators | Associativity |
|---|---|---|
| 1 | `(...)`, `[...]`, `.field`, `call(...)` / `call using ...` | Left |
| 2 | Unary `-`, `not` / `!` | Right |
| 3 | `multiplied by` / `*`, `divided by` / `/`, `remainder of` / `%` | Left |
| 4 | `plus` / `+`, `minus` / `-` | Left |
| 5 | `is less than` / `<`, `is at most` / `<=`, `is greater than` / `>`, `is at least` / `>=` | None (non-chaining in v0.1) |
| 6 | `is equal to` / `==`, `is not equal to` / `!=` | Left |
| 7 | `and` / `&&` | Left (short-circuit) |
| 8 | `or` / `\|\|` | Left (short-circuit) |

---

## 4. Statements and Execution Semantics

### 4.1 Variables and Constants

```text
remember name as "Vijay"
remember count as Integer = 0
define maximum_attempts as 5
```

- `remember` declares a mutable variable in the current lexical block.
- `define` declares an immutable constant. Reassigning a constant is a compile-time error.
- Variables MUST be initialized before use.
- Shadowing inside an inner block is permitted; redeclaration in the same block is a compile-time error.

### 4.2 Mutation

```text
update attempts by adding 1
update total by subtracting discount
update score to 100
```

### 4.3 Input and Output

```text
show "Hello World"
ask username with "Enter your name"
```

- `show <expr>` writes the formatted representation of `<expr>` followed by a newline to stdout.
- `ask <ident> with <prompt>` writes `<prompt>` (requiring `io.stdin` capability), reads one line from stdin, strips the trailing newline, and binds it to `<ident>` as `Text`.

### 4.4 Conditionals

```text
if age is at least 18 {
    show "Adult"
}
otherwise if age is at least 13 {
    show "Teenager"
}
otherwise {
    show "Child"
}
```

Condition expressions MUST evaluate to `Boolean`.

### 4.5 Loops

```text
repeat 5 times {
    show "Hello"
}

repeat for each student in students {
    show student
}

repeat from 1 to 10 {
    show "Counting"
}

while attempts is less than 5 {
    update attempts by adding 1
}
```

- `break` exits the innermost enclosing loop.
- `continue` skips to the next iteration of the innermost enclosing loop.
- Using `break` or `continue` outside a loop is a compile-time error.

### 4.6 Functions

```text
create a function called add with first_number and second_number {
    return first_number plus second_number
}

remember result as add using 10 and 20
show result
```

Typed signature syntax:

```text
create a function called add with first_number : Integer and second_number : Integer returns Integer {
    return first_number plus second_number
}
```

- Both `add using 10 and 20` and `add(10, 20)` are valid invocation forms mapping to the same AST `Call` node.
- Closures capture outer variables by shared mutable reference cell (safe under the memory model in ADR-0002).
- Default and named parameters are resolved at semantic analysis time.

### 4.7 Exceptions

```text
try {
    show "Executing"
}
catch error {
    show error.message
}
finally {
    show "Completed"
}
```

- `finally` executes on normal exit, caught exception, uncaught exception, `return`, `break`, and `continue`.
- Runtime errors carry: `kind`, `message`, `source_span`, and `stack_trace`.

### 4.8 Modules

- Each `.revo` file is a module.
- Imports resolve relative to the current module, project root, or package lockfile.
- Circular module initialization is detected and reported as a compile-time error.

---

## 5. Parity Contract (Interpreter / VM / Compiler)

All three execution engines MUST consume the validated AST / `REVOIR` produced by the shared frontend:

1. Observable stdout/stderr output for valid programs MUST match across AST interpreter, bytecode VM, and native compiled binary.
2. Runtime errors MUST preserve the same error kind and fail cleanly (no undefined behavior or silent corruption).
3. Conformance tests under `tests/conformance/` gate every milestone.

---

## 6. Phased Feature Matrix

| Feature Area | Phase | Status |
|---|---|---|
| Core syntax, variables, constants, types | Phase 1–2 | Specified |
| Arithmetic, comparison, logical ops | Phase 1–3 | Specified |
| Conditionals, loops, functions, closures | Phase 1–3 | Specified |
| Collections (List, Map, Set, Tuple) | Phase 3 | Specified |
| Exceptions (`try`/`catch`/`finally`) | Phase 3–4 | Specified |
| Bytecode VM | Phase 4 | Specified |
| Native compilation (`REVOIR` -> Cranelift/LLVM) | Phase 5 | Specified |
| Classes, inheritance, interfaces | Phase 5–6 | Specified |
| Standard library core modules | Phase 6 | Specified |
| Security sandbox & capability enforcement | Phase 7 | Specified |
| LSP, formatter, linter, VS Code ext | Phase 8 | Specified |
| AI-native adapters & MCP integration | Phase 9 | Specified |
| Async/await, concurrency, channels | Phase 9–10 | Planned |
