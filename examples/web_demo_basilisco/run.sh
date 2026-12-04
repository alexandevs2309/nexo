#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
BSK="${BSK:-$ROOT/prototipo/target/debug/bsk}"
if [ ! -x "$BSK" ]; then
  echo "No se encontró binario en $BSK" >&2
  echo "Compila primero (directorio aislado/target del prototipo): cargo build --manifest-path prototipo/Cargo.toml --bin bsk" >&2
  exit 1
fi
cd "$ROOT"
exec "$BSK" run examples/web_demo_basilisco/app.bsk
