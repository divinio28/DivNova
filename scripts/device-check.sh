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
pull() {
  for shot in $(adb shell ls /sdcard/Download/ | tr -d '\r' | grep '^divnova-'); do
    adb pull "/sdcard/Download/$shot" "$out/" > /dev/null
  done
}
# With PRINT_SCREENSHOTS, the screens go to the log too, for whoever cannot download files.
show() {
  [ "${PRINT_SCREENSHOTS:-false}" = true ] || return 0
  for shot in "$out"/divnova-*.png; do
    echo "SCREENSHOT $(basename "$out") $(basename "$shot")"
    base64 -w 2000 "$shot" | sed 's/^/PNG /'
  done
}
trap 'pull; show' EXIT
pull
[ "$tests" -eq 0 ] || exit "$tests"

set -e
# Stop the application between two halves of a journey: what the learner did must stay.
adb install -r app/build/outputs/apk/debug/app-universal-debug.apk
adb install -r "$(ls app/build/outputs/apk/androidTest/debug/*.apk | head -1)"
runner=org.divnova.app.test/androidx.test.runner.AndroidJUnitRunner
for journey in RestartTest FormulaRestartTest; do
  for language in fr en; do
    for half in before after; do
      result="$(adb shell am instrument -w -e restart $language -e class "org.divnova.app.$journey#$half" $runner)"
      echo "$result"
      echo "$result" | grep -q '^OK (1 test)' || { echo "error: $journey, $language, $half" >&2; exit 1; }
      adb shell am force-stop org.divnova.app
    done
  done
done
echo "Answers and printed formulas kept after a restart, in French and in English"
adb uninstall org.divnova.app.test
adb shell pm clear org.divnova.app

adb logcat -c || true
adb install -r app/build/outputs/apk/debug/app-universal-debug.apk
adb shell am start -W -n org.divnova.app/.MainActivity
sleep 8
adb shell pidof org.divnova.app || { echo "error: the app stopped" >&2; adb logcat -d -b crash; exit 1; }
adb exec-out screencap -p > "$out/divnova-00-installed.png"
adb shell dumpsys package org.divnova.app | grep -E "versionName|primaryCpuAbi|firstInstallTime"
adb uninstall org.divnova.app
echo "Installation and launch verified"
