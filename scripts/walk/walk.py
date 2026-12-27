#!/usr/bin/env python3
"""Touches everything in the app on one simulated phone, one thing after the other, and writes down what was there.

    scripts/walk/walk.py walk FOLDER MINUTES [PERMISSION…]   goes through the app by itself
    scripts/walk/walk.py again FOLDER PHONE                  does the steps of scripts/walk/again.json for this phone, each twice

A page is known by the names on it. From each page, everything that can be touched is touched once; a name that was touched on other pages
already comes later, so that the time goes to what is new. After each new page, Back has to lead to where it was opened.
"""
import json
import re
import sys
import time
from pathlib import Path

from PIL import Image, ImageDraw

sys.path.insert(0, str(Path(__file__).parent))
from phone import IS_ON_SIDE, NAME, OF_ANDROID, Gone, Phone, plain, shell

# They end the demo or take something away. The walk begins anew after them, so they come late.
LATE = re.compile(r"sign out|delete|remove|end the demo|leave|exit|unpair|adjourn|crash|restart|clear", re.I)
TYPED = "Kite"
SCREENS_DOWN, SCREENS_UP = 8, 3
# On these ones each new page is turned on its side and back.
TURNS = NAME in ("demo-plain", "demo-ten", "first-plain", "first-ten")


class Page:
    def __init__(self, number, look, path):
        self.number, self.title, self.path = number, look.title, path
        self.names, self.taps = set(look.names), set(look.taps)
        self.elements, self.pictures, self.reached, self.lost = {}, [], [], None

    def fits(self, look):
        """How much of the screen belongs to this page, or 0 when it's another one."""
        if not look.names:
            return 0
        if len(look.taps - self.taps) >= 3:
            return 0
        part = len(look.names & self.names) / len(look.names)
        return part if part >= (0.55 if look.title == self.title else 0.85) else 0

    def grows(self, look):
        self.names |= look.names
        self.taps |= look.taps


