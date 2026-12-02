#!/usr/bin/env bash
set -euo pipefail
TARBALL="${1:?uso: test-install-clean-linux.sh <tarball>}"
WORK="$(mktemp -d /tmp/bsk-clean-XXXXXX)"
PREFIX="$WORK/prefix"
trap 'rm -rf "$WORK"' EXIT
tar -xzf "$TARBALL" -C "$WORK"
DISTDIR="$(find "$WORK" -maxdepth 1 -type d -name 'basilisco-*' | head -1)"
"$DISTDIR/install.sh" "$PREFIX"
export PATH="$PREFIX/bin:/usr/bin:/bin"
if command -v cargo >/dev/null 2>&1; then echo "FAIL: cargo en PATH"; exit 1; fi
if command -v rustc >/dev/null 2>&1; then echo "FAIL: rustc en PATH"; exit 1; fi
bsk --version
basilisco --version
bsk doctor || true
PROJ="$WORK/proj"
bsk init "$PROJ"
if [ -f "$PROJ/hola.bsk" ]; then bsk run "$PROJ/hola.bsk"; else bsk run "$PROJ"; fi
printf 'funcion main() { mostrar 1 }\n' > "$WORK/ok.bsk"
bsk check "$WORK/ok.bsk"
bsk fmt "$WORK/ok.bsk"
printf 'funcion main() { mostrar no_existe }\n' > "$WORK/bad.bsk"
if bsk check "$WORK/bad.bsk"; then echo "FAIL: bad deberia fallar"; exit 1; fi
echo "OK: instalacion limpia Linux verificada"
