#!/usr/bin/env bash
# Bundler simple para web (BASILISCO): inlina `usar "mod.bsk" como alias` (1 nivel).
# Uso: bundle_bsk.sh app.bsk salida.bsk
set -euo pipefail
in="$1"; out="$2"
dir="$(cd "$(dirname "$in")" && pwd)"
tmp="$(mktemp)"
cp "$in" "$tmp"
while IFS= read -r line; do
  if [[ "$line" =~ ^[[:space:]]*usar[[:space:]]+\"([^\"]+)\"[[:space:]]+como[[:space:]]+([A-Za-z_][A-Za-z0-9_]*) ]]; then
    mod="${BASH_REMATCH[1]}"; alias="${BASH_REMATCH[2]}"
    modpath="$dir/$mod"
    [ -f "$modpath" ] || { echo "No existe modulo: $modpath" >&2; exit 1; }
    # eliminar la linea de import (por patrón)
    grep -vE "^[[:space:]]*usar[[:space:]]+\"${mod}\"[[:space:]]+como[[:space:]]+${alias}[[:space:]]*$" "$tmp" > "$tmp.2" && mv "$tmp.2" "$tmp"
    # reemplazar alias. por alias_? no: los modulos definen funciones globales; se llama http.fn -> fn
    # solo reemplazar el token alias. (identificador)
    python3 - "$tmp" "$alias" <<'PY'
import sys
path, alias = sys.argv[1], sys.argv[2]
s = open(path).read()
s = s.replace(alias + '.', '')
open(path,'w').write(s)
PY
    # anteponer modulo
    cat "$modpath" <(echo) "$tmp" > "$tmp.2" && mv "$tmp.2" "$tmp"
  fi
done < "$in"
mv "$tmp" "$out"
echo "OK bundle -> $out"
