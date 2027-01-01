#!/usr/bin/env bash
set -euo pipefail

# Build macOS release assets (dmg, zip, tar.gz) from a prebuilt binary.
#
# Usage:
#   scripts/package-macos.sh --binary <path> --arch <universal|amd64|arm64> \
#     --version <x.y.z> --tag <vx.y.z> --out <dir>
#
# This script must run on macOS because it uses codesign, ditto, hdiutil and lipo.

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

BINARY=""
ARCH="universal"
VERSION=""
TAG=""
OUT=""

usage() {
  cat <<'EOF'
Usage: scripts/package-macos.sh --binary <path> --arch <universal|amd64|arm64> \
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

[[ "$(uname -s)" == "Darwin" ]] || { echo "package-macos.sh must run on macOS" >&2; exit 1; }
[[ -f "$BINARY" ]] || { echo "Binary not found: $BINARY" >&2; exit 1; }
[[ -n "$VERSION" && -n "$OUT" ]] || { usage >&2; exit 1; }
VERSION="${VERSION#v}"
TAG="${TAG:-v$VERSION}"
if [[ ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "Invalid numeric version: $VERSION (expected x.y.z)" >&2
  exit 1
fi

case "$ARCH" in
  universal)
    SUFFIX=""
    ;;
  amd64|x86_64)
    ARCH="amd64"
    SUFFIX="-x86_64"
    ;;
  arm64|aarch64)
    ARCH="arm64"
    SUFFIX="-arm64"
    ;;
  *)
    echo "Unsupported architecture: $ARCH (expected universal, amd64 or arm64)" >&2
    exit 1
    ;;
esac

for tool in codesign ditto hdiutil; do
  command -v "$tool" >/dev/null || { echo "$tool is required on macOS" >&2; exit 1; }
done

if [[ "$ARCH" == "universal" ]]; then
  ARCHS="$(lipo -archs "$BINARY")"
  if [[ "$ARCHS" != *x86_64* || "$ARCHS" != *arm64* ]]; then
    echo "Expected a universal binary containing x86_64 and arm64, got: $ARCHS" >&2
    exit 1
  fi
fi

BINARY="$(cd "$(dirname "$BINARY")" && pwd)/$(basename "$BINARY")"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
ROOT="$(cd "$ROOT" && pwd)"

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

APP="$WORK/app/FrpX.app"
CONTENTS="$APP/Contents"
mkdir -p "$CONTENTS/MacOS" "$CONTENTS/Resources"

cp "$BINARY" "$CONTENTS/MacOS/FrpX"
chmod 0755 "$CONTENTS/MacOS/FrpX"
cp "$ROOT/assets/icon.icns" "$CONTENTS/Resources/AppIcon.icns"
install -m 0644 "$ROOT/LICENSE" "$CONTENTS/Resources/LICENSE"

cat >"$CONTENTS/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleDevelopmentRegion</key>
	<string>en</string>
	<key>CFBundleDisplayName</key>
	<string>FrpX</string>
	<key>CFBundleExecutable</key>
	<string>FrpX</string>
	<key>CFBundleIconFile</key>
	<string>AppIcon</string>
	<key>CFBundleIdentifier</key>
	<string>com.github.ljh-sys.FrpX</string>
	<key>CFBundleInfoDictionaryVersion</key>
	<string>6.0</string>
	<key>CFBundleName</key>
	<string>FrpX</string>
	<key>CFBundlePackageType</key>
	<string>APPL</string>
	<key>CFBundleShortVersionString</key>
	<string>$VERSION</string>
	<key>CFBundleVersion</key>
	<string>$VERSION</string>
	<key>LSMinimumSystemVersion</key>
	<string>11.0</string>
	<key>NSHighResolutionCapable</key>
	<true/>
	<key>NSHumanReadableCopyright</key>
	<string>MIT License</string>
	<key>NSPrincipalClass</key>
	<string>NSApplication</string>
</dict>
</plist>
EOF

# Ad-hoc sign so the bundle launches on Apple Silicon without a developer certificate.
codesign --force --deep --sign - "$APP" >/dev/null

ZIP_OUT="$OUT/FrpX-$TAG-macOS$SUFFIX.zip"
rm -f "$ZIP_OUT"
ditto -c -k --sequesterRsrc --keepParent "$APP" "$ZIP_OUT"

TAR_OUT="$OUT/FrpX-$TAG-macOS$SUFFIX.tar.gz"
COPYFILE_DISABLE=1 tar -C "$WORK/app" -czf "$TAR_OUT" FrpX.app

DMG_STAGE="$WORK/dmg"
mkdir -p "$DMG_STAGE"
cp -R "$APP" "$DMG_STAGE/"
ln -s /Applications "$DMG_STAGE/Applications"
DMG_OUT="$OUT/FrpX-$TAG-macOS$SUFFIX.dmg"
rm -f "$DMG_OUT"
hdiutil create -volname "FrpX" -srcfolder "$DMG_STAGE" -ov -format UDZO "$DMG_OUT" >/dev/null

echo "Created:"
echo "  $DMG_OUT"
echo "  $ZIP_OUT"
echo "  $TAR_OUT"
