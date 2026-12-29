#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
bash "$ROOT/prototipo/web/bundle_bsk.sh" "$ROOT/prototipo/plantillas/backend-api/app.bsk" /tmp/app_bundle.bsk >/tmp/bundle.out
grep -q "http\." /tmp/app_bundle.bsk && { echo FAIL dot; exit 1; }
grep -q '^usar ' /tmp/app_bundle.bsk && { echo FAIL usar; exit 1; }
cargo run -q --manifest-path "$ROOT/prototipo/Cargo.toml" -p basilisco -- check /tmp/app_bundle.bsk >/tmp/bundle_check.out
echo "SMOKE BUNDLE OK"
