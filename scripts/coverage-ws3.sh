#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PROTOTIPO="$ROOT/prototipo"
OUT_DIR="${OUT_DIR:-/tmp/opencode/llvmcov}"
TARGET_DIR="${TARGET_DIR:-/tmp/opencode/llvmcov-target}"
LCOV_OUT="${LCOV_OUT:-$OUT_DIR/lcov.info}"

rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR"

# Causa raíz observada: profraws stale/corruptos (0 bytes o header inválido)
# quedan en TARGET_DIR reutilizado entre corridas; limpiar antes evita mezclar
# perfiles viejos con la instrumentación actual.
find "$TARGET_DIR" -type f -name '*.profraw' -delete 2>/dev/null || true

cd "$PROTOTIPO"
CARGO_TARGET_DIR="$TARGET_DIR" cargo llvm-cov --no-report --test http_server_ws3 -- --test-threads=1

# limpiar profraw vacíos generados por procesos interrumpidos en esta corrida
find "$TARGET_DIR" -type f -name '*.profraw' -size 0 -delete 2>/dev/null || true

report() {
  CARGO_TARGET_DIR="$TARGET_DIR" cargo llvm-cov report --lcov --output-path "$LCOV_OUT" 2>"$OUT_DIR/report.err"
}

set +e
report
rc=$?
set -e
if [ $rc -ne 0 ]; then
  bad=$(grep -oE '/[^ ]+\.profraw' "$OUT_DIR/report.err" | head -n1 || true)
  if [ -n "$bad" ] && [ -f "$bad" ]; then
    echo "WARN: excluyendo profraw corrupto: $bad" >&2
    mkdir -p "$OUT_DIR/bad-profraw"
    cp -f "$bad" "$OUT_DIR/bad-profraw/" || true
    ls -lh "$bad" >&2 || true
    rm -f "$bad"
    # Reintento único tras excluir profraw corrupto residual.
    report
  else
    cat "$OUT_DIR/report.err" >&2
    exit $rc
  fi
fi

echo "LCOV: $LCOV_OUT"
