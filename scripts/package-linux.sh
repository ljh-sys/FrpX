#!/usr/bin/env bash
set -euo pipefail

# Build Linux release packages (deb, rpm, portable tar.gz) from a prebuilt binary.
#
# Usage:
#   scripts/package-linux.sh --binary <path> --arch <amd64|arm64> \
#     --version <x.y.z> --tag <vx.y.z> --out <release-assets-dir>

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

BINARY=""
ARCH=""
VERSION=""
TAG=""
OUT=""
WEBKIT="4.1"

usage() {
  cat <<'EOF'
Usage: scripts/package-linux.sh --binary <path> --arch <amd64|arm64> \
  --version <x.y.z> --tag <vx.y.z> --out <dir> [--webkit 4.0|4.1]
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --binary) BINARY="${2:-}"; shift 2 ;;
    --arch) ARCH="${2:-}"; shift 2 ;;
    --version) VERSION="${2:-}"; shift 2 ;;
    --tag) TAG="${2:-}"; shift 2 ;;
    --out) OUT="${2:-}"; shift 2 ;;
    --webkit) WEBKIT="${2:-}"; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "Unknown argument: $1" >&2; usage; exit 1 ;;
  esac
done

case "$WEBKIT" in
  4.0) WEBKIT_DEP="libwebkit2gtk-4.0-37"; SUFFIX="-webkit40" ;;
  4.1) WEBKIT_DEP="libwebkit2gtk-4.1-0"; SUFFIX="" ;;
  *) echo "Unsupported WebKitGTK version: $WEBKIT (expected 4.0 or 4.1)" >&2; exit 1 ;;
esac

[[ -f "$BINARY" ]] || { echo "Binary not found: $BINARY" >&2; exit 1; }
[[ -n "$ARCH" && -n "$VERSION" && -n "$OUT" ]] || { usage >&2; exit 1; }

case "$ARCH" in
  amd64|x86_64)
    ARCH="amd64"
    FILE_ARCH="x86_64"
    RPM_ARCH="x86_64"
    ;;
  arm64|aarch64)
    ARCH="arm64"
    FILE_ARCH="arm64"
    RPM_ARCH="aarch64"
    ;;
  *)
    echo "Unsupported architecture: $ARCH (expected amd64 or arm64)" >&2
    exit 1
    ;;
esac

VERSION="${VERSION#v}"
TAG="${TAG:-v$VERSION}"
if [[ ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?(\+[0-9A-Za-z.-]+)?$ ]]; then
  echo "Invalid semantic version: $VERSION (expected x.y.z, optionally with prerelease/build metadata)" >&2
  exit 1
fi
if [[ "$TAG" != "v$VERSION" ]]; then
  echo "Tag '$TAG' does not match version '$VERSION'" >&2
  exit 1
fi
# Debian/RPM versions must not start with "v"; map SemVer prerelease hyphens to tildes.
DEB_VERSION="${VERSION//-/\~}"
RPM_VERSION="${VERSION//-/\~}"

mkdir -p "$OUT"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

