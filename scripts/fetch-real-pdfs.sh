#!/usr/bin/env bash
# Fetches the real courses used by the device tests, each at a fixed version.
# They belong to their authors: they stay in a build directory, out of Git and of the APK
# given to learners. Without them, the tests that need them are skipped.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
out="$root/android/app/build/real-pdfs"
mkdir -p "$out"
while IFS=$'\t' read -r name sum url; do
  curl -fsSL --retry 3 --max-time 120 -o "$out/$name" "$url"
  echo "$sum  $out/$name" | sha256sum -c -
done < "$root/scripts/progress/real_pdfs.tsv"
