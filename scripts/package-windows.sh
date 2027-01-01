#!/usr/bin/env bash
set -euo pipefail

# Build Windows release assets (NSIS installer and portable zip) from a prebuilt exe.
#
# Usage:
#   scripts/package-windows.sh --binary <FrpX.exe> --arch <amd64|arm64> \
#     --version <x.y.z> --tag <vx.y.z> --out <dir>

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

BINARY=""
ARCH=""
VERSION=""
TAG=""
OUT=""

usage() {
  cat <<'EOF'
Usage: scripts/package-windows.sh --binary <FrpX.exe> --arch <amd64|arm64> \
  --version <x.y.z> --tag <vx.y.z> --out <dir>
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --binary) BINARY="${2:-}"; shift 2 ;;
    --arch) ARCH="${2:-}"; shift 2 ;;
    --version) VERSION="${2:-}"; shift 2 ;;
    --tag) TAG="${2:-}"; shift 2 ;;
    --out) OUT="${2:-}"; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "Unknown argument: $1" >&2; usage; exit 1 ;;
  esac
done

[[ -f "$BINARY" ]] || { echo "Binary not found: $BINARY" >&2; exit 1; }
[[ -n "$ARCH" && -n "$VERSION" && -n "$OUT" ]] || { usage >&2; exit 1; }
VERSION="${VERSION#v}"
TAG="${TAG:-v$VERSION}"
if [[ ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "Invalid numeric version: $VERSION (expected x.y.z)" >&2
  exit 1
fi

case "$ARCH" in
  amd64|x86_64)
    ARCH="amd64"
    SUFFIX=""
    ;;
  arm64|aarch64)
    ARCH="arm64"
    SUFFIX="-arm64"
    ;;
  *)
    echo "Unsupported architecture: $ARCH (expected amd64 or arm64)" >&2
    exit 1
    ;;
esac

command -v makensis >/dev/null || { echo "makensis (NSIS) is required" >&2; exit 1; }
command -v zip >/dev/null || { echo "zip is required" >&2; exit 1; }

# NSIS resolves relative paths against the script directory, so pass absolute paths.
BINARY="$(readlink -f "$BINARY")"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
ROOT="$(cd "$ROOT" && pwd)"

SETUP_OUT="$OUT/FrpX-$TAG-Windows$SUFFIX-Setup.exe"
makensis -V2 \
  -DVERSION="$VERSION" \
  -DAPP_ARCH="$ARCH" \
  -DBINARY="$BINARY" \
  -DOUTFILE="$SETUP_OUT" \
  -DICON="$ROOT/assets/icon.ico" \
  -DLICENSE_FILE="$ROOT/LICENSE" \
  "$ROOT/packaging/windows/installer.nsi"

PORTABLE_OUT="$OUT/FrpX-$TAG-Windows$SUFFIX-Portable.zip"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
cp "$BINARY" "$WORK/FrpX.exe"
cp "$ROOT/LICENSE" "$WORK/LICENSE"
rm -f "$PORTABLE_OUT"
(cd "$WORK" && zip -q -9 -r "$PORTABLE_OUT" FrpX.exe LICENSE)

echo "Created:"
echo "  $SETUP_OUT"
echo "  $PORTABLE_OUT"
