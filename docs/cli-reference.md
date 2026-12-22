# REVOLANG CLI Reference (`revo`)

| Command | Description |
|---|---|
| `revo` | Launch interactive REPL session. |
| `revo <file.revo>` | Run a `.revo` file directly. |
| `revo -c "<code>"` | Execute an inline REVOLANG snippet. |
| `revo run <file> [--engine ast\|vm] [--os-sandbox] [--debug] [--max-steps N] [--timeout-ms N] [--max-heap-mb N] [--deny-stdin] [--allow-fs-read] [--allow-fs-write] [--allow-env] [--allow-net]` | Parse, type-check, and execute a `.revo` program (optionally under Windows Job Object OS sandbox). |
| `revo build <file> [--backend cranelift\|llvm] [-o <out>] [--release] [--debug]` | Compile a `.revo` program to a standalone native executable via Cranelift or LLVM `clang -O3`. |
| `revo check <file>` | Parse and semantically type-check without executing. |
| `revo test [path] [--engine ast\|vm]` | Discover and run `*_test.revo` test files with pass/fail summary and exit codes. |
| `revo clean` | Remove local `.revo-cache` / `revo-out` directories. |
| `revo verify-lock [file]` | Verify SHA-256 integrity of pinned local packages in `revo.lock`. |
| `revo format <file> [--check \| --write]` | Format `.revo` code using canonical 4-space curly-brace style. |
| `revo lint <file>` | Run static lint checks (`W1001`, `W1002`, `W1004`). |
| `revo new <dir>` | Scaffold a starter project (`revo.toml` + `main.revo`). |
| `revo bytecode <file>` | Compile, validate, and print bytecode module as JSON. |
| `revo ir <file> [--release]` | Lower, verify, optionally optimize, and print `REVOIR` as JSON. |
| `revo tokens <file>` | Dump lexed token stream as JSON. |
| `revo ast <file>` | Dump parsed AST as JSON. |
| `revo mcp-tools` | Print MCP-compatible agent tool definitions as JSON. |
| `revo version` | Display version (`0.1.0`). |
| `revo doctor` | Display OS, architecture, and subsystem readiness. |

## Language Server (`revo-lsp`)

Communicates over stdio JSON-RPC 2.0 (`Content-Length` framed) supporting:
- `textDocument/didOpen`, `textDocument/didChange` → real-time `publishDiagnostics`
- `textDocument/formatting`
- `textDocument/documentSymbol` (functions, classes, methods, constants, variables)
- `textDocument/definition` (jump to declaration)
- `textDocument/references` (find all references in document)
- `textDocument/rename` (rename symbol in document)
- `textDocument/codeAction` (quick-fix formatting action)
- `workspace/symbol` (search symbols across open documents)
- `textDocument/completion` (keywords & stdlib functions)
- `textDocument/hover` (identifier-aware docs)
