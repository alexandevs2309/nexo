#!/usr/bin/env bash
set -euo pipefail

VERSION="${BASILISCO_VERSION:-v0.8.1}"
PREFIX="${BASILISCO_PREFIX:-$HOME/.local}"
BIN_DIR="$PREFIX/bin"
REPO="alexandevs2309/nexo"
BASE_URL="https://github.com/${REPO}/releases/download/${VERSION}"

uname_s="$(uname -s | tr '[:upper:]' '[:lower:]')"
uname_m="$(uname -m)"

case "$uname_s" in
  linux) os="linux" ;;
  darwin) os="macos" ;;
  *)
    echo "OS no soportado: $uname_s" >&2
    echo "Usa Windows con PowerShell (get-basilisco.ps1) o descarga manual desde GitHub Releases." >&2
    exit 1
    ;;
esac

case "$uname_m" in
  x86_64|amd64) arch="x86_64" ;;
  arm64|aarch64) arch="arm64" ;;
  *)
    echo "Arquitectura no soportada: $uname_m" >&2
    exit 1
    ;;
esac

asset="basilisco-${VERSION#v}-${os}-${arch}.tar.gz"
url="${BASE_URL}/${asset}"
sha_url="${url}.sha256"

tmp="$(mktemp -d)"
cleanup() { rm -rf "$tmp"; }
trap cleanup EXIT

echo "Basilisco ${VERSION} (${os}-${arch})"
echo "Descargando: ${url}"
curl -fL --retry 3 -o "$tmp/$asset" "$url"
curl -fL --retry 3 -o "$tmp/$asset.sha256" "$sha_url"

echo "Verificando SHA256..."
if command -v sha256sum >/dev/null 2>&1; then
  (cd "$tmp" && sha256sum -c "$asset.sha256")
elif command -v shasum >/dev/null 2>&1; then
  expected="$(awk '{print $1}' "$tmp/$asset.sha256")"
  actual="$(shasum -a 256 "$tmp/$asset" | awk '{print $1}')"
  [ "$expected" = "$actual" ] || { echo "SHA256 no coincide" >&2; exit 1; }
  echo "SHA256 OK"
else
  echo "No se encontró sha256sum/shasum; omitiendo verificación." >&2
fi

mkdir -p "$tmp/extract" "$BIN_DIR"
tar -xzf "$tmp/$asset" -C "$tmp/extract"

# find extracted dir
root="$(find "$tmp/extract" -maxdepth 2 -type f \( -name bsk -o -name basilisco \) | head -n1)"
if [ -z "$root" ]; then
  echo "No se encontró binario en el paquete" >&2
  exit 1
fi
src_dir="$(dirname "$root")"

install -m 0755 "$src_dir/bsk" "$BIN_DIR/bsk"
if [ -f "$src_dir/basilisco" ]; then
  install -m 0755 "$src_dir/basilisco" "$BIN_DIR/basilisco"
fi

echo "Instalado en $BIN_DIR"
echo "Asegúrate de que $BIN_DIR esté en PATH."
"$BIN_DIR/bsk" --version || true
