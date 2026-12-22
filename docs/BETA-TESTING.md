# REVOLANG Public Beta Testing Checklist (Pre-`v1.0.0`)

Before tagging **`v1.0.0`**, collect feedback from **5–10 external developers** building non-trivial `.revo` applications.

## Target Sample Applications
- [ ] CLI task/notes manager using `files`, `json`, and `match`
- [ ] CSV data analyzer using `csv_parse`, `list_sum`, `list_avg`, `unique`, `zip`
- [ ] Multi-file OOP project using `import`/`export`, `class`, and `extends`
- [ ] Native compiled utility verified with both `--backend cranelift` and `--backend llvm --release`
- [ ] Sandboxed script runner tested under `--os-sandbox` and strict capability flags

## Feedback Criteria
- [ ] Installation succeeded cleanly on a fresh machine (no manual PATH edits)
- [ ] Error diagnostics pointed to the right line/column and were easy to understand
- [ ] No crashes/panics on invalid `.revo` input
- [ ] AST Interpreter, Bytecode VM, and Native builds produced matching output
- [ ] IDLE and VS Code extension (`revo-lsp`) felt responsive
