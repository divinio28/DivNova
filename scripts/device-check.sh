#!/usr/bin/env bash
# On the connected device: runs the device tests, then installs the debug APK a
# learner would receive, starts it and checks that it stays alive.
# Usage: scripts/device-check.sh <directory for the screenshots>
set -uo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
out="$1"
mkdir -p "$out"
cd "$root/android"
tests=0
./gradlew connectedDebugAndroidTest || tests=$?
for shot in $(adb shell ls /sdcard/Download/ | tr -d '\r' | grep '^divnova-'); do
  adb pull "/sdcard/Download/$shot" "$out/" > /dev/null
done
[ "$tests" -eq 0 ] || exit "$tests"

set -e
adb logcat -c || true
adb install -r app/build/outputs/apk/debug/app-universal-debug.apk
adb shell am start -W -n org.divnova.app/.MainActivity
sleep 8
adb shell pidof org.divnova.app || { echo "error: the app stopped" >&2; adb logcat -d -b crash; exit 1; }
adb exec-out screencap -p > "$out/divnova-00-installed.png"
adb shell dumpsys package org.divnova.app | grep -E "versionName|primaryCpuAbi|firstInstallTime"
adb uninstall org.divnova.app
echo "Installation and launch verified"
