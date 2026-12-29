#!/usr/bin/env bash
# Bundler simple para web (BASILISCO): inlina `usar "mod.bsk" como alias` (multi-nivel, simple).
# Uso: bundle_bsk.sh app.bsk salida.bsk
set -euo pipefail
in="$1"; out="$2"
python3 - "$in" "$out" <<'PY'
import sys, os, re

entry, out = sys.argv[1], sys.argv[2]
seen = set()

def resolve(path, stack):
    path = os.path.normpath(path)
    if path in seen:
        return ""
    if path in stack:
        raise SystemExit(f"Ciclo de import: {path}")
    seen.add(path)
    src = open(path).read()
    base = os.path.dirname(path)
    out_parts = []
    def repl(m):
        mod, alias = m.group(1), m.group(2)
        modpath = os.path.normpath(os.path.join(base, mod))
        if not os.path.exists(modpath):
            raise SystemExit(f"No existe modulo: {modpath}")
        out_parts.append(resolve(modpath, stack + [path]))
        return ""  # remove import line
    # remove imports and collect deps
    pattern = re.compile(r'^[ \t]*usar[ \t]+"([^"]+)"[ \t]+como[ \t]+([A-Za-z_][A-Za-z0-9_]*)[ \t]*$', re.MULTILINE)
    # also replace alias. usages for this file
    aliases = [(m.group(1), m.group(2)) for m in pattern.finditer(src)]
    body = pattern.sub(repl, src)
    for _mod, alias in aliases:
        body = body.replace(alias + '.', '')
    # return deps + body
    return "\n".join([p for p in out_parts if p.strip()]) + ("\n" if out_parts else "") + body

bundled = resolve(os.path.abspath(entry), [])
open(out, 'w').write(bundled)
print(f"OK bundle -> {out}")
PY
