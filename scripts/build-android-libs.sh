#!/usr/bin/env bash
# Builds the Rust library for Android phones.
# Needs ANDROID_NDK_HOME, cargo-ndk, and the three Rust Android targets.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
out="$root/android/core/engine/src/main/jniLibs"
cd "$root/rust"
rm -rf "$out"
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -P 26 -o "$out" build --release --locked -p android-bridge
# Recent phones use 16 KB memory pages: a library aligned on 4 KB would not load.
for lib in "$out"/{arm64-v8a,x86_64}/libdivcore_bridge.so; do
  if readelf -lW "$lib" | awk '$1 == "LOAD" { print $NF }' | grep -qv '^0x4000$'; then
    echo "error: $lib is not aligned on 16 KB pages" >&2
    exit 1
  fi
done
du -h "$out"/*/*.so
