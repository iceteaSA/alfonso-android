"""Goes through a page with Tab alone, and reads what TalkBack would say there.

    keys.py FOLDER PHONE

keys.json has the steps to each page. With "enter", Enter is pressed when Tab has led to something that can't be found on the screen.
"""
import json
import re
import sys
import time
from pathlib import Path

from PIL import ImageChops

from ends import pair
from phone import Gone, Phone, plain, shell
from walk import does_again

MOST = 70
ONLY_A_ROLE = {"button", "image", "switch", "checkbox", "tab", "icon", "row", "item", "unlabelled", "unlabeled"}


def told(one):
    return f"{one.words[:60] or 'NO NAME'} ({one.role})"


def place(one):
    return tuple(one.node["at"])


def heard(look):
    """What somebody who only hears the page would miss."""
    says = []
    for one in look.things:
        if not one.can or not one.important:
            continue
        name = plain(one.words)
        if not name:
            says.append(f"no name: {one.role} at {place(one)}")
        elif name.lower() in ONLY_A_ROLE:
            says.append(f"only a role: {name!r} at {place(one)}")
        if one.check and "checked" not in one.node and not one.state and one.role not in ("RadioButton", "CheckBox", "Switch"):
            says.append(f"can be checked, and says no state: {told(one)}")
    order = [one for one in look.things if one.own and one.important and not one.off]
    for before, now in zip(order, order[1:]):
        # A step far up in the same column is a jump. To the top of the next column is none.
        if now.bottom < before.top - 200 and now.left < before.right and before.left < now.right:
            says.append(f"jumps up from {told(before)} to {told(now)}")
    return says


def mark(phone, one, without):
    """How much darker or lighter the place of the focus is than without it, from 0 to 255."""
    left, top, right, bottom = place(one)
    area = (max(left, 0), max(top, 0), min(right, phone.width), min(bottom, phone.height))
    if area[2] - area[0] < 4 or area[3] - area[1] < 4:
        return None
    differs = ImageChops.difference(phone.shot().crop(area), without.crop(area)).convert("L")
    return differs.getextrema()[1]


def goes(phone, recipe, name):
    phone.fresh()
    for number, step in enumerate(recipe["steps"]):
        does_again(phone, step, f"{name}-{number:02}")
    look, without = phone.rests(), phone.shot()
    for one in heard(look):
        print(f"  HEARD {one}", flush=True)
    wanted = {told(one): one for one in look.touched if one.words}
    reached, lost, marks, first = [], [], {}, None
    for number in range(MOST):
        shell("input keyevent KEYCODE_TAB")
        time.sleep(0.35)
        now = phone.look()
        if not now.isOurs:
            print(f"  LEFT the app after {number + 1} times Tab", flush=True)
            break
        at = [one for one in now.things if one.focused]
        # A list and what is in it can both say it. The innermost is meant.
        one = at[-1] if at else None
        if one is None:
            lost.append(number + 1)
            if len(lost) == 1:
                pair(without, phone.shot(), phone.folder / "sheets" / f"{name}-nowhere.webp")
                if recipe.get("enter"):
                    before = now
                    shell("input keyevent KEYCODE_ENTER")
                    after = phone.rests()
                    print(f"  ENTER on nothing that can be seen: {before.title!r} -> {after.title!r}, gone {sorted(before.names - after.names)[:12]}, new {sorted(after.names - before.names)[:12]}", flush=True)
                    pair(without, phone.shot(), phone.folder / "sheets" / f"{name}-entered.webp")
                    break
            continue
        key = (told(one), place(one))
        if first is None:
            first = key
        elif key == first and len(reached) > 1:
            break
        if told(one) not in reached:
            reached.append(told(one))
            if now.names == look.names and len(marks) < 12:
                marks[told(one)] = mark(phone, one, without)
    missed = [one for one in wanted if one not in reached]
    print(f"RESULT {name}: {len(reached)} reached with Tab, nowhere {len(lost)} times {lost[:12]}, {len(missed)} of {len(wanted)} not reached", flush=True)
    print(f"  order {reached[:30]}\n  missed {missed[:30]}\n  marks {marks}", flush=True)
    pair(without, phone.shot(), phone.folder / "sheets" / f"{name}-last.webp")
    title = phone.rests().title
    shell("input keyevent KEYCODE_ESCAPE")
    print(f"  ESCAPE: {title!r} -> {phone.rests().title!r}", flush=True)
    return {"name": name, "reached": reached, "missed": missed, "lost": lost, "marks": marks, "heard": heard(look)}


def presses(phone, recipe, name, times):
    """What Enter does after so many times Tab, each time from the start. Who only looks at the screen can't know it when the focus isn't there."""
    phone.fresh()
    for number, step in enumerate(recipe["steps"]):
        does_again(phone, step, f"{name}-{number:02}")
    look, before = phone.rests(), phone.shot()
    for _ in range(times):
        shell("input keyevent KEYCODE_TAB")
        time.sleep(0.35)
    now = phone.look()
    at = [told(one) for one in now.things if one.focused]
    shell("input keyevent KEYCODE_ENTER")
    after = phone.rests()
    pair(before, phone.shot(), phone.folder / "sheets" / f"{name}-tab{times}.webp")
    gone, new = sorted(look.names - after.names), sorted(after.names - look.names)
    print(f"RESULT {name} after {times} times Tab: focus seen at {at[-1:] or 'NOTHING'}, Enter: {look.title!r} -> {after.title!r}, gone {gone[:14]}, new {new[:14]}", flush=True)
    return {"name": name, "tabs": times, "at": at, "gone": gone, "new": new}


def main():
    folder, which = Path(sys.argv[1]), sys.argv[2]
    phone, report = Phone(folder), []
    for recipe in json.loads((Path(__file__).parent / "keys.json").read_text()):
        if which not in recipe["phones"]:
            continue
        for time_ in range(1, recipe.get("times", 1) + 1):
            name = f"{recipe['id']}-{which}-{time_}"
            print(f"===== {name}", flush=True)
            try:
                if "each" in recipe:
                    report += [presses(phone, recipe, name, times) for times in range(1, recipe["each"] + 1)]
                else:
                    report.append(goes(phone, recipe, name))
            except (Gone, RuntimeError, ValueError, OSError) as e:
                print(f"RESULT {name}: COULD NOT: {re.sub(chr(10), ' ', str(e))[:1500]}", flush=True)
                shot = phone.shot()
                pair(shot, shot, folder / "sheets" / f"{name}-stuck.webp")
            (folder / "report.json").write_text(json.dumps(report, ensure_ascii=False))


if __name__ == "__main__":
    main()
