#!/usr/bin/env bash
# Runs the tests on a phone that need more than a phone: a PIN, two cameras, a wide window, or an end of the process in the middle.
#
#   scripts/phones.sh build PART   builds what the part needs, without a phone
#   scripts/phones.sh run PART     runs it on the one phone that is connected
#   scripts/phones.sh say          prints what became of each test
#
# PART is app, exchange, push, call, host, files or drafts. The results come into target/phones. Every run of a part is tried, and the
# script fails at its end when one of them was red.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
source scripts/android-env.sh

results=target/phones
red=0
RUNNER=androidx.test.runner.AndroidJUnitRunner

# Only the tests of alerts seal messages, and for that they need the hooks.
options=(-Palfonso.processor=x86_64)
if [ "${2:-}" = push ]; then options+=(-Palfonso.hooks=true); fi

# tests MODULE NAME [class|notClass VALUE]: one run, whose results are kept under NAME.
tests() {
  local module="$1" name="$2" from="target/gradle/$1/outputs/androidTest-results/connected/debug"
  local only=()
  if [ $# -gt 2 ]; then only=("-Pandroid.testInstrumentationRunnerArguments.$3=$4"); fi
  echo "=== $name"
  rm -rf "$from"
  mkdir -p "$results/$name"
  adb logcat -b all -c || true
  ./gradlew "${options[@]}" "${only[@]}" ":$module:connectedDebugAndroidTest" || red=1
  adb logcat -d -b all | gzip > "$results/$name/device.log.gz" || true
  if [ -d "$from" ]; then
    find "$from" -name '*.xml' -exec cp {} "$results/$name/" \;
    if grep -rqs '<failure\|<error' "$results/$name" --include='*.xml'; then one_by_one "$module" "$name" "${@:3}"; fi
  fi
}

# alone MODULE CLASS TEST: one test before all others, where the source has it.
alone() {
  if grep -qs "fun $3(" "$1/src/androidTest/kotlin/io/cortexkit/alfonso/$1/$2.kt"; then
    tests "$1" "$1-$3" class "io.cortexkit.alfonso.$1.$2#$3"
  fi
}

# The same tests, each in a process of its own and without what the others have left. A process that crashes takes all tests behind it
# along, and a test can also be red only because of the one before it.
one_by_one() {
  local module="$1" to="$results/$2-one-by-one" app="io.cortexkit.alfonso.$1.test" only=() listed=() test said how
  if [ "$module" = app ]; then
    app=io.cortexkit.alfonso.debug.test
    adb install -r -t target/gradle/app/outputs/apk/debug/app-debug.apk
  fi
  if [ $# -gt 2 ]; then only=(-e "$3" "$4"); fi
  echo "=== $2, one by one"
  mkdir -p "$to"
  adb install -r -t "target/gradle/$module/outputs/apk/androidTest/debug/$module-debug-androidTest.apk"
  mapfile -t listed < <(adb shell am instrument -w -r -e log true "${only[@]}" "$app/$RUNNER" | tr -d '\r' |
    awk -F= '/^INSTRUMENTATION_STATUS: class=/ {c = $2} /^INSTRUMENTATION_STATUS: test=/ {t = $2} /^INSTRUMENTATION_STATUS_CODE: 1$/ {print c "#" t}')
  for test in "${listed[@]}"; do
    said="$to/${test##*.}.txt"
    adb shell pm clear "$app" > /dev/null || true
    if [ "$module" = app ]; then adb shell pm clear "${app%.test}" > /dev/null || true; fi
    adb logcat -b all -c || true
    timeout 600 adb shell am instrument -w -r -e class "$test" "$app/$RUNNER" < /dev/null | tr -d '\r' > "$said" || true
    if grep -q 'Process crashed' "$said"; then
      how=CRASHED
    elif grep -qE '^INSTRUMENTATION_STATUS_CODE: -[12]$' "$said"; then
      how=FAILED
    elif grep -qE '^INSTRUMENTATION_STATUS_CODE: -[34]$' "$said"; then
      how=skipped
    elif grep -q '^OK (1 test)' "$said"; then
      how=passed
    else
      how=UNKNOWN
    fi
    printf '%-8s%s\n' "$how" "${test##*.}" | tee -a "$to/all.txt"
    case "$how" in
    passed | skipped) ;;
    *) adb logcat -d -b all | gzip > "${said%.txt}.log.gz" || true ;;
    esac
  done
  echo "${#listed[@]} tests, one by one"
  # The next run begins with an app that was never asked for anything.
  adb uninstall "$app" > /dev/null || true
  if [ "$module" = app ]; then adb uninstall "${app%.test}" > /dev/null || true; fi
}

