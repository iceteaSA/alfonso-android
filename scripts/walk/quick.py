"""Opens and closes one thing many times, faster than a person reads, and looks whether it is whole each time.

    quick.py FOLDER PHONE

quick.json has the steps to a page, and what is opened there. The first opening is slow and says what has to be there. The same number of a recipe
gives the same waits, so that a run can be done again.
"""
import json
import random
import re
import sys
import time
from pathlib import Path

from ends import pair
from phone import Gone, Phone, plain, shell
from walk import does_again

TIMES = 20
# In seconds, between a tap and the way back. A sheet needs 0.25 to come, and "input" itself takes about 0.1.
WAITS = (0, 0.05, 0.1, 0.15, 0.2, 0.3, 0.5)


def whole(look):
    """What can be touched, and the names of sheets. Words change by themselves, and buttons don't."""
    taps = {plain(one.words) for one in look.things if one.can and one.words}
    return taps, sorted(one.node["pane"] for one in look.things if one.node.get("pane"))


def settles(phone, wanted, limit=9):
    """Until it is as wanted, or for as long as a patient person waits."""
    end = time.monotonic() + limit
    while True:
        now = phone.look()
        taps, panes = whole(now)
        missing, over = wanted[0] - taps, panes != wanted[1]
        if now.isOurs and not missing and not over and not now.loads:
            return None, now
        if time.monotonic() > end:
            return {"missing": sorted(missing)[:12], "panes": panes, "wheel": now.loads, "ours": now.isOurs, "title": now.title}, now
        time.sleep(0.4)


class Quick:
    def __init__(self, phone, recipe, name):
        self.phone, self.recipe, self.name = phone, recipe, name
        self.waits = random.Random(name)
        self.faults, self.pictures = [], 0

    def begins(self):
        self.phone.fresh()
        for number, step in enumerate(self.recipe["steps"]):
            does_again(self.phone, step, f"{self.name}-{number:02}")
        look = self.phone.rests()
        self.below = whole(look)
        self.first = self.phone.shot()
        thing = self.phone.finds(self.recipe["opens"], look)
        if not thing:
            raise Gone(f"{self.recipe['opens']!r} isn't there, but {sorted(look.names)[:50]}")
        self.at = thing.middle
        self.phone.tap(self.at)
        time.sleep(4)
        look = self.phone.rests()
        self.there = whole(look)
        self.good = self.phone.shot()
        if self.there == self.below:
            raise Gone(f"{self.recipe['opens']!r} opens nothing")
        print(f"  opens {self.there[1]}: {sorted(self.there[0] - self.below[0])[:25]}", flush=True)
        self.phone.back()
        fault, _ = settles(self.phone, self.below)
        if fault:
            raise Gone(f"back doesn't lead to the page below: {fault}")

    def says(self, number, what, fault, waits):
        self.faults.append({"number": number, "what": what, "waits": waits, **fault})
        print(f"  FAULT {self.name} {number} {what}, waits {waits}: {fault}", flush=True)
        if self.pictures < 4:
            self.pictures += 1
            pair(self.good if "open" in what else self.first, self.phone.shot(), self.phone.folder / "sheets" / f"{self.name}-{number}-{what.replace(' ', '-')}.webp")

    def goes(self, number):
        """Opens, closes and opens again. Back can come before the sheet does, and then leads one page further, which is right."""
        one, two = self.waits.choice(WAITS), self.waits.choice(WAITS)
        tap = "input tap {} {}".format(*self.at)
        shell(f"{tap}; sleep {one}; input keyevent KEYCODE_BACK; sleep {two}; {tap}")
        fault, look = settles(self.phone, self.there)
        if fault:
            stands = whole(look)
            if not look.isOurs or not self.there[0] & (stands[0] - self.below[0]) and not fault["wheel"]:
                return False
            self.says(number, "open", fault, (one, two))
        self.phone.back()
        fault, look = settles(self.phone, self.below)
        if fault and look.isOurs:
            self.says(number, "after back", fault, (one, two))
        return not fault

    def runs(self):
        self.begins()
        done, away, crashes = 0, 0, self.phone.state()[1]
        for number in range(TIMES):
            faults = len(self.faults)
            if not self.goes(number):
                away += 1
                if number < TIMES - 1:
                    self.begins()
            elif len(self.faults) == faults:
                done += 1
        more = self.phone.state()[1] - crashes
        print(f"RESULT {self.name}: {done} of {TIMES} whole, {len(self.faults)} faults, {away} times on another page, {more} new lines of crashes", flush=True)
        if more:
            print(shell("logcat -d -b crash")[-4000:], flush=True)
        return {"name": self.name, "whole": done, "away": away, "faults": self.faults, "crashes": more}


def main():
    folder, which = Path(sys.argv[1]), sys.argv[2]
    phone, report = Phone(folder), []
    for recipe in json.loads((Path(__file__).parent / "quick.json").read_text()):
        if which not in recipe["phones"]:
            continue
        name = f"{recipe['id']}-{which}"
        print(f"===== {name}", flush=True)
        try:
            report.append(Quick(phone, recipe, name).runs())
        except (Gone, RuntimeError, ValueError, OSError) as e:
            print(f"RESULT {name}: COULD NOT: {re.sub(chr(10), ' ', str(e))[:1500]}", flush=True)
            shot = phone.shot()
            pair(shot, shot, folder / "sheets" / f"{name}-stuck.webp")
        (folder / "report.json").write_text(json.dumps(report, ensure_ascii=False))


if __name__ == "__main__":
    main()
