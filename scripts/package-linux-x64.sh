#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
VERSION="$(grep '^version' prototipo/Cargo.toml | head -1 | sed 's/.*"\(.*\)".*/\1/')"
ARCH="$(uname -m)"
OS="linux"
DIST="dist/basilisco-${VERSION}-${OS}-${ARCH}"
rm -rf "$DIST" "${DIST}.tar.gz"
mkdir -p "$DIST/bin"
(cd prototipo && cargo build --release --bin basilisco)
cp prototipo/target/release/basilisco "$DIST/bin/basilisco"
cp prototipo/target/release/basilisco "$DIST/bin/bsk"
chmod +x "$DIST/bin/basilisco" "$DIST/bin/bsk"
cp scripts/install.sh "$DIST/install.sh"
chmod +x "$DIST/install.sh"
cat > "$DIST/README.txt" <<EOF
BASILISCO ${VERSION} (${OS}-${ARCH})
Instalacion: ./install.sh [PREFIX]
Binarios: bin/basilisco, bin/bsk
EOF
tar -C dist -czf "${DIST}.tar.gz" "$(basename "$DIST")"
sha256sum "${DIST}.tar.gz" > "${DIST}.tar.gz.sha256"
echo "OK: ${DIST}.tar.gz"
echo "SHA256: ${DIST}.tar.gz.sha256"
