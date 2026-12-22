"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.activate = activate;
exports.deactivate = deactivate;

const child_process_1 = require("child_process");
let lspProcess;

function activate(context) {
    const lspBinary = process.env.REVO_LSP_PATH || "revo-lsp";
    try {
        lspProcess = (0, child_process_1.spawn)(lspBinary, [], {
            stdio: ["pipe", "pipe", "pipe"]
        });
        lspProcess.on("error", () => {
            lspProcess = undefined;
        });
    }
    catch (_err) {
        lspProcess = undefined;
    }
    if (context && Array.isArray(context.subscriptions)) {
        context.subscriptions.push({
            dispose() {
                if (lspProcess && !lspProcess.killed) {
                    lspProcess.kill();
                }
                lspProcess = undefined;
            }
        });
    }
}

function deactivate() {
    if (lspProcess && !lspProcess.killed) {
        lspProcess.kill();
    }
    lspProcess = undefined;
}