stage_common() {
  local stage="$1"
  install -Dm755 "$BINARY" "$stage/usr/bin/frpx"
  install -Dm644 "$ROOT/packaging/linux/frpx.desktop" \
    "$stage/usr/share/applications/frpx.desktop"
  local release_date
  release_date="$(date -u +%F)"
  install -Dm644 "$ROOT/packaging/linux/frpx.metainfo.xml" \
    "$stage/usr/share/metainfo/com.github.ljh-sys.FrpX.metainfo.xml"
  sed -i -E "s|<release version=\"[^\"]*\" date=\"[^\"]*\"/>|<release version=\"$VERSION\" date=\"$release_date\"/>|" \
    "$stage/usr/share/metainfo/com.github.ljh-sys.FrpX.metainfo.xml"
  for icon in "$ROOT"/assets/icons/*x*.png; do
    local size
    size="$(basename "$icon" .png)"
    install -Dm644 "$icon" \
      "$stage/usr/share/icons/hicolor/$size/apps/frpx.png"
  done
  install -Dm644 "$ROOT/LICENSE" "$stage/usr/share/doc/frpx/LICENSE"
}

# ── Debian package ──
DEB_ROOT="$WORK/deb"
stage_common "$DEB_ROOT"
mkdir -p "$DEB_ROOT/DEBIAN"
INSTALLED_SIZE="$(du -sk "$DEB_ROOT/usr" | cut -f1)"
cat >"$DEB_ROOT/DEBIAN/control" <<EOF
Package: frpx
Version: $DEB_VERSION
Section: net
Priority: optional
Architecture: $ARCH
Installed-Size: $INSTALLED_SIZE
Depends: libgtk-3-0 (>= 3.24) | libgtk-3-0t64, $WEBKIT_DEP
Recommends: ca-certificates
Maintainer: ljh-sys <ljh-sys@users.noreply.github.com>
Homepage: https://github.com/ljh-sys/FrpX
Description: Lightweight desktop client for frp
 FrpX is a lightweight desktop GUI client for frp (fast reverse proxy).
 It downloads frpc, edits frpc.toml, starts/stops frpc and shows live logs
 in a single window.
EOF
cp "$ROOT/LICENSE" "$DEB_ROOT/usr/share/doc/frpx/copyright"
chmod 0644 "$DEB_ROOT/usr/share/doc/frpx/copyright"
chmod 0755 "$DEB_ROOT/DEBIAN"
chmod 0644 "$DEB_ROOT/DEBIAN/control"
DEB_OUT="$OUT/FrpX-$TAG-Linux-$FILE_ARCH$SUFFIX.deb"
dpkg-deb --root-owner-group -Zxz --build "$DEB_ROOT" "$DEB_OUT" >/dev/null

# ── RPM package ──
RPM_TOP="$WORK/rpmbuild"
mkdir -p "$RPM_TOP"/{BUILD,RPMS,SOURCES,SPECS,SRPMS}
RPM_ROOT="$WORK/rpmroot"
stage_common "$RPM_ROOT"
cp -a "$RPM_ROOT/." "$RPM_TOP/SOURCES/"
cp "$ROOT/LICENSE" "$RPM_TOP/SOURCES/LICENSE"
cat >"$RPM_TOP/SPECS/frpx.spec" <<EOF
Name:           frpx
Version:        $RPM_VERSION
Release:        1
Summary:        Lightweight desktop client for frp
License:        MIT
URL:            https://github.com/ljh-sys/FrpX
Source0:        LICENSE
AutoReqProv:    yes

%description
FrpX is a lightweight desktop GUI client for frp (fast reverse proxy).
It downloads frpc, edits frpc.toml, starts/stops frpc and shows live logs
in a single window.

%prep

%build

%install
mkdir -p %{buildroot}
cp -a %{_sourcedir}/usr %{buildroot}/
cp -a %{_sourcedir}/LICENSE %{buildroot}/usr/share/doc/frpx/LICENSE

%files
/usr/bin/frpx
/usr/share/applications/frpx.desktop
/usr/share/metainfo/com.github.ljh-sys.FrpX.metainfo.xml
/usr/share/icons/hicolor/*/apps/frpx.png
/usr/share/doc/frpx/LICENSE
EOF
rpmbuild -bb --quiet \
  --define "_topdir $RPM_TOP" \
  --target "$RPM_ARCH" \
  "$RPM_TOP/SPECS/frpx.spec"
RPM_OUT="$OUT/FrpX-$TAG-Linux-$FILE_ARCH$SUFFIX.rpm"
cp "$RPM_TOP/RPMS/$RPM_ARCH/frpx-$RPM_VERSION-1.$RPM_ARCH.rpm" "$RPM_OUT"

# ── Portable tarball ──
TAR_STAGE="$WORK/tar/FrpX"
mkdir -p "$TAR_STAGE"
cp "$BINARY" "$TAR_STAGE/frpx"
chmod 0755 "$TAR_STAGE/frpx"
cp "$ROOT/LICENSE" "$TAR_STAGE/LICENSE"
TAR_OUT="$OUT/FrpX-$TAG-Linux-$FILE_ARCH$SUFFIX.tar.gz"
tar --owner=0 --group=0 --numeric-owner -C "$WORK/tar" -czf "$TAR_OUT" FrpX

echo "Created:"
echo "  $DEB_OUT"
echo "  $RPM_OUT"
echo "  $TAR_OUT"
