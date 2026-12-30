#!/usr/bin/env bash
# Generates the Kotlin bindings from the compiled library.
# Usage: scripts/generate-bindings.sh [output directory]
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
out="${1:-$root/android/core/engine/src/main/kotlin}"
cd "$root/rust"
# No "strip" here: the generator reads metadata stored in the library symbols.
cargo build --locked -p android-bridge
case "$(uname -s)" in Darwin) ext=dylib ;; *) ext=so ;; esac
cargo run --locked -q -p android-bridge --features bindgen --bin uniffi-bindgen -- \
  generate --library "target/debug/libdivcore_bridge.$ext" \
  --language kotlin --no-format --out-dir "$out"
echo "Bindings written to $out"
