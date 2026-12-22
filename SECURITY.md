# REVOLANG Security Architecture & Policy

Security is a first-class engineering requirement in REVOLANG, not an afterthought.

## 1. Runtime Capability Model

Untrusted or sandboxed `.revo` programs run with **deny-by-default** capabilities. Permissions must be granted explicitly (e.g., via CLI flags or policy manifest):

| Capability | Controls |
|---|---|
| `io.stdin` | Reading from standard input (`ask`) |
| `io.stdout` | Writing to standard output (`show`) |
| `fs.read:<path>` | Read-only filesystem access scoped to path |
| `fs.write:<path>` | Write filesystem access scoped to path |
| `net.connect:<host>` | Outbound network connections |
| `net.listen:<port>` | Inbound network listeners |
| `process.spawn` | Spawning external OS processes |
| `env.read:<var>` | Reading environment variables |

## 2. Resource Limits

Every runtime execution engine (interpreter, VM, and sandboxed runner) enforces configurable limits:

- Maximum execution wall-clock timeout
- Maximum VM instruction/step budget
- Maximum call-stack / recursion depth
- Maximum heap allocation budget (`max_heap_bytes`)

Exceeding any limit aborts execution cleanly with a structured `ResourceLimitError`.

## 3. Sandboxed Execution Boundaries

Language-level permission checks alone cannot contain arbitrary native machine code. REVOLANG separates:

- **Trusted local execution:** Runs natively with user-approved permissions.
- **Untrusted / AI-generated execution:** Must execute inside an OS-isolated or WASI sandbox (Linux namespaces/seccomp/cgroups, Windows Job Objects + restricted tokens, macOS sandbox profiles, or WASI).

## 4. Compiler Hardening

- Zero panics on malformed `.revo` input (parser, semantic analyzer, and bytecode decoder return structured errors).
- Fuzzing (`cargo-fuzz`) required for lexer, parser, AST handling, and bytecode validator.
- Strict recursion depth limit in parser and type checker to prevent stack exhaustion.
- Checked integer arithmetic by default (`OverflowError` instead of silent wraparound).

## 5. Supply-Chain Security (Package Manager)

Planned for `revo-package-manager`:
- Locked dependencies with SHA-256 content hashes.
- Reproducible builds and SBOM generation.
- Package signature verification.

## 6. AI Execution Security

Code produced by any AI adapter (`revo-ai`) MUST pass:
1. Standard lexical and syntactic parsing.
2. Semantic analysis and type checking.
3. Explicit capability policy approval.
4. Isolated execution when not explicitly trusted by the user.

## Reporting a Vulnerability

Do **not** open public GitHub issues for security vulnerabilities.

- **Private disclosure:** Use GitHub Security Advisories (`Security -> Report a vulnerability`) or contact the maintainer (`techabbayi`, https://github.com/techabbayi) at **Sr Digital Telugu — Telugu Developer Community** (on behalf of **AI Lab School India**, https://github.com/AI-LAB-SCHOOL-INDIA) privately with a minimal reproduction `.revo` snippet, REVOLANG version (`revo version`), and OS/architecture.
- **Supported versions:** Security fixes target the latest minor release (`0.x` during pre-1.0 development, and `1.x` after v1.0).
- **Response SLA:**
  - **Acknowledgement:** within 48 hours
  - **Initial triage & severity assessment:** within 7 days
  - **Fix / advisory target:** within 30 days for High/Critical issues (longer for coordinated disclosures when agreed)
