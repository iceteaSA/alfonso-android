#!/usr/bin/env bash
# Makes a simulated phone patient, for a machine on which it's slow. To be run before the tests, with one phone connected.
#
# Android says that an app isn't responding when it takes five seconds for something, and with its dialogs switched off it ends the
# app without a word. On such a machine, a page of the web takes longer than that to begin. Since Android 12 there's a number for slow
# hardware by which all these times are multiplied. It can only be written once, and counts when Android's own part starts anew.
set -euo pipefail

# "System UI isn't responding" would lie over what a test looks at.
adb shell settings put global hide_error_dialogs 1
# Right after its start, a phone sometimes closes the connection at this moment.
end=$((SECONDS + 20))
until adb root; do
  if [ "$SECONDS" -ge "$end" ]; then
    echo "The phone didn't let adb become root within 20 seconds." >&2
    exit 1
  fi
  sleep 2
done
adb wait-for-device

if [ -z "$(adb shell getprop ro.hw_timeout_multiplier | tr -d '\r')" ]; then
  adb shell 'setprop ro.hw_timeout_multiplier 10; setprop sys.boot_completed 0; stop; start'
  for _ in $(seq 120); do
    [ "$(adb shell getprop sys.boot_completed | tr -d '\r')" = 1 ] && break
    sleep 2
  done
fi
echo "Android $(adb shell getprop ro.build.version.release | tr -d '\r') waits $(adb shell getprop ro.hw_timeout_multiplier | tr -d '\r') times as long"
