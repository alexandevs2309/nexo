#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
TMP="$(mktemp -d)"
# caso 1: importar modulo unico
bash "$ROOT/prototipo/web/bundle_bsk.sh" "$ROOT/prototipo/plantillas/backend-api/app.bsk" "$TMP/app.bsk" >/tmp/bundle.out
grep -q "http\." "$TMP/app.bsk" && { echo FAIL dot; exit 1; }
grep -qE '^[[:space:]]*usar ' "$TMP/app.bsk" && { echo FAIL usar; exit 1; }
cargo run -q --manifest-path "$ROOT/prototipo/Cargo.toml" -p basilisco -- check "$TMP/app.bsk" >/tmp/bundle_check.out
# caso 2: anidado
mkdir -p "$TMP/n"
cat > "$TMP/n/c.bsk" << 'BSK'
publico funcion suma(a, b) { retornar a + b }
BSK
cat > "$TMP/n/b.bsk" << 'BSK'
usar "c.bsk" como c
publico funcion doble(x) { retornar c.suma(x, x) }
BSK
cat > "$TMP/n/a.bsk" << 'BSK'
usar "b.bsk" como b
funcion main() -> entero {
  mostrar(b.doble(21))
  retornar 0
}
BSK
bash "$ROOT/prototipo/web/bundle_bsk.sh" "$TMP/n/a.bsk" "$TMP/n/out.bsk" >/tmp/bundle2.out
out=$(cargo run -q --manifest-path "$ROOT/prototipo/Cargo.toml" -p basilisco -- run "$TMP/n/out.bsk" 2>/dev/null | head -1)
[ "$out" = "42" ] || { echo "FAIL nested: $out"; exit 1; }
echo "SMOKE BUNDLE OK"
