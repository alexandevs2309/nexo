#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT/prototipo"
wasm-pack build --target web --out-dir web/pkg -- --features wasm-web
mkdir -p "$ROOT/prototipo/plantillas/web/pkg"
cp -r "$ROOT/prototipo/web/pkg/"* "$ROOT/prototipo/plantillas/web/pkg/"
echo "OK: pkg actualizado en prototipo/plantillas/web/pkg"
