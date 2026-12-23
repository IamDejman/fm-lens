#!/bin/bash
# Builds the universal bridge library and the launcher that has the game load it, into
# target/universal-apple-darwin/release.
#
# The launcher loads only the library whose SHA-256 it was built with, so the library is built and signed first and
# the launcher after it. Anything that changes the library's bytes afterwards, a new signature included, needs this
# run again.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/target/universal-apple-darwin/release"
BRIDGE=libfmlens_bridge.dylib
LAUNCHER=fmlens-launch

# universal <file> <what cargo builds>: one ad hoc signed <file> of both architectures.
universal() {
  local file=$1 target slices=()
  shift
  for target in aarch64-apple-darwin x86_64-apple-darwin; do
    cargo build --locked --release --manifest-path "$ROOT/Cargo.toml" -p fmlens-bridge --target "$target" "$@"
    slices+=("$ROOT/target/$target/release/$file")
  done
  lipo -create -output "$OUT/$file" "${slices[@]}"
  codesign --force --sign - "$OUT/$file"
}

mkdir -p "$OUT"
universal "$BRIDGE" --lib
FMLENS_BRIDGE_SHA256=$(shasum -a 256 "$OUT/$BRIDGE" | cut -d' ' -f1)
export FMLENS_BRIDGE_SHA256
universal "$LAUNCHER" --bin "$LAUNCHER"
# The launcher itself says whether it loads the library beside it.
"$OUT/$LAUNCHER" --check
