#!/usr/bin/env bash
set -euo pipefail
PREFIX="${1:-$HOME/.local}"
BIN="$PREFIX/bin"
mkdir -p "$BIN"
cp -f "$(dirname "$0")/bin/basilisco" "$BIN/basilisco"
cp -f "$(dirname "$0")/bin/bsk" "$BIN/bsk"
chmod +x "$BIN/basilisco" "$BIN/bsk"
echo "BASILISCO instalado en $BIN"
echo "Asegure que $BIN este en PATH."
"$BIN/bsk" --version
