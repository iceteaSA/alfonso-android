#!/usr/bin/env bash
# Makes the one connected phone into one of the walk's phones, and then walks, or lets chance touch it.
#
#   scripts/walk/phone.sh walk|again|ends|quick|keys|monkey PHONE [MINUTES]
#
# The app is target/walk/app-debug.apk, and what was seen comes into target/walk/PHONE.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
what="$1" phone="$2" minutes="${3:-45}" folder="target/walk/$2"
mkdir -p "$folder"
# demo-… is the demo that the app itself carries, first-… the app of somebody who isn't signed in, and all others the test world.
look="${phone#demo-}" look="${look#first-}"
export WALK_PHONE="$phone"

# Android reads this one when its own part starts, and patient-phone.sh starts that anew.
if [ "$look" = rtl ]; then
  adb root && adb wait-for-device
  adb shell 'settings put global debug.force_rtl 1; setprop debug.force_rtl 1'
fi
# A phone of somebody who reads from right to left, with no other language in its settings.
case "$look" in *hebrew)
  adb root && adb wait-for-device
  adb shell setprop persist.sys.locale he-IL
  ;;
esac
scripts/patient-phone.sh
# Here a person should see it when Android says that the app isn't responding.
adb shell settings put global hide_error_dialogs 0

case "$look" in
font | ten-font) adb shell settings put system font_scale 2.0 ;;
small) adb shell 'wm size 720x1280; wm density 360' ;;
tablet) adb shell 'wm size 1920x1200; wm density 240' ;;
# Its name differs between versions. Without it a page that wants to stand upright turns the whole phone.
side | ten-side) adb shell 'wm fixed-to-user-rotation enabled || wm set-fix-to-user-rotation enabled' || true ;;
dark | ten-dark) adb shell cmd uimode night yes ;;
esac
adb shell 'settings put secure show_ime_with_hard_keyboard 1; settings put system screen_off_timeout 1800000; svc power stayon true; wm dismiss-keyguard; settings put global heads_up_notifications_enabled 0'
adb install -r -t target/walk/app-debug.apk
sleep 8
adb shell 'wm size; wm density; settings get system font_scale; am get-config | head -2; dumpsys window displays | grep -m1 -o "cur=[0-9x]*"' | tee "$folder/phone.txt"

sources="$(ls -d "$ANDROID_HOME"/platforms/android-*/android.jar | sort -V | tail -1)"
tools="$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1)"
rm -rf target/walk/eyes && mkdir -p target/walk/eyes
javac -nowarn --release 11 -cp "$sources" -d target/walk/eyes scripts/walk/Eyes.java
"$tools/d8" --min-api 29 --lib "$sources" --output target/walk/eyes target/walk/eyes/*.class
adb push target/walk/eyes/classes.dex /data/local/tmp/eyes.dex

case "$what" in
walk)
  rights=()
  # One phone on which everything is allowed, and the others are asked.
  if [ "$look" = plain ]; then rights=(CAMERA RECORD_AUDIO POST_NOTIFICATIONS); fi
  python3 scripts/walk/walk.py walk "$folder" "$minutes" "${rights[@]}"
  ;;
again) python3 scripts/walk/walk.py again "$folder" "$phone" ;;
ends | quick | keys) python3 "scripts/walk/$what.py" "$folder" "$phone" ;;
monkey) python3 scripts/walk/chance.py "$folder" ;;
esac
