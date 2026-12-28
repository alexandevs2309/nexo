#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
CMD="${1:-}"
ARG="${2:-}"

case "$CMD" in
  nueva)
    [ -n "$ARG" ] || { echo "uso: $0 nueva <carpeta>"; exit 2; }
    cp -r "$ROOT/prototipo/plantillas/web" "$ARG"
    mkdir -p "$ARG/pkg"
    if [ -d "$ROOT/prototipo/web/pkg" ]; then
      cp -r "$ROOT/prototipo/web/pkg/"* "$ARG/pkg/"
    else
      echo "Aviso: falta prototipo/web/pkg. Ejecuta: $0 build-pkg"
    fi
    echo "OK: app creada en $ARG"
    ;;
  servir)
    DIR="${ARG:-.}"
    PORT="${PORT:-8080}"
    echo "Sirviendo $DIR en http://127.0.0.1:$PORT"
    python3 -m http.server "$PORT" --bind 127.0.0.1 --directory "$DIR"
    ;;
  build-pkg)
    cd "$ROOT/prototipo"
    wasm-pack build --target web --out-dir web/pkg -- --features wasm-web
    echo "OK: pkg en prototipo/web/pkg"
    ;;
  smoke)
    node "$ROOT/prototipo/web/smoke-framework.mjs"
    ;;
  *)
    echo "uso:"
    echo "  $0 nueva <carpeta>"
    echo "  $0 servir <carpeta>   (PORT=8080)"
    echo "  $0 build-pkg"
    echo "  $0 smoke"
    exit 2
    ;;
esac
