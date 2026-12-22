# REVOLANG VS Code Extension

Provides `.revo` syntax highlighting (`syntaxes/revo.tmLanguage.json`), comment/bracket configuration (`language-configuration.json`), and `revo-lsp` stdio integration (`src/extension.ts`).

## Packaging

```text
cd vscode-extension
npm install --save-dev typescript @types/node @vscode/vsce
npm run compile
npx vsce package
```
