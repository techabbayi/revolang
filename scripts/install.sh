#!/usr/bin/env bash
set -euo pipefail

INSTALL_DIR="${HOME}/.local/bin"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RELEASE_DIR="${SCRIPT_DIR}/../target/release"

mkdir -p "${INSTALL_DIR}"

if [[ ! -f "${RELEASE_DIR}/revo" ]]; then
  echo "Building REVOLANG release binaries..."
  cargo build --release -p revo-cli -p revo-lsp
fi

install -m 755 "${RELEASE_DIR}/revo" "${INSTALL_DIR}/revo"
install -m 755 "${RELEASE_DIR}/revo-lsp" "${INSTALL_DIR}/revo-lsp"

echo "Installed revo and revo-lsp to ${INSTALL_DIR}"
echo "Ensure ${INSTALL_DIR} is on your PATH."
