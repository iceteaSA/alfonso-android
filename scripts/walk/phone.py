"""One simulated phone: what is on its screen, a finger for it, and pictures of it."""
import io
import json
import os
import re
import select
import subprocess
import time
from pathlib import Path

from PIL import Image

APP = "io.cortexkit.alfonso.debug"
SCREEN = f"{APP}/io.cortexkit.alfonso.MainActivity"
OF_AN_APP, KEYBOARD, OF_ANDROID = 1, 2, 3
WAYS = ("tap", "hold", "check", "edit")
NAME = os.environ.get("WALK_PHONE", "")
IS_DEMO, IS_FIRST, IS_ON_SIDE = NAME.startswith("demo-"), NAME.startswith("first-"), NAME.endswith("side")


class Gone(Exception):
    """The app isn't where it was wanted. The walk goes on somewhere else."""


def adb(*args, limit=60):
    try:
        done = subprocess.run(["adb", *args], capture_output=True, text=True, errors="replace", timeout=limit)
    except subprocess.TimeoutExpired:
        return ""
    return done.stdout + done.stderr


def shell(command, limit=60):
    return adb("shell", command, limit=limit).replace("\r", "")


def plain(words):
    """Numbers change by themselves, such as a time or a count, and the page is still the same."""
    return re.sub(r"\d+", "#", re.sub(r"\s+", " ", words)).strip()[:90]


class Thing:
    def __init__(self, node, number, nodes):
        self.node, self.number, self.nodes = node, number, nodes
        self.left, self.top, self.right, self.bottom = node["at"]

    def __getattr__(self, name):
        return self.node.get(name)

    @property
    def own(self):
        return self.node.get("text") or self.node.get("desc") or self.node.get("hint") or ""

    @property
    def width(self):
        return self.right - self.left

    @property
    def height(self):
        return self.bottom - self.top

    @property
    def middle(self):
        return (self.left + self.right) // 2, (self.top + self.bottom) // 2

    @property
    def can(self):
        return [way for way in WAYS if self.node.get(way)]

    @property
    def isSeen(self):
        return not self.node.get("hidden") and self.width > 1 and self.height > 1

    def above(self):
        at = self.node["in"]
        while at >= 0:
            yield self.nodes[at]
            at = self.nodes[at].node["in"]

    @property
    def words(self):
        """Its own name, or what TalkBack puts together from the parts that can't be touched by themselves."""
        if self.own:
            return self.own
        found, inside = [], {self.number}
        for one in self.nodes[self.number + 1:]:
            if one.node["in"] < self.number:
                break
            if one.node["in"] not in inside:
                continue
            if one.can:
                continue
            inside.add(one.number)
            if one.own:
                found.append(one.own)
        return ", ".join(found) or self.node.get("state") or ""

    @property
    def role(self):
        return self.node.get("role") or self.node["class"].rpartition(".")[2]


