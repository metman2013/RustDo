#!/usr/bin/env bash
# android-run.sh <apk>: starts RustDo on the connected emulator and checks that it doesn't
# crash: empty, then with a shared chores list (the background check and the morning summary).
# Needs an emulator that allows `adb root`. Leaves log and screenshots in android-run/.
set -uo pipefail
APK=$1
PKG=io.github.metman2013.rustdo
OUT=android-run
mkdir -p "$OUT"

fail() {
  adb logcat -d -t 400 > "$OUT/log.txt"
  adb exec-out screencap -p > "$OUT/failed.png"
  echo "::error title=Android: $1::$(adb logcat -b crash -d | tail -n 25 | sed 's/%/%25/g' | awk '{printf "%s%%0A", $0}')"
  exit 1
}
no_crash() { if adb logcat -b crash -d | grep -q "$PKG"; then fail "RustDo crashed $1"; fi; }
running() { no_crash "$1"; adb shell pidof $PKG > /dev/null || fail "RustDo isn't running $1"; }
start() { adb shell am start -W -n $PKG/.MainActivity; sleep 15; }

adb root; sleep 3; adb wait-for-device
adb install "$APK" || fail "couldn't install"
adb shell pm grant $PKG android.permission.POST_NOTIFICATIONS
adb logcat -b all -c

start
running "on its first start"
adb exec-out screencap -p > "$OUT/first.png"
adb shell am force-stop $PKG

# A shared chores list, a name, and a chore that's due.
python3 - "$(adb shell date +%Y-%m-%d | tr -d '\r')" > "$OUT/tasks.json" <<'PY'
import json, sys
mine, shared = "00000000-0000-4000-8000-000000000001", "00000000-0000-4000-8000-000000000002"
print(json.dumps({
    "version": 1, "default_list": mine,
    "lists": [{"id": mine, "name": "Tasks"}, {"id": shared, "name": "House", "chores": True}],
    "tasks": [{"id": "00000000-0000-4000-8000-000000000003", "list_id": shared, "title": "Bins",
               "created": "2027-01-01T09:00:00", "due": sys.argv[1], "assignee": "Alex"}],
    "settings": {"my_name": "Alex", "morning": "07:30:00", "last_seen_version": "99.0.0"},
    "shares": [{"list_id": shared, "hub": "https://hub.rustdo.app", "code": "AAAA-AAAA-AAAA-AAAA-AAAA-AAAA", "rev": 1}],
}))
PY
D=/data/data/$PKG/files
adb push "$OUT/tasks.json" $D/tasks.json
adb shell "chown \$(stat -c %u:%g $D) $D/tasks.json && restorecon $D/tasks.json"

start
running "with a shared list"
adb exec-out screencap -p > "$OUT/shared.png"
adb shell input keyevent KEYCODE_HOME; sleep 4
running "when left"
adb shell dumpsys jobscheduler | grep -q "$PKG/.Nudges" || fail "the background check isn't scheduled"

# Closed: the background check and the morning summary work without RustDo's window.
adb shell am kill $PKG; sleep 2
adb shell cmd jobscheduler run -f $PKG 1; sleep 12
no_crash "in the background check"
adb shell am broadcast -f 32 -a $PKG.MORNING -n "$PKG/.Nudges\\\$Morning"; sleep 12
no_crash "in the morning summary"
adb shell dumpsys notification --noredact | grep -q "1 thing to do today" || fail "no morning summary"

start
running "when opened again"
adb logcat -d | grep -i rustdo > "$OUT/log.txt"
echo "RustDo ran without a crash."
