#!/usr/bin/env bash
# Runs one test of the calls again and again, by turns with and without what was changed in call/src/main since BASE, on the same phone.
#
#   scripts/repeat-call.sh build BASE
#   scripts/repeat-call.sh run TEST TIMES
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
source scripts/android-env.sh

apks=target/repeat
app=io.cortexkit.alfonso.call.test

build() {
  ./gradlew -Palfonso.processor=x86_64 :call:assembleDebugAndroidTest
  mkdir -p "$apks"
  cp target/gradle/call/outputs/apk/androidTest/debug/call-debug-androidTest.apk "$apks/$1.apk"
}

case "${1:-}" in
build)
  build with
  git diff --stat "$2" HEAD -- call/src/main
  git restore --source "$2" -- call/src/main
  build without
  git restore -- call/src/main
  if cmp -s "$apks/with.apk" "$apks/without.apk"; then
    echo "Both are the same." >&2
    exit 1
  fi
  ;;
run)
  for round in $(seq "$3"); do
    for which in with without; do
      adb uninstall "$app" > /dev/null || true
      adb install -r -t "$apks/$which.apk" > /dev/null
      adb logcat -b all -c || true
      said="$apks/$which-$round.txt"
      timeout 300 adb shell am instrument -w -r -e class "io.cortexkit.alfonso.call.CallOnPhoneTest#$2" "$app/androidx.test.runner.AndroidJUnitRunner" < /dev/null | tr -d '\r' > "$said" || true
      if grep -q '^OK (1 test)' "$said"; then
        how=passed
      else
        how=FAILED
        adb logcat -d -b all | gzip > "$apks/$which-$round.log.gz" || true
      fi
      echo "RESULT $which $how $round $(grep -m 1 -o 'stack=.*\|shortMsg=.*' "$said" || true)" | tee -a "$apks/all.txt"
    done
  done
  awk '{ n[$2 " " $3]++ } END { for (k in n) print "SUM", k, n[k] }' "$apks/all.txt"
  ;;
esac
