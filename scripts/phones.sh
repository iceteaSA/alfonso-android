#!/usr/bin/env bash
# Runs the tests on a phone that need more than a phone: a PIN, two cameras, a wide window, or an end of the process in the middle.
#
#   scripts/phones.sh build PART   builds what the part needs, without a phone
#   scripts/phones.sh run PART     runs it on the one phone that is connected
#   scripts/phones.sh say          prints what became of each test
#
# PART is app, exchange, push, call, host or drafts. The results come into target/phones. Every run of a part is tried, and the
# script fails at its end when one of them was red.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
source scripts/android-env.sh

results=target/phones
red=0
ARGUMENT=-Pandroid.testInstrumentationRunnerArguments

# Only the tests of alerts seal messages, and for that they need the hooks.
options() {
  echo -Palfonso.processor=x86_64
  if [ "$1" = push ]; then echo -Palfonso.hooks=true; fi
}

# tests MODULE NAME [more for Gradle]: one run, whose results are kept under NAME.
tests() {
  local module="$1" name="$2" from="target/gradle/$1/outputs/androidTest-results/connected/debug"
  shift 2
  echo "=== $name"
  rm -rf "$from"
  # shellcheck disable=SC2046
  ./gradlew $(options "$module") "$@" ":$module:connectedDebugAndroidTest" || red=1
  mkdir -p "$results/$name"
  if [ -d "$from" ]; then find "$from" -name '*.xml' -exec cp {} "$results/$name/" \;; fi
  adb logcat -d -b crash > "$results/$name/crashes.txt" || true
  adb logcat -b crash -c || true
}

# Each phase is a process of its own. Gradle would delete the app and its files in between.
tap_phases() {
  local app=io.cortexkit.alfonso.push.test phase said
  local test=io.cortexkit.alfonso.push.AlertsOnPhoneTest#aTapSurvivesTheEndOfTheProcessBeforeItsPageOpens
  adb install -r -t target/gradle/push/outputs/apk/androidTest/debug/push-debug-androidTest.apk
  for phase in before after; do
    echo "=== push, the tap, $phase"
    said="$results/push-tap-$phase.txt"
    adb shell am instrument -w -r -e alfonsoTapPhase "$phase" -e class "$test" "$app/androidx.test.runner.AndroidJUnitRunner" | tee "$said"
    if ! grep -q '^OK (1 test)' "$said"; then red=1; fi
    adb shell am kill "$app"
    echo "still running: $(adb shell pidof "$app" || echo no)"
  done
}

case "${1:-}" in
build)
  case "$2" in
  drafts) ./gradlew -Palfonso.processor=x86_64 :app:assembleDebug ;;
  # shellcheck disable=SC2046
  *) ./gradlew $(options "$2") ":$2:assembleDebugAndroidTest" ;;
  esac
  ;;
run)
  mkdir -p "$results"
  case "$2" in
  app)
    desk=io.cortexkit.alfonso.DeskChangesOnPhoneTest
    tests app app-phone "$ARGUMENT.notClass=$desk"
    if [ -f app/src/androidTest/kotlin/io/cortexkit/alfonso/DeskChangesOnPhoneTest.kt ]; then
      # 1200 dp × 800 dp.
      adb shell wm size 1500x1000
      adb shell wm density 200
      sleep 5
      tests app app-desk "$ARGUMENT.class=$desk"
      adb shell wm size reset
      adb shell wm density reset
    fi
    ;;
  push)
    tests push push
    # It needs an app that was never asked, and the tests above allow everything.
    tests push push-permission "$ARGUMENT.class=io.cortexkit.alfonso.push.PermissionOnPhoneTest"
    if grep -q alfonsoTapPhase push/src/androidTest/kotlin/io/cortexkit/alfonso/push/AlertsOnPhoneTest.kt; then tap_phases; fi
    ;;
  host)
    tests host host
    if [ "$(adb shell getprop ro.build.version.sdk | tr -d '\r')" = 29 ]; then
      adb shell locksettings set-pin 1234
      tests host host-pin "$ARGUMENT.class=io.cortexkit.alfonso.host.KeysOnPhoneTest"
      adb shell locksettings clear --old 1234
    fi
    ;;
  exchange | call) tests "$2" "$2" ;;
  drafts) scripts/drafts-on-phone.py target/gradle/app/outputs/apk/debug/app-debug.apk "$results" || red=1 ;;
  *)
    echo "no such part: $2" >&2
    exit 2
    ;;
  esac
  exit "$red"
  ;;
say)
  python3 - "$results" <<'END'
import sys
import xml.etree.ElementTree as tree
from pathlib import Path

for file in sorted(Path(sys.argv[1]).glob("*/*.xml")):
    root = tree.parse(file).getroot()
    print(f"\n##### {file.parent.name}")
    for test in root.iter("testcase"):
        wrong = [*test.findall("failure"), *test.findall("error")]
        how = "FAILED" if wrong else "skipped" if test.find("skipped") is not None else "passed"
        print(f"{how:8}{test.get('classname').rpartition('.')[2]}.{test.get('name')} ({test.get('time')} s)")
        for one in wrong:
            print("        " + (one.text or one.get("message") or "")[:3000].replace("\n", "\n        "))
END
  ;;
*)
  sed -n '2,10p' "$0" >&2
  exit 2
  ;;
esac