class Look:
    """What was on the screen at one moment."""

    def __init__(self, said):
        self.windows = sorted(said.get("windows", []), key=lambda one: -one["layer"])
        for window in self.windows:
            window["things"] = things = []
            for number, node in enumerate(window["nodes"]):
                things.append(Thing(node, number, things))
        self.apps = [one for one in self.windows if one["type"] == OF_AN_APP]
        self.top = self.apps[0] if self.apps else None
        self.keyboard = next((one for one in self.windows if one["type"] == KEYBOARD and one["at"][3] - one["at"][1] > 100), None)
        self.isOurs = bool(self.top) and self.top.get("package") == APP
        self.things = [one for one in self.top["things"] if one.isSeen] if self.top else []
        self.texts = [one for one in self.things if one.own]
        self.touched = [one for one in self.things if one.can and not one.off]
        self.names = {plain(one.own) for one in self.texts}
        self.taps = {plain(one.words) for one in self.touched if one.words}
        # Beside the rail of a wide window, the page begins where the rail ends.
        rail = next((one.right + one.left for one in self.touched if one.own == "Menu"), 0) if self.top and self.top["at"][2] > self.top["at"][3] else 0
        titles = [one for one in self.texts if one.own not in ("Menu", "Filter", "Back", "Close") and one.left >= rail]
        first = min(titles, key=lambda one: (one.top // 8, one.left), default=None)
        self.title = plain(first.own) if first else ""

    @property
    def hangs(self):
        return next((one.own for window in self.windows for one in window["things"] if re.search(r"isn.t responding|keeps stopping|has stopped", one.own)), None)

    @property
    def isUnread(self):
        return bool(self.top) and not self.top["nodes"]

    @property
    def loads(self):
        """A wheel turns."""
        return any(one.role == "ProgressBar" and not one.scrolls for one in self.things)

    def elements(self):
        """Each thing that can be touched, by a key that is the same the next time."""
        count, found = {}, {}
        for one in self.touched:
            if one.words:
                name = plain(one.words)
            else:
                name = f"no name, {one.role}"
            key = (name, one.role)
            nth = count[key] = count.get(key, -1) + 1
            found[(name, one.role, nth)] = one
        # The dock is one slider for TalkBack, but a finger can touch each creature on it.
        dock = next((one for one in self.things if one.role == "SeekBar" and one.width > 5 * one.height), None)
        for nth in range(7 if dock else 0):
            part = dock.width / 7
            at = [round(dock.left + nth * part), dock.top, round(dock.left + (nth + 1) * part), dock.bottom]
            found[("place on the dock", "SeekBar", nth)] = Thing({"at": at, "in": -1, "class": "SeekBar", "tap": True, "text": "place on the dock"}, -1, [])
        return found

    def scroller(self, *ways):
        fitting = [one for one in self.things if any(one.node.get(way) for way in ways)]
        return max(fitting, key=lambda one: one.width * one.height, default=None)

    def kept(self):
        return [{key: value for key, value in window.items() if key != "things"} for window in self.windows]


class Phone:
    def __init__(self, folder, grants=()):
        self.folder, self.grants = Path(folder), grants
        self.folder.mkdir(parents=True, exist_ok=True)
        self.eyes = None
        self.density = int(re.findall(r"\d+", shell("wm density"))[-1])
        self.width, self.height = 0, 0
        self.asked = lambda look, number: None

    def dp(self, pixels):
        return pixels * 160 / self.density

    def opens_eyes(self):
        if self.eyes:
            self.eyes.kill()
        self.eyes = subprocess.Popen(
            ["adb", "shell", "CLASSPATH=/data/local/tmp/eyes.dex app_process / Eyes 2>/data/local/tmp/eyes.txt"],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE,
        )
        os.set_blocking(self.eyes.stdout.fileno(), False)
        self.rest = b""
        said = self.line(60)
        if "ready" not in said:
            raise RuntimeError(f"the eyes stay shut: {said} {shell('cat /data/local/tmp/eyes.txt')}")

    def line(self, limit):
        end = time.monotonic() + limit
        while b"\n" not in self.rest:
            left = end - time.monotonic()
            if left <= 0 or self.eyes.poll() is not None:
                return {}
            if select.select([self.eyes.stdout], [], [], min(left, 1))[0]:
                self.rest += self.eyes.stdout.read() or b""
        one, self.rest = self.rest.split(b"\n", 1)
        try:
            return json.loads(one)
        except ValueError:
            return {}

    def look(self):
        for _ in range(3):
            if not self.eyes or self.eyes.poll() is not None:
                self.opens_eyes()
            self.eyes.stdin.write(b"look\n")
            self.eyes.stdin.flush()
            said = self.line(45)
            if "windows" in said:
                now = Look(said)
                if now.windows:
                    self.width, self.height = (max(window["at"][edge] for window in now.windows) for edge in (2, 3))
                return now
            print(f"eyes: {said}", flush=True)
            self.eyes.kill()
            self.eyes = None
        raise RuntimeError("the eyes see nothing")

    def rests(self, limit=5.0):
        """The screen once nothing changes on it any more, or after the limit."""
        end = time.monotonic() + limit
        time.sleep(0.35)
        before = self.look()
        while time.monotonic() < end:
            time.sleep(0.3)
            now = self.look()
            same = now.names == before.names and now.taps == before.taps and now.isOurs == before.isOurs
            before = now
            if same and now.top and not now.isUnread:
                break
        return before

    def tap(self, place):
        shell("input tap {} {}".format(*place))

    def hold(self, place):
        shell("input swipe {0} {1} {0} {1} 900".format(*place))

    def back(self):
        shell("input keyevent KEYCODE_BACK")

    def swipe(self, look, way):
        """Moves the largest list. Way says where the finger wants to see more: down, up, left or right."""
        what = look.scroller(way) or look.scroller("down", "up") if way in ("down", "up") else look.scroller(way) or look.scroller("left", "right")
        left, top, right, bottom = (what.left, what.top, what.right, what.bottom) if what else (0, 0, self.width, self.height)
        if look.keyboard:
            bottom = min(bottom, look.keyboard["at"][1])
        top, bottom = max(top, self.height // 12), min(bottom, self.height * 11 // 12)
        across, along = (left + right) // 2, (top + bottom) // 2
        near, far = top + (bottom - top) // 5, bottom - (bottom - top) // 5
        west, east = left + (right - left) // 6, right - (right - left) // 6
        moves = {"down": (across, far, across, near), "up": (across, near, across, far), "right": (east, along, west, along), "left": (west, along, east, along)}
        shell("input swipe {} {} {} {} 450".format(*moves[way]))

    def turns(self, isOnSide):
        """Android 10 has another name for the command."""
        way = int(isOnSide)
        shell(f"settings put system accelerometer_rotation 0; settings put system user_rotation {way}; wm user-rotation lock {way} || wm set-user-rotation lock {way}")
        time.sleep(1.5)

    def state(self):
        """The process of the app, and how long the list of crashes is."""
        said = shell(f"pidof {APP} | tr ' ' ,; echo; logcat -d -b crash | wc -l").split()
        pid = said[0].split(",")[0] if len(said) > 1 else ""
        return pid, int(said[-1]) if said and said[-1].isdigit() else 0

    def fresh(self):
        """The app as it is for somebody who has just installed it."""
        shell(f"input keyevent KEYCODE_HOME; am force-stop {APP}; pm clear {APP}")
        for grant in self.grants:
            shell(f"pm grant {APP} android.permission.{grant}")
        self.turns(IS_ON_SIDE)
        self.starts()
        if IS_DEMO or IS_FIRST:
            self.waits_for("Get started")
            if IS_FIRST:
                return self.rests()
            # The first page has no button for the demo yet, and only a debug app hears this.
            for _ in range(3):
                shell(f"am broadcast -n {APP}/io.cortexkit.alfonso.PlantReceiver --es do demo")
                time.sleep(3)
        end = time.monotonic() + 120
        passed, home = 0, None
        while time.monotonic() < end:
            now = self.look()
            if now.isOurs and (any(one.words == "Menu" for one in now.texts) or len(now.touched) > 6 and not IS_DEMO):
                # It's there for a moment before the first question lies over it.
                home = home or time.monotonic()
                if time.monotonic() - home > (1.5 if passed else 10):
                    return self.rests()
            else:
                home = None
            # Before the home page come questions that a person can put off.
            later = next((one for one in now.touched if one.words in ("Later", "Not now")), None) if now.isOurs else None
            if later:
                now = self.rests()
                self.asked(now, passed)
                passed += 1
                self.tap(later.middle)
                time.sleep(1.5)
            time.sleep(0.5)
        self.shot().save(self.folder / "never-came.png")
        raise Gone(f"the home page never came, but {sorted(one.own for one in now.texts)}")

    def waits_for(self, words):
        end = time.monotonic() + 90
        while time.monotonic() < end:
            now = self.look()
            if now.isOurs and self.finds(words, now):
                return now
            time.sleep(0.5)
        self.shot().save(self.folder / "never-came.png")
        raise Gone(f"{words!r} never came, but {sorted(one.own for one in now.texts)}")

    def starts(self):
        return shell(f"am start -W -a android.intent.action.MAIN -c android.intent.category.LAUNCHER -f 0x10200000 -n {SCREEN}")

    def shot(self):
        raw = subprocess.run(["adb", "exec-out", "screencap", "-p"], capture_output=True, timeout=60).stdout
        # Some phones print a warning before the picture.
        return Image.open(io.BytesIO(raw[raw.index(b"\x89PNG"):])).convert("RGB")

    def finds(self, words, look=None, exact=False):
        """For a person's steps: something with these words, and what can be touched goes first."""
        look = look or self.look()
        tries = [lambda said: said == words] + ([] if exact else [lambda said: said.startswith(words), lambda said: words in said])
        for fits in tries:
            for among in (look.touched, look.texts):
                for one in among:
                    if fits(one.words) or fits(one.own):
                        return one
        return None
