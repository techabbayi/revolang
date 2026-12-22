import { spawn, ChildProcessWithoutNullStreams } from "child_process";

let lspProcess: ChildProcessWithoutNullStreams | undefined;

/**
 * Minimal VS Code extension entrypoint that launches `revo-lsp` over stdio JSON-RPC.
 * Wire with `vscode-languageclient` when packaging via `npx vsce package`.
 */
export function activate(context: { subscriptions: Array<{ dispose(): void }> }): void {
  const lspBinary = process.env.REVO_LSP_PATH || "revo-lsp";
  lspProcess = spawn(lspBinary, [], { stdio: ["pipe", "pipe", "pipe"] });

  context.subscriptions.push({
    dispose() {
      if (lspProcess && !lspProcess.killed) {
        lspProcess.kill();
      }
      lspProcess = undefined;
    },
  });
}

export function deactivate(): void {
  if (lspProcess && !lspProcess.killed) {
    lspProcess.kill();
  }
  lspProcess = undefined;
}
