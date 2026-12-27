#!/usr/bin/env python3
"""Looks whether the form for a new room is still there after Android has ended the app in the back.

    scripts/drafts-on-phone.py APK FOLDER

It installs the debug app with its test world, and deletes the data before each try. It only observes, so whatever becomes of the form is no
failure. It fails when it couldn't look. The pictures and what `uiautomator` saw come into FOLDER.

The phone gets the time at which the test world begins, so `adb` has to be root. The app writes down where the person was with the time of
that world, and compares it after a new start with the phone's own, because the world isn't there yet. With months between the two it would
forget the page.
"""
import json
import re
import subprocess
import sys
import time
import xml.etree.ElementTree as tree
from pathlib import Path

APP = "io.cortexkit.alfonso.debug"
SCREEN = f"{APP}/io.cortexkit.alfonso.icon.butter"
TITLE = "Kite"
FIELD = "<field>"
INVITED, ANYBODY = "Only invited members can join.", "Any of your Fonsos can join."
TOO_LONG = 90


class CouldNotLook(Exception):
    pass


def adb(*args):
    done = subprocess.run(["adb", *args], capture_output=True, text=True, errors="replace")
    return done.stdout + done.stderr


def shell(command):
    return adb("shell", command)


def screen():
    """All that can be seen: the text or the name of each thing, and its middle."""
    shell("rm -f /sdcard/drafts.xml; uiautomator dump /sdcard/drafts.xml")
    try:
        root = tree.fromstring(adb("exec-out", "cat", "/sdcard/drafts.xml"))
    except tree.ParseError:
        return []
    things = []
    for node in root.iter("node"):
        left, top, right, bottom = map(int, re.findall(r"-?\d+", node.get("bounds")))
        middle = ((left + right) // 2, (top + bottom) // 2)
        names = {node.get("text"), node.get("content-desc")} - {"", None}
        # A field that is empty has no words, and has to be found all the same.
        if node.get("class") == "android.widget.EditText":
            names.add(FIELD)
        things += [(words, middle, node.get("package")) for words in names]
    return things


def find(words):
    return next((place for said, place, _ in screen() if said == words), None)


def until(what, look):
    end = time.monotonic() + TOO_LONG
    while time.monotonic() < end:
        found = look()
        if found:
            return found
        time.sleep(1)
    raise CouldNotLook(f"never happened: {what}. On the screen: {[words for words, _, _ in screen()]}")


def tap(words):
    until(f"\"{words}\"", lambda: find(words))
    time.sleep(1)
    place = until(f"\"{words}\"", lambda: find(words))
    shell("input tap {} {}".format(*place))


def goes_home():
    """
    Before the home page come questions that a person can put off, and a phone without a screen lock always has one. It comes a moment
    after the home page and covers it, so the home page alone says nothing yet.
    """
    asked = []

    def looks():
        for words in ("Later", "Not now"):
            place = find(words)
            if place:
                asked.append(words)
                print(f"  put off with \"{words}\"", flush=True)
                shell("input tap {} {}".format(*place))
                return False
        return bool(asked and find("Menu"))
    until("the question before the home page, and then the home page", looks)


def picture(folder, name):
    (folder / f"{name}.png").write_bytes(subprocess.run(["adb", "exec-out", "screencap", "-p"], capture_output=True).stdout)
    (folder / f"{name}.txt").write_text("\n".join(f"{place} {words}" for words, place, _ in screen()) + "\n")


def pid():
    return shell(f"pidof {APP}").strip()


def task():
    found = re.search(rf"ActivityRecord\{{\S+ \S+ {re.escape(APP)}/\S+ t(\d+)", shell("dumpsys activity activities"))
    return found.group(1) if found else None


def form():
    """What the form says now, or None when it isn't on the screen."""
    seen = [words for words, _, _ in screen()]
    if INVITED not in seen and ANYBODY not in seen:
        return None
    return ("open" if ANYBODY in seen else "invite only"), TITLE in seen


def sets_clock():
    began = json.loads(Path("rust/phone-demo/world/index.json").read_text())["starts_at"] // 1000
    shell("settings put global auto_time 0")
    shell(time.strftime("date -u %m%d%H%M%Y.%S", time.gmtime(began)))
    now = int(shell("date +%s"))
    if not 0 <= now - began < 60:
        raise CouldNotLook(f"the phone's time is {now} and not {began}")


def fills(what):
    shell(f"am force-stop {APP}; pm clear {APP}")
    sets_clock()
    shell(f"am start -W -a android.intent.action.MAIN -c android.intent.category.LAUNCHER -f 0x10200000 -n {SCREEN}")
    goes_home()
    tap("Menu")
    tap("Rooms")
    tap("New room")
    until("the form", form)
    if what == "title":
        # The first field is the title, and the one below it looks for Fonsos.
        tap(FIELD)
        time.sleep(2)
        shell(f"input text {TITLE}")
    else:
        tap("Open")
    wanted = ("invite only", True) if what == "title" else ("open", False)
    until(f"the form says {wanted}", lambda: form() == wanted)
    return wanted


def comes_back(way):
    if way == "launcher":
        shell(f"am start -W -a android.intent.action.MAIN -c android.intent.category.LAUNCHER -f 0x10200000 -n {SCREEN}")
        return
    shell("input keyevent KEYCODE_APP_SWITCH")
    time.sleep(4)
    width, height = map(int, re.findall(r"(\d+)x(\d+)", shell("wm size"))[-1])
    shell(f"input tap {width // 2} {height // 2}")


def tries(folder, what, way, ends):
    name = f"{what}-{way}-{'ended' if ends else 'alive'}"
    wanted = fills(what)
    picture(folder, f"{name}-1-before")
    old, place = pid(), task()
    shell("input keyevent KEYCODE_HOME")
    time.sleep(5)
    if ends:
        # Where the person was is in it. An app that ends before it's written has nothing to come back to.
        until("the note is written", lambda: "note" in shell(f"run-as {APP} ls no_backup/core").split())
        def is_ended():
            shell(f"am kill {APP}")
            return not pid()
        until("the process ends", is_ended)
        lines = shell(f"run-as {APP} grep -c 'new room' no_backup/core/note").strip()
        print(f"  lines of the note that name the new room: {lines}", flush=True)
    comes_back(way)
    until("the app comes back", lambda: any(package == APP for _, _, package in screen()))
    # The form is only there once the new core has answered.
    end = time.monotonic() + 30
    while form() is None and time.monotonic() < end:
        time.sleep(1)
    time.sleep(3)
    now = form()
    picture(folder, f"{name}-2-after")
    if ends == (pid() == old):
        raise CouldNotLook(f"{name}: the process was {old} and is {pid()}")
    became = "the form is gone" if now is None else "all of it is there" if now == wanted else f"{now} instead of {wanted}"
    seen = [words for words, _, package in screen() if package == APP][:6]
    print(f"RESULT {name}: {became}. In front: {seen} (process {old} -> {pid()}, task {place} -> {task()})", flush=True)


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    folder = Path(sys.argv[2])
    folder.mkdir(parents=True, exist_ok=True)
    print(f"Android {shell('getprop ro.build.version.release').strip()}")
    print(adb("install", "-r", "-t", sys.argv[1]).strip())
    failed = False
    for what in ("title", "access"):
        # The one that stays alive shows that the way there and back changes nothing by itself.
        for way, ends in (("launcher", False), ("launcher", True), ("recents", True)):
            try:
                tries(folder, what, way, ends)
            except CouldNotLook as e:
                failed = True
                picture(folder, f"{what}-{way}-{ends}-stuck")
                print(f"COULD NOT LOOK {what}, {way}: {e}", flush=True)
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