# phases NAME TEST: each phase is a process of its own. Gradle would delete the app and its files in between.
#
# The first phase only prepares. Its alert is lost when the demo's core names the computer's own keys a moment too early, and then it's
# tried again with a new app. That says nothing about the second phase, which is tried once.
phases() {
  local app=io.cortexkit.alfonso.push.test test="io.cortexkit.alfonso.push.$2" try is_ready=no
  adb uninstall "$app" > /dev/null || true
  adb install -r -t target/gradle/push/outputs/apk/androidTest/debug/push-debug-androidTest.apk
  for try in 1 2 3 4 5 6; do
    adb shell pm clear "$app" > /dev/null
    phase before "$1-before-$try"
    if [ "$how" = passed ]; then is_ready=yes && break; fi
  done
  if [ "$is_ready" = no ]; then
    echo "NOT READY $1: the first phase never got as far as the end of the process"
    red=1
    return
  fi
  phase after "$1-after"
  if [ "$how" != passed ]; then red=1; fi
  adb uninstall "$app" > /dev/null || true
}

# phase PHASE NAME: sets how.
phase() {
  echo "=== $2"
  adb logcat -b all -c || true
  adb shell am instrument -w -r -e alfonsoTapPhase "$1" -e class "$test" "$app/$RUNNER" < /dev/null | tr -d '\r' > "$results/$2.txt" || true
  adb logcat -d -b all | gzip > "$results/$2.log.gz" || true
  how=FAILED
  if grep -q '^OK (1 test)' "$results/$2.txt"; then how=passed; fi
  echo "$how $2"
  if [ "$how" != passed ]; then grep -m 3 'stack=\|shortMsg=\|^	at io.cortexkit' "$results/$2.txt" || true; fi
  adb shell am kill "$app"
  echo "still running: $(adb shell pidof "$app" || echo no)"
}

case "${1:-}" in
build)
  case "$2" in
  drafts) ./gradlew "${options[@]}" :app:assembleDebug ;;
  app)
    # Both apps that its tests need, the one that is needed first at the end.
    ./gradlew "${options[@]}" -Palfonso.world=none :app:assembleDebug :app:assembleDebugAndroidTest
    ./gradlew "${options[@]}" :app:assembleDebug :app:assembleDebugAndroidTest
    ;;
  *) ./gradlew "${options[@]}" ":$2:assembleDebugAndroidTest" ;;
  esac
  ;;
run)
  mkdir -p "$results"
  adb logcat -G 16M || true
  case "$2" in
  app)
    desk=io.cortexkit.alfonso.DeskChangesOnPhoneTest
    chats=io.cortexkit.alfonso.FastPageOnPhoneTest
    tests app app-phone notClass "$desk,$chats"
    if [ -f app/src/androidTest/kotlin/io/cortexkit/alfonso/DeskChangesOnPhoneTest.kt ]; then
      # 1200 dp × 800 dp.
      adb shell wm size 1500x1000
      adb shell wm density 200
      sleep 5
      tests app app-desk class "$desk"
      adb shell wm size reset
      adb shell wm density reset
    fi
    if [ -f app/src/androidTest/kotlin/io/cortexkit/alfonso/FastPageOnPhoneTest.kt ]; then
      # Only the demo has chats, and only an app that nobody has signed in to offers it.
      options+=(-Palfonso.world=none)
      tests app app-chats class "$chats"
    fi
    ;;
  push)
    # First, because the test with the locked screen can leave a phone on which no page gets to the front any more.
    if grep -q alfonsoTapPhase push/src/androidTest/kotlin/io/cortexkit/alfonso/push/AlertsOnPhoneTest.kt; then
      phases push-tap AlertsOnPhoneTest#aTapSurvivesTheEndOfTheProcessBeforeItsPageOpens
    fi
    tests push push
    # It needs an app that was never asked, and the tests above allow everything.
    tests push push-permission class io.cortexkit.alfonso.push.PermissionOnPhoneTest
    ;;
  host)
    tests host host
    if [ "$(adb shell getprop ro.build.version.sdk | tr -d '\r')" = 29 ]; then
      adb shell locksettings set-pin 1234
      alone host KeysOnPhoneTest aPinWithoutBiometricsOnAndroid10IsNotReportedAsNoScreenLock
      tests host host-pin class io.cortexkit.alfonso.host.KeysOnPhoneTest
      adb shell locksettings clear --old 1234
    fi
    ;;
  call)
    alone call CallOnPhoneTest closingTheCallCameraCancelsAQueuedLensChange
    tests call call
    ;;
  files)
    alone files OutgoingFilesOnPhoneTest theAppStaysOpenWhenItCannotCreateTheCameraOutput
    tests files files
    ;;
  exchange) tests exchange exchange ;;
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

for file in sorted(Path(sys.argv[1]).glob("*-one-by-one/all.txt")):
    print(f"\n##### {file.parent.name}")
    for line in file.read_text().splitlines():
        how, test = line.split(maxsplit=1)
        print(line)
        if how in ("passed", "skipped"):
            continue
        said = (file.parent / f"{test}.txt").read_text(errors="replace")
        # From the words of the failure on, without what the runner says of each test before it.
        found = max(said.find("INSTRUMENTATION_STATUS: stack="), said.find("INSTRUMENTATION_RESULT: shortMsg="), 0)
        print("        " + said[found:found + 3000].replace("\n", "\n        "))
END
  ;;
*)
  sed -n '2,10p' "$0" >&2
  exit 2
  ;;
esac