class Walk:
    def __init__(self, phone, minutes):
        self.phone, self.end = phone, time.monotonic() + minutes * 60
        self.began = time.monotonic()
        self.pages, self.issues, self.outside, self.log = [], [], [], []
        self.touched, self.route = {}, []
        # What an earlier walk on this phone has touched comes later.
        before = Path(__file__).parent / "before" / f"{NAME}.json"
        self.before = set(json.loads(before.read_text())) if before.exists() else set()
        self.pid, self.crashes = "", 0
        self.said = set()
        self.starts = 0
        self.slow = set()
        self.large = set()
        phone.asked = self.asked

    def asked(self, look, number):
        """A question before the home page."""
        if self.starts:
            return
        name = f"000-0{number}"
        self.picture(name, look)
        self.note(f"FIRST {look.title!r}")
        self.judges(look, Page(-1 - number, look, []), name, True)

    # What is written down

    def note(self, words):
        line = f"{time.monotonic() - self.began:6.0f} s  {words}"
        self.log.append(line)
        print(line, flush=True)

    def picture(self, name, look):
        shot = self.phone.shot()
        (self.phone.folder / "full").mkdir(exist_ok=True)
        shot.save(self.phone.folder / "full" / f"{name}.png", compress_level=1)
        (self.phone.folder / "seen").mkdir(exist_ok=True)
        (self.phone.folder / "seen" / f"{name}.json").write_text(json.dumps(look.kept(), ensure_ascii=False))

    def issue(self, kind, what, page, look, picture=None, **more):
        """Once for each page. The first one of a kind has a picture."""
        key = (kind, plain(what), page.title if page else "")
        if key in self.said:
            return
        self.said.add(key)
        number = len(self.issues)
        if picture is None:
            picture = f"issue-{number:03}"
            self.picture(picture, look)
        self.issues.append(dict(kind=kind, what=what, page=page.number if page else None, title=page.title if page else "", picture=picture, path=[self.told(step) for step in (page.path if page else [])], **more))
        self.note(f"ISSUE {kind}: {what!r} on {page.title if page else '?'!r} {more or ''}")

    @staticmethod
    def told(step):
        way, key = step
        return f"{way} {key[0]!r}" + (f" ({key[2] + 1}.)" if key[2] else "")

    # What can be judged without a person

    def judges(self, look, page, picture, isEnd):
        phone = self.phone
        bars = [one["at"] for one in look.windows if one["type"] == OF_ANDROID and one["at"][3] - one["at"][1] < phone.height // 5 and one["at"][2] - one["at"][0] > phone.width // 2]
        keyboard = look.keyboard["at"][1] if look.keyboard else None
        window = look.top["at"]
        for one in look.touched:
            around = [up for up in one.above() if any(up.node.get(way) for way in ("scrolls", "down", "up", "left", "right"))]
            isCut = any(one.left <= up.left + 2 and up.left > 0 or one.right >= up.right - 2 and up.right < window[2] or one.top <= up.top + 2 or one.bottom >= up.bottom - 2 for up in around)
            isAtEdge = one.top <= window[1] + 1 or one.bottom >= window[3] - 1 or one.left <= window[0] and around or one.right >= window[2] and around
            place = f"{phone.dp(one.left):.0f},{phone.dp(one.top):.0f} {phone.dp(one.width):.0f}×{phone.dp(one.height):.0f} dp"
            if not one.words and one.important:
                self.issue("no name", f"{one.role} at {place}", page, look, picture)
            isSmall = min(phone.dp(one.width), phone.dp(one.height)) < 47.4
            if not isSmall:
                self.large.add(plain(one.words))
            if isSmall and not isCut and not isAtEdge:
                self.issue("small", one.words or one.role, page, look, picture, place=place)
            across, along = one.middle
            isLoose = not around or isEnd
            if isLoose and any(left <= across < right and top <= along < bottom for left, top, right, bottom in bars):
                self.issue("under a system bar", one.words or one.role, page, look, picture, place=place)
            if keyboard and along > keyboard and (one.focused or not around):
                self.issue("under the keyboard", one.words or one.role, page, look, picture, place=place)
        leaves = [one for one in look.things if one.text and not any(other.text and other.node["in"] == one.number for other in look.things)]
        for one in leaves:
            if one.right > window[2] + 1 or one.left < window[0] - 1:
                self.issue("outside", one.own, page, look, picture, place=str(one.node["at"]))
        for number, one in enumerate(leaves):
            for other in leaves[number + 1:]:
                wide = min(one.right, other.right) - max(one.left, other.left)
                high = min(one.bottom, other.bottom) - max(one.top, other.top)
                if wide <= 0 or high <= 0 or phone.dp(min(wide, high)) < 5:
                    continue
                if wide * high > 0.3 * min(one.width * one.height, other.width * other.height) and other not in one.above() and one not in other.above():
                    self.issue("over each other", f"{one.own[:60]} | {other.own[:60]}", page, look, picture, places=f"{one.node['at']} {other.node['at']}")

    def lives(self, step, page, look):
        """Whether the app is still the same process."""
        pid, crashes = self.phone.state()
        isWell = pid == self.pid and crashes <= self.crashes and not look.hangs
        if not isWell:
            crash = "\n".join(shell("logcat -d -b crash").splitlines()[self.crashes:]) if crashes > self.crashes else ""
            why = look.hangs or ("crash" if crash else f"the process {self.pid} is {pid or 'gone'}")
            self.issue("ends", f"{why} after {self.told(step)}", page, look, crash=crash[:6000], last=self.log[-8:])
            shell("logcat -b crash -c")
            self.crashes = 0
        return isWell

    # Where it is

    def which(self, look):
        fitting = [(page.fits(look), -page.number, page) for page in self.pages]
        best = max(fitting, key=lambda one: one[:2], default=None)
        return best[2] if best and best[0] else None

    def starts_anew(self):
        look = self.phone.fresh()
        self.starts += 1
        self.pid, self.crashes = self.phone.state()
        self.route = []
        if IS_ON_SIDE and self.phone.width < self.phone.height:
            self.note("NOT ON ITS SIDE")
        page = self.which(look)
        if page is None:
            page = self.meets(look, [])
            look = self.phone.look()
        self.route = [page]
        return look

    def meets(self, look, path):
        """A page that was never there before: every part of it is looked at once."""
        phone = self.phone
        if len(look.texts) < 3:
            end = time.monotonic() + 30
            while len(look.texts) < 3 and time.monotonic() < end and look.isOurs:
                time.sleep(1)
                look = phone.rests()
        page = Page(len(self.pages), look, path)
        self.pages.append(page)
        name = f"{page.number:03}"
        self.note(f"PAGE {name} {page.title!r} by {[self.told(step) for step in path]}")
        self.picture(name, look)
        page.pictures.append(name)
        if len(look.texts) < 3:
            self.issue("empty for 30 s", page.title, page, look, name)
        first = look
        self.takes(page, look)
        moved = 0
        ways = [("down", SCREENS_DOWN)] if first.scroller("down") else [("up", SCREENS_UP)] if first.scroller("up") else []
        self.judges(look, page, name, not first.scroller("down"))
        for way, most in ways:
            while moved < most and look.scroller(way) and not look.keyboard:
                phone.swipe(look, way)
                now = phone.rests(3)
                if not now.isOurs or now.names == look.names and now.taps == look.taps:
                    look = now
                    break
                look = now
                moved += 1
                part = f"{name}-{moved}"
                self.picture(part, look)
                page.pictures.append(part)
                self.takes(page, look)
                self.judges(look, page, part, not look.scroller("down"))
            # Only as far as there is something: more of it would drag a sheet away.
            other = "up" if way == "down" else "down"
            for _ in range(moved + 3):
                look = phone.rests(2)
                if not look.scroller(other) or not page.fits(look):
                    break
                phone.swipe(look, other)
        return page

    def takes(self, page, look):
        page.grows(look)
        seen = look.elements()
        for number, (key, one) in enumerate(seen.items()):
            for way in ("edit", "tap", "hold"):
                if one.node.get(way) or way == "tap" and one.check:
                    if way == "tap" and one.edit:
                        continue
                    page.elements.setdefault((way, key), dict(late=bool(LATE.search(key[0])), nth=len(page.elements), did=None))
        if look.scroller("left", "right"):
            for way in ("left", "right"):
                page.elements.setdefault((way, ("the page", "swipe", 0)), dict(late=False, nth=len(page.elements), did=None))

    # Going there

    def reaches(self, step, look=None):
        """Finds the thing of a step on the page, and scrolls for it."""
        way, key = step
        look = look or self.phone.rests(3)
        if way in ("left", "right"):
            return look, None
        for direction in ("here", "down", "up"):
            for _ in range(SCREENS_DOWN + 2):
                one = look.elements().get(key)
                if one:
                    x, y = one.middle
                    if look.keyboard and y > look.keyboard["at"][1]:
                        self.phone.back()
                        look = self.phone.rests(3)
                        continue
                    return look, one
                if direction == "here" or not look.scroller(direction):
                    break
                self.phone.swipe(look, direction)
                now = self.phone.rests(2)
                if now.names == look.names:
                    break
                look = now
        raise Gone(f"not there any more: {self.told(step)}")

    def does(self, step, look=None):
        look, one = self.reaches(step, look)
        way = step[0]
        if way in ("left", "right"):
            self.phone.swipe(look, way)
        elif way == "hold":
            self.phone.hold(one.middle)
        else:
            self.phone.tap(one.middle)
            if way == "edit":
                time.sleep(1.2)
                shell(f"input text {TYPED}")
        now = self.phone.rests()
        if now.isUnread:
            end = time.monotonic() + 15
            while now.isUnread and time.monotonic() < end:
                time.sleep(1)
                now = self.phone.look()
            if now.isUnread:
                self.issue("hangs for 15 s", self.told(step), self.route[-1] if self.route else None, now)
        return self.waits(now, step)

    def waits(self, look, step):
        """A page that is still loading gets thirty seconds. After that a person has gone."""
        end = time.monotonic() + (30 if look.title not in self.slow else 2)
        while look.isOurs and look.loads and time.monotonic() < end:
            time.sleep(0.7)
            look = self.phone.look()
        if look.isOurs and look.loads and look.title not in self.slow:
            self.slow.add(look.title)
            self.issue("a wheel for 30 s", self.told(step), self.which(look) or self.route[-1] if self.route else None, look, on=look.title)
        return look

    def comes_back(self, page):
        """Back, until this page of the route is there again."""
        for _ in range(len(self.route) + 2):
            here = self.which(self.phone.rests(3))
            if here is page:
                if page in self.route:
                    del self.route[self.route.index(page) + 1:]
                return True
            if here is not None and here not in self.route or here is self.pages[0]:
                return False
            self.phone.back()
            if not self.phone.rests(3).isOurs:
                self.phone.starts()
                return False
        return False

    def goes(self, page):
        if self.route and self.route[-1] is page:
            look = self.phone.rests(3)
            if self.which(look) is page:
                return look
        if page in self.route and self.comes_back(page):
            return
        parent = page.path and next((one for one in self.route if one.path == page.path[:-1]), None)
        if parent and (self.route[-1] is parent or self.comes_back(parent)):
            try:
                if self.which(self.does(page.path[-1])) is page:
                    self.route.append(page)
                    return
            except Gone:
                pass
        self.starts_anew()
        if not page.path:
            return
        for step in page.path:
            look = self.does(step)
            here = self.which(look)
            if here and here not in self.route:
                self.route.append(here)
        if here is not page:
            raise Gone(f"the same steps lead to {here.title if here else look.title!r}")

    def back_leads(self, page, before, step):
        """After a new page: does Back lead to where it was opened?"""
        look = self.phone.rests(2)
        if look.keyboard:
            self.phone.back()
            look = self.phone.rests(2)
        if self.which(look) is not page:
            self.note(f"{page.title!r} was gone before Back")
            self.route = []
            return
        self.phone.back()
        look = self.phone.rests(4)
        here = self.which(look)
        if here is not before:
            time.sleep(1.5)
            look = self.phone.rests(3)
            here = self.which(look)
        if here is before:
            del self.route[self.route.index(before) + 1:]
            return
        if page.title != before.title:
            where = "out of the app" if not look.isOurs else repr(here.title if here else look.title)
            self.issue("Back", f"from {page.title!r}, opened by {self.told(step)} on {before.title!r}, leads to {where}", page, look)
        if not look.isOurs:
            self.phone.starts()
        self.route = []

    def turned(self, page, step):
        """The phone is turned on its side and back, and the page has to be there both times with what stood on it."""
        before = self.phone.rests(2)
        if self.which(before) is not page:
            return
        self.phone.turns(True)
        look = self.phone.rests()
        name = f"{page.number:03}-turned"
        self.picture(name, look)
        page.pictures.append(name)
        if look.isOurs and not self.which(look) and not look.names & before.names:
            self.issue("turning", f"shows {look.title!r} instead", page, look, name)
        self.phone.turns(False)
        look = self.phone.rests()
        if self.which(look) is not page:
            self.issue("turning back", f"shows {look.title!r} instead", page, look)
        self.lives(step, page, look)

    def next(self):
        best = None
        for page in self.pages:
            if page.lost:
                continue
            far = 0 if self.route and self.route[-1] is page else 1.5 if page in self.route else 4
            for step, about in page.elements.items():
                if about["did"]:
                    continue
                way, key = step
                times = self.touched.get((way, key[0], key[1]), 0)
                cost = len(page.path) + far + min(times * 3, 30) + 8 * (f"{way} {key[0]!r}" in self.before) + 25 * about["late"] + {"tap": 0, "edit": 1, "hold": 2}.get(way, 3) + min(max(0, about["nth"] - 10) * 0.4, 12) + 6 * bool(about.get("missed"))
                if best is None or cost < best[0]:
                    best = cost, page, step
        return best

    def goes_on(self):
        chosen = self.next()
        if chosen is None:
            return False
        _, page, step = chosen
        about = page.elements[step]
        way, key = step
        try:
            if about.get("missed"):
                self.route = []
            now = self.goes(page)
        except Gone as e:
            page.tries = getattr(page, "tries", 0) + 1
            self.note(f"can't come back to {page.number:03} {page.title!r}: {e}")
            self.route = []
            if page.tries > 1:
                page.lost = str(e)
            return True
        named = (way, key[0], key[1])
        self.touched[named] = self.touched.get(named, 0) + 1
        try:
            look = self.does(step, now)
        except Gone as e:
            # Something that was touched before has changed the page. Once more, from the beginning.
            if about.get("missed"):
                about["did"] = str(e)
            about["missed"] = True
            return True
        about["did"] = "nothing new"
        if not self.lives(step, page, look):
            about["did"] = "the app ended"
            self.route = []
            return True
        if not look.isOurs:
            what = f"{look.top.get('package') if look.top else None} {look.title!r}"
            about["did"] = f"leads out of the app: {what}"
            self.outside.append(dict(page=page.number, title=page.title, step=self.told(step), to=what))
            self.note(f"OUT {self.told(step)} on {page.title!r} leads to {what}")
            self.picture(f"out-{len(self.outside):03}", look)
            refuse = next((one for one in look.touched if re.search(r"^(Don.t allow|Deny|Cancel)$", one.words, re.I)), None)
            if refuse:
                self.phone.tap(refuse.middle)
            for _ in range(3):
                if self.phone.rests(2).isOurs:
                    break
                self.phone.back()
            else:
                self.phone.starts()
            if self.which(self.phone.rests(3)) is not page:
                self.route = []
            return True
        here = self.which(look)
        if here is None:
            here = self.meets(look, page.path + [step])
            about["did"] = f"opens {here.number:03}"
            self.route.append(here)
            self.lives(step, here, self.phone.look())
            if TURNS:
                self.turned(here, step)
            self.back_leads(here, page, step)
        elif here is page:
            fresh = look.names - page.names
            if len(fresh) > 1:
                about["did"] = "changes the page"
                name = f"{page.number:03}-{chr(97 + len(page.reached) % 26)}{len(page.reached) // 26 or ''}"
                page.reached.append(self.told(step))
                self.picture(name, look)
                page.pictures.append(name)
                self.judges(look, page, name, not look.scroller("down"))
                self.takes(page, look)
        else:
            about["did"] = f"opens {here.number:03}"
            if here in self.route:
                del self.route[self.route.index(here) + 1:]
            else:
                self.route.append(here)
        return True

    def goes_through(self):
        failures = 0
        self.starts_anew()
        while time.monotonic() < self.end:
            try:
                if not self.goes_on():
                    self.note("everything was touched")
                    break
                failures = 0
            except (Gone, RuntimeError, ValueError, OSError) as e:
                failures += 1
                self.note(f"stumbles: {type(e).__name__} {e}")
                self.route = []
                if failures > 6:
                    raise

    def ends(self):
        folder = self.phone.folder
        # What TalkBack says of a thing shrinks for as long as something scrolls below it. Whatever was large once is large.
        self.issues = [one for one in self.issues if one["kind"] != "small" or plain(one["what"]) not in self.large]
        expected = [line.strip() for line in (Path(__file__).parent / "pages.txt").read_text().splitlines() if line.strip()]
        missing = [one for one in expected if not any(re.search(one, page.title) for page in self.pages)]
        pages = []
        for page in self.pages:
            left = [self.told(step) for step, about in page.elements.items() if not about["did"]]
            pages.append(dict(number=page.number, title=page.title, path=[self.told(step) for step in page.path], pictures=page.pictures, lost=page.lost, changes=page.reached,
                              touched={self.told(step): about["did"] for step, about in page.elements.items() if about["did"]}, untouched=left))
        report = dict(pages=pages, issues=self.issues, outside=self.outside, missing=missing, log=self.log)
        (folder / "report.json").write_text(json.dumps(report, ensure_ascii=False, indent=1))
        done, all_ = sum(len(one["touched"]) for one in pages), sum(len(one["touched"]) + len(one["untouched"]) for one in pages)
        print(f"\n===== {len(pages)} pages, {done} of {all_} things touched, {len(self.issues)} issues, {len(self.outside)} ways out")
        for one in self.issues:
            print(f"{one['kind']:20} {one['title'][:40]!r} {one['what'][:160]!r} {one.get('place', '')} [{one['picture']}]")
        print("NOT REACHED: " + ", ".join(missing))
        for one in pages:
            if one["lost"]:
                print(f"LOST {one['number']:03} {one['title']!r}: {one['lost']}")
        sheets(folder)


def sheets(folder):
    """Many pictures on one, in the order of the pages."""
    files = sorted((folder / "full").glob("[0-9o]*.png"), key=lambda file: file.stem)
    if not files:
        return
    wide, high = Image.open(files[0]).size
    columns, rows = (4, 2) if wide < high else (2, 3)
    width = 390 if wide < high else 780
    height = round(width * high / wide)
    (folder / "sheets").mkdir(exist_ok=True)
    for begin in range(0, len(files), columns * rows):
        sheet = Image.new("RGB", (columns * (width + 8), rows * (height + 22)), "#7a7a9a")
        draw = ImageDraw.Draw(sheet)
        for number, file in enumerate(files[begin:begin + columns * rows]):
            left, top = number % columns * (width + 8), number // columns * (height + 22)
            shot = Image.open(file)
            shot.thumbnail((width, height), Image.LANCZOS)
            draw.text((left + 4, top + 4), file.stem, fill="white")
            sheet.paste(shot, (left, top + 20))
        sheet.save(folder / "sheets" / f"{begin // (columns * rows):03}.webp", quality=72, method=4)


def again(folder, which):
    """Each step: {"tap": words}, {"hold": words}, {"type": text}, {"scroll": way}, {"back": times}, {"wait": seconds}, {"shell": command}, {"picture": name}."""
    phone = Phone(folder)
    recipes = [one for one in json.loads((Path(__file__).parent / "again.json").read_text()) if which in one["phones"]]
    for recipe in recipes:
        for time_ in (1, 2):
            name = f"{recipe['id']}-{which}-{time_}"
            print(f"===== {name}", flush=True)
            phone.grants = recipe.get("grants", ())
            try:
                phone.fresh()
                pid, crashes = phone.state()
                for number, step in enumerate(recipe["steps"]):
                    does_again(phone, step, f"{name}-{number:02}")
                look = phone.rests()
                now, more = phone.state()
                keeps(phone, look, f"{name}-end")
                print(f"RESULT {name}: process {pid} -> {now}, {more - crashes} new lines of crashes, on the screen: {sorted(one.own[:80] for one in look.texts)}", flush=True)
                if more > crashes:
                    print(shell("logcat -d -b crash")[-5000:])
            except (Gone, RuntimeError, ValueError, OSError) as e:
                print(f"RESULT {name}: COULD NOT: {e}", flush=True)
                keeps(phone, phone.look(), f"{name}-stuck")
            finally:
                # Else a phone that is full or has no internet would spoil the next try.
                shell(recipe.get("after", "true"))


def does_again(phone, step, name):
    (what, words), = step.items()
    if what == "picture":
        return keeps(phone, phone.rests(), f"{name}-{words}")
    if what == "wait":
        return time.sleep(words)
    if what == "shell":
        return print(shell(words))
    if what == "keys":
        # Tab until the focus is there. An empty word only says where it is.
        for number in range(25 if words else 1):
            if words:
                shell("input keyevent KEYCODE_TAB")
                time.sleep(0.5)
            at = [one.words[:60] for one in phone.look().things if one.focused]
            if not words or at and words in at[-1]:
                return print(f"  FOCUS {name}: after {number + bool(words)} times Tab at {at[-1:] or 'NOTHING'}", flush=True)
        raise Gone(f"Tab never comes to {words!r}")
    if what == "often":
        return often(phone, name, **words)
    if what == "back":
        for _ in range(words):
            phone.back()
            phone.rests(3)
        return None
    if what == "turn":
        phone.turns(words)
        return phone.rests()
    if what == "choose":
        return print(shell(f"am broadcast -n io.cortexkit.alfonso.debug/io.cortexkit.alfonso.PlantReceiver --es do choose --es text {words}"))
    if what == "type":
        shell("input text " + words.replace(" ", "%s"))
        return phone.rests(3)
    if what == "scroll":
        phone.swipe(phone.rests(3), words)
        return phone.rests(3)
    if what == "at":
        phone.tap([round(value) for value in (words[0] * phone.width, words[1] * phone.height)])
        return phone.rests()
    look = phone.rests(3)
    for way in ("here", "down", "up"):
        for _ in range(70):
            one = phone.finds(words, look)
            if one:
                (phone.hold if what == "hold" else phone.tap)(one.middle)
                return phone.rests()
            if way == "here":
                break
            phone.swipe(look, way)
            now = phone.rests(2)
            if now.names == look.names:
                break
            look = now
    raise Gone(f"{words!r} isn't there, but {sorted(look.names)[:60]}")


def often(phone, name, tap, sees, times):
    """Opens the same thing many times, and counts how often something is there that has to come by itself."""
    came = []
    for number in range(times):
        does_again(phone, {"tap": tap}, name)
        begin, took = time.monotonic(), None
        while took is None and time.monotonic() - begin < 10:
            if phone.finds(sees, phone.look(), exact=True):
                took = round(time.monotonic() - begin, 1)
        if took is None:
            keeps(phone, phone.look(), f"{name}-{number}-missing")
            print(f"MISSING {name} {number}", flush=True)
            time.sleep(25)
            took = "later" if phone.finds(sees, phone.look(), exact=True) else "never"
            print(shell("logcat -d -v time -s alfonso-core | tail -25"), flush=True)
            # Coming back to the front makes the app ask the computer once more.
            shell("input keyevent KEYCODE_HOME")
            time.sleep(4)
            phone.starts()
            time.sleep(4)
            keeps(phone, phone.look(), f"{name}-{number}-came-back")
            print(f"AFTER COMING BACK {name} {number}: {bool(phone.finds(sees, phone.look(), exact=True))}", flush=True)
        came.append(took)
        phone.back()
        phone.rests(3)
    print(f"OFTEN {name}: {sees!r} came after {came} s", flush=True)


def keeps(phone, look, name):
    shot = phone.shot()
    # Small, because many of them are fetched.
    shot.convert("RGB").resize((shot.width // 2, shot.height // 2), Image.LANCZOS).save(phone.folder / f"{name}.webp", quality=78, method=4)
    (phone.folder / f"{name}.json").write_text(json.dumps(look.kept(), ensure_ascii=False))


def main():
    if len(sys.argv) < 4:
        sys.exit(__doc__)
    folder = Path(sys.argv[2])
    if sys.argv[1] == "again":
        return again(folder, sys.argv[3])
    walk = Walk(Phone(folder, sys.argv[4:]), float(sys.argv[3]))
    try:
        walk.goes_through()
    finally:
        walk.ends()


if __name__ == "__main__":
    main()
