#!/usr/bin/env bash
# Compiles aria2c on macOS from the official source tarball (already checksum-verified
# by fetch-sidecars.mjs) for one architecture. The binary only links system libraries
# (AppleTLS / Security.framework, zlib), so it runs on any Mac
# without Homebrew.
#
#   scripts/build-aria2-macos.sh <aria2-x.y.z.tar.xz> <arm64|x86_64> <output path>
set -euo pipefail

tarball="$1"
arch="$2"
out="$3"
min_macos="${MACOSX_DEPLOYMENT_TARGET:-11.0}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
tar -xJf "$tarball" -C "$work"
src="$(find "$work" -maxdepth 1 -type d -name 'aria2-*' | head -n1)"
cd "$src"

host=$([ "$arch" = "arm64" ] && echo "aarch64-apple-darwin" || echo "x86_64-apple-darwin")
export CC="clang -arch $arch -mmacosx-version-min=$min_macos"
export CXX="clang++ -arch $arch -mmacosx-version-min=$min_macos"
# Keep Homebrew libraries out so nothing non-system gets linked.
export PKG_CONFIG_PATH=""
export PKG_CONFIG_LIBDIR=""

./configure \
  --host="$host" \
  --disable-dependency-tracking \
  --disable-nls \
  --with-appletls \
  --without-openssl \
  --without-gnutls \
  --without-libnettle \
  --without-libgmp \
  --without-libgcrypt \
  --without-libssh2 \
  --without-libcares \
  --without-sqlite3 \
  --without-libexpat \
  --without-libxml2 \
  --with-libz \
  ARIA2_STATIC=no >/dev/null

make -j"$(sysctl -n hw.ncpu)" >/dev/null
strip src/aria2c
mkdir -p "$(dirname "$out")"
cp src/aria2c "$out"

# Refuse binaries that link anything outside the OS.
if otool -L "$out" | tail -n +2 | grep -vE '^\s+(/usr/lib/|/System/Library/)'; then
  echo "aria2c links non-system libraries" >&2
  exit 1
fi
"$out" --version | head -n1
