#!/usr/bin/env bash
# Runs the Kotlin engine tests against the host build of the Rust library,
# without Gradle or the Android SDK.
# Needs KOTLINC (kotlinc directory), JNA_JAR, and JUNIT_JARS (junit and hamcrest, ':'-separated).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
: "${KOTLINC:?}" "${JNA_JAR:?}" "${JUNIT_JARS:?}"
"$root/scripts/generate-bindings.sh"
libs="$KOTLINC/lib/kotlinx-coroutines-core-jvm.jar:$KOTLINC/lib/kotlin-test.jar:$KOTLINC/lib/kotlin-test-junit.jar:$JNA_JAR:$JUNIT_JARS"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
"$KOTLINC/bin/kotlinc" -cp "$libs" -d "$work/tests.jar" \
  "$root/android/core/engine/src/main/kotlin" "$root/android/core/engine/src/test/kotlin"
cd "$root"
java -Djna.library.path="$root/rust/target/debug" -cp "$work/tests.jar:$KOTLINC/lib/kotlin-stdlib.jar:$libs" \
  org.junit.runner.JUnitCore org.divnova.core.engine.CourseEngineTest org.divnova.core.engine.DiagramEngineTest \
  org.divnova.core.engine.MathEngineTest org.divnova.core.engine.NotionsTest org.divnova.core.engine.TimelineTest
