#!/usr/bin/env bash
set -euo pipefail

# Build an AppImage from a prebuilt Linux binary using linuxdeploy and the GTK plugin.
#
# Environment variables:
#   APPIMAGE_TOOLS_DIR  cache directory for linuxdeploy/appimagetool (default: ~/.cache/frpx-appimage)

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

BINARY=""
ARCH=""
VERSION=""
TAG=""
OUT=""

usage() {
  cat <<'EOF'
Usage: scripts/build-appimage.sh --binary <path> --arch <amd64|arm64> \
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
[[ -n "$ARCH" && -n "$OUT" ]] || { usage >&2; exit 1; }
TAG="${TAG:-v${VERSION:-0.0.0}}"

case "$ARCH" in
  amd64|x86_64)
    APPIMAGE_ARCH="x86_64"
    FILE_ARCH="x86_64"
    ;;
  arm64|aarch64)
    APPIMAGE_ARCH="aarch64"
    FILE_ARCH="arm64"
    ;;
  *)
    echo "Unsupported architecture: $ARCH (expected amd64 or arm64)" >&2
    exit 1
    ;;
esac

TOOLS="${APPIMAGE_TOOLS_DIR:-$HOME/.cache/frpx-appimage}"
mkdir -p "$TOOLS"
export PATH="$TOOLS:$PATH"
export APPIMAGE_EXTRACT_AND_RUN=1
export ARCH="$APPIMAGE_ARCH"
# Keep host Wayland/X11 libs out of the bundle, matching common WebKitGTK AppImage practice.
export LINUXDEPLOY_EXCLUDED_LIBRARIES="${LINUXDEPLOY_EXCLUDED_LIBRARIES:-libwayland-*.so*;libXcursor.so*;libxkbcommon.so*}"

download_if_missing() {
  local dest="$1" url="$2"
  if [[ ! -s "$dest" ]]; then
    echo "Downloading $(basename "$dest")..."
    curl -fsSL --retry 3 -o "$dest" "$url"
    chmod +x "$dest"
  fi
}

LINUXDEPLOY="$TOOLS/linuxdeploy-$APPIMAGE_ARCH.AppImage"
APPIMAGETOOL="$TOOLS/appimagetool-$APPIMAGE_ARCH.AppImage"
GTK_PLUGIN="$TOOLS/linuxdeploy-plugin-gtk.sh"

download_if_missing "$LINUXDEPLOY" \
  "https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/linuxdeploy-$APPIMAGE_ARCH.AppImage"
download_if_missing "$APPIMAGETOOL" \
  "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-$APPIMAGE_ARCH.AppImage"
download_if_missing "$GTK_PLUGIN" \
  "https://raw.githubusercontent.com/linuxdeploy/linuxdeploy-plugin-gtk/master/linuxdeploy-plugin-gtk.sh"

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

APPDIR="$WORK/AppDir"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" "$APPDIR/usr/share/icons/hicolor"
cp "$BINARY" "$APPDIR/usr/bin/frpx"
chmod 0755 "$APPDIR/usr/bin/frpx"

ICON="$WORK/frpx.png"
cp "$ROOT/assets/icons/256x256.png" "$ICON"

"$LINUXDEPLOY" --appdir "$APPDIR" \
  --executable "$APPDIR/usr/bin/frpx" \
  --desktop-file "$ROOT/packaging/linux/frpx.desktop" \
  --icon-file "$ICON" \
  --plugin gtk

mkdir -p "$OUT"
APPIMAGE_OUT="$OUT/FrpX-$TAG-Linux-$FILE_ARCH.AppImage"
"$APPIMAGETOOL" --no-appstream "$APPDIR" "$APPIMAGE_OUT"

echo "Created: $APPIMAGE_OUT"
