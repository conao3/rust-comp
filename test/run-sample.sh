#!/usr/bin/env bash
# Run comp with the sample patch to verify the UI.
# Usage:
#   ./test/run-sample.sh              # dev server (hot reload)
#   ./test/run-sample.sh --release    # built binary

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(dirname "$SCRIPT_DIR")"
PATCH="$SCRIPT_DIR/sample.patch"

if [[ "${1:-}" == "--release" ]]; then
  BIN="$REPO_DIR/src-tauri/target/release/comp"
  if [[ ! -x "$BIN" ]]; then
    echo "Binary not found. Run 'make build' first." >&2
    exit 1
  fi
  cat "$PATCH" | "$BIN"
else
  cd "$REPO_DIR"
  COMP_DIFF_PATH="$PATCH" exec pnpm tauri dev
fi
