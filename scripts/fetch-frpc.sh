#!/usr/bin/env bash
# Fetch the latest frpc binary for one or more Rust target triples and stage it
# under src-tauri/binaries/ so it can be embedded into the app at compile time.
#
# Usage: scripts/fetch-frpc.sh [target-triple ...]   (default: host target)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="$ROOT/src-tauri/binaries"
mkdir -p "$OUT"

if [[ $# -eq 0 ]]; then
  set -- "$(rustc -vV | sed -n 's/^host: //p')"
fi

AUTH=()
if [[ -n "${GITHUB_TOKEN:-}" ]]; then AUTH=(-H "Authorization: Bearer $GITHUB_TOKEN"); fi
TAG=""
for attempt in 1 2 3 4 5; do
  TAG="$(curl -fsSL --retry 3 --retry-all-errors "${AUTH[@]}" https://api.github.com/repos/fatedier/frp/releases/latest | python3 -c 'import sys,json;print(json.load(sys.stdin)["tag_name"])' || true)"
  [[ -n "$TAG" ]] && break
  echo "frp latest-tag lookup attempt $attempt failed; retrying..." >&2
  sleep $((attempt * 3))
done
[[ -n "$TAG" ]] || { echo "could not resolve latest frp tag" >&2; exit 1; }
VER="${TAG#v}"
echo "latest frp: $TAG"

for target in "$@"; do
  case "$target" in
    x86_64-unknown-linux-gnu)  os=linux;   arch=amd64; ext=tar.gz ;;
    aarch64-unknown-linux-gnu) os=linux;   arch=arm64; ext=tar.gz ;;
    x86_64-pc-windows-msvc)    os=windows; arch=amd64; ext=zip ;;
    aarch64-pc-windows-msvc)   os=windows; arch=arm64; ext=zip ;;
    x86_64-apple-darwin)       os=darwin;  arch=amd64; ext=tar.gz ;;
    aarch64-apple-darwin)      os=darwin;  arch=arm64; ext=tar.gz ;;
    *) echo "unsupported target: $target" >&2; exit 1 ;;
  esac
  url="https://github.com/fatedier/frp/releases/download/$TAG/frp_${VER}_${os}_${arch}.${ext}"
  tmp="$(mktemp -d)"
  echo "fetch $target <- $url"
  curl -fsSL --retry 5 --retry-all-errors "$url" -o "$tmp/archive.$ext"
  if [[ "$ext" == "tar.gz" ]]; then
    tar -xzf "$tmp/archive.$ext" -C "$tmp"
  elif command -v unzip >/dev/null 2>&1; then
    unzip -q "$tmp/archive.$ext" -d "$tmp"
  else
    python3 -m zipfile -e "$tmp/archive.$ext" "$tmp" 2>/dev/null || python -m zipfile -e "$tmp/archive.$ext" "$tmp"
  fi
  bin="$(find "$tmp" -type f \( -name frpc -o -name frpc.exe \) | head -1)"
  [[ -n "$bin" ]] || { echo "frpc not found in archive" >&2; exit 1; }
  if [[ "$os" == "windows" ]]; then
    cp "$bin" "$OUT/frpc-$target.exe"
  else
    cp "$bin" "$OUT/frpc-$target"
    chmod 0755 "$OUT/frpc-$target"
  fi
  rm -rf "$tmp"
done

printf '%s' "$VER" > "$OUT/frpc.version"
echo "staged frpc $VER into $OUT"
