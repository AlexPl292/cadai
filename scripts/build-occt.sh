#!/usr/bin/env bash
# Builds a local, patched OCCT into third_party/occt/<version>/install/.
#
# Usage: scripts/build-occt.sh [VERSION]
#   VERSION: a pinned OCCT version (see below); default $CADAI_OCCT_VERSION, else 7.9.3.
#
# Steps: download the pinned source (checksum checked), extract it, apply
# third_party/occt/<version>/patches/*.patch in name order, build only the toolkits cadai
# links (plus their dependencies), install. Use it with
# `CADAI_OCCT=local CADAI_OCCT_VERSION=<version> cargo build`.
#
# Reruns are incremental: the patched tree is synced into the source dir by content, so
# only the files that a patch change touches are rebuilt.
#
# Env: JOBS (parallel build jobs, default: all cores).
set -euo pipefail
cd "$(dirname "$0")/.."

OCCT_VERSION="${1:-${CADAI_OCCT_VERSION:-7.9.3}}"
# Pins: tag and sha256 of the GitHub tag archive.
# 7.9.3: the sha256 of Homebrew's opencascade formula.
# 8.0.2: the digest of the archive (2026-12-20, the same on two downloads).
case "$OCCT_VERSION" in
  7.9.3)
    OCCT_TAG="V7_9_3"
    OCCT_SHA256="5ecf094ec6b12d5413dfb851d8c3590c354058aee556e32e408bdfbf8c357d57"
    ;;
  8.0.2)
    OCCT_TAG="V8_0_2"
    OCCT_SHA256="4b3ecaa559cd4f772a8a763668ca692bf79a36b05c41e8871139eb8d4625de9c"
    ;;
  *)
    echo "build-occt: unknown OCCT version '$OCCT_VERSION'. Known versions: 7.9.3 8.0.2." >&2
    echo "  To add one, pin its tag and sha256 in scripts/build-occt.sh and give it a patch" >&2
    echo "  queue in third_party/occt/<version>/patches." >&2
    exit 1
    ;;
esac
OCCT_URL="https://github.com/Open-Cascade-SAS/OCCT/archive/refs/tags/${OCCT_TAG}.tar.gz"
# Toolkits cadai links (crates/cad-kernel/build.rs); OCCT's CMake adds their dependencies.
OCCT_TOOLKITS="TKernel TKMath TKG2d TKG3d TKGeomBase TKBRep TKGeomAlgo TKTopAlgo TKPrim \
TKShHealing TKBO TKBool TKFillet TKOffset TKMesh TKXSBase TKDE TKDESTEP"

ROOT="$PWD/third_party/occt"
DL="$ROOT/download"
VDIR="$ROOT/$OCCT_VERSION"
PATCHES="$VDIR/patches"
SRC="$VDIR/src"
BUILD="$VDIR/build"
INSTALL="$VDIR/install"
TARBALL="$DL/${OCCT_TAG}.tar.gz"

for tool in cmake ninja curl shasum git rsync; do
  command -v "$tool" >/dev/null || {
    echo "build-occt: '$tool' not found. Install it (macOS: brew install cmake ninja)." >&2
    exit 1
  }
done
BREW="$(brew --prefix 2>/dev/null || echo /opt/homebrew)"

mkdir -p "$DL"
if [[ ! -f "$TARBALL" ]]; then
  echo "== download $OCCT_URL"
  curl -fsSL -o "$TARBALL.part" "$OCCT_URL"
  mv "$TARBALL.part" "$TARBALL"
fi
echo "$OCCT_SHA256  $TARBALL" | shasum -a 256 -c - >/dev/null || {
  echo "build-occt: checksum mismatch for $TARBALL (expected $OCCT_SHA256). Delete it and rerun." >&2
  exit 1
}

echo "== extract and patch"
# Outside the repo: inside it, `git apply` resolves paths against the repo root.
STAGE="$(mktemp -d "${TMPDIR:-/tmp}/cadai-occt.XXXXXX")"
trap 'rm -rf "$STAGE"' EXIT
tar xzf "$TARBALL" -C "$STAGE"
TREE="$STAGE/OCCT-${OCCT_TAG#V}"
APPLIED=()
shopt -s nullglob
for p in "$PATCHES"/*.patch; do
  echo "   apply $(basename "$p")"
  (cd "$TREE" && git apply -p1 "$p") || {
    echo "build-occt: patch $(basename "$p") does not apply to OCCT $OCCT_VERSION." >&2
    exit 1
  }
  APPLIED+=("$(basename "$p")")
done
if [[ ${#APPLIED[@]} -eq 0 ]]; then
  echo "build-occt: no patches in $PATCHES. Keep 0001-cadai-patch-marker.patch: \
cadai tells the local build from stock OCCT by it." >&2
  exit 1
fi
mkdir -p "$SRC"
rsync -rc --delete "$TREE/" "$SRC/"

echo "== configure"
modules_off=()
for m in FoundationClasses ModelingData ModelingAlgorithms Visualization \
  ApplicationFramework DataExchange DETools Draw; do
  modules_off+=("-DBUILD_MODULE_$m=OFF")
done
cmake -S "$SRC" -B "$BUILD" -G Ninja \
  -DCMAKE_BUILD_TYPE=Release \
  -DINSTALL_DIR="$INSTALL" \
  -DINSTALL_DIR_LAYOUT=Unix \
  -DCMAKE_INSTALL_RPATH="$INSTALL/lib" \
  -DCMAKE_INSTALL_NAME_DIR="$INSTALL/lib" \
  "${modules_off[@]}" \
  -DBUILD_ADDITIONAL_TOOLKITS="$OCCT_TOOLKITS" \
  -DBUILD_DOC_Overview=OFF \
  -DBUILD_RELEASE_DISABLE_EXCEPTIONS=OFF \
  -DUSE_FREEIMAGE=OFF -DUSE_TK=OFF -DUSE_OPENGL=OFF -DUSE_GLES2=OFF \
  -DUSE_FREETYPE=ON -D3RDPARTY_FREETYPE_DIR="$BREW/opt/freetype" \
  -DUSE_TBB=ON -D3RDPARTY_TBB_DIR="$BREW/opt/tbb" \
  >"$VDIR/configure.log" || {
  echo "build-occt: cmake configure failed; see $VDIR/configure.log" >&2
  exit 1
}

echo "== build"
cmake --build "$BUILD" -j "${JOBS:-$(sysctl -n hw.ncpu 2>/dev/null || nproc)}"
echo "== install"
cmake --install "$BUILD" >/dev/null
printf '%s\n' "${APPLIED[@]}" >"$INSTALL/PATCHES"
echo "== OCCT $OCCT_VERSION installed in $INSTALL (${#APPLIED[@]} patches)"
