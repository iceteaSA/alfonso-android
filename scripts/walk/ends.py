"""Android ends the process behind the person, who comes back through the list of recent apps. What is another than before?

    ends.py FOLDER PHONE

ends.json has the steps that lead somewhere. Each recipe is done two times, and each try leaves one picture: before and after.
"""
import json
import re
import sys
import time
from pathlib import Path

from PIL import Image

from phone import APP, Gone, Phone, plain, shell
from walk import does_again

# MMDDhhmmCCYY.ss of "starts_at" in rust/phone-demo/world/index.json.
BEGINS = "032907302027.00"


def seen(look):
    """What a person would miss: words, what is written in fields, and what is chosen."""
    return {
        "title": look.title,
        "fields": [one.node.get("text") or "" for one in look.things if one.edit],
        "chosen": sorted(plain(one.words) for one in look.things if (one.checked or one.selected) and one.words),
        "panes": [one.node["pane"] for one in look.things if one.node.get("pane")],
        "keyboard": bool(look.keyboard),
        "words": sorted(look.names),
    }


def ends(phone):
    """Android ends only what is in the background, and an app that has just left isn't there yet."""
    pid = phone.state()[0]
    shell("input keyevent KEYCODE_HOME")
    time.sleep(6)
    for _ in range(12):
        shell(f"am kill {APP}")
        time.sleep(2)
        if not phone.state()[0]:
            return pid
    raise Gone(f"the process {pid} doesn't end")


def comes_back(phone):
    """Through the list of recent apps, and through the icon where that list isn't as expected. Both give the same saved window back."""
    shell("input keyevent KEYCODE_APP_SWITCH")
    time.sleep(3)
    phone.tap((phone.width // 2, phone.height * 45 // 100))
    way = "recent apps"
    time.sleep(4)
    if not phone.state()[0]:
        way = "launcher"
        phone.starts()
    end = time.monotonic() + 40
    while time.monotonic() < end:
        now = phone.look()
        if now.isOurs and now.names and not now.loads:
            break
        time.sleep(0.5)
    time.sleep(3)
    return way


def pair(before, after, file):
    """Small, because many of them are fetched."""
    wide = 400
    both = [one.resize((wide, round(one.height * wide / one.width)), Image.LANCZOS) for one in (before, after)]
    sheet = Image.new("RGB", (2 * wide + 12, max(one.height for one in both)), "#7a7a9a")
    sheet.paste(both[0], (0, 0))
    sheet.paste(both[1], (wide + 12, 0))
    file.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(file, quality=66, method=4)


def tries(phone, recipe, name):
    phone.grants = recipe.get("grants", ())
    # The test world begins at this moment in each process. With another clock the app would think that it was set back meanwhile, and go home.
    print(shell(f"settings put global auto_time 0; su 0 date -u {BEGINS}; date -u"), flush=True)
    phone.fresh()
    for number, step in enumerate(recipe["steps"]):
        does_again(phone, step, f"{name}-{number:02}")
    before, first = seen(phone.rests()), phone.shot()
    crashes = phone.state()[1]
    pid = ends(phone)
    way = comes_back(phone)
    look = phone.rests()
    after = seen(look)
    pair(first, phone.shot(), phone.folder / "sheets" / f"{name}.webp")
    now, more = phone.state()
    differs = {part: [before[part], after[part]] for part in before if part != "words" and before[part] != after[part]}
    gone = sorted(set(before["words"]) - set(after["words"]))
    new = sorted(set(after["words"]) - set(before["words"]))
    says = "DIFFERS" if differs or gone or new else "SAME"
    print(f"RESULT {name}: {says}, {pid} -> {now} by {way}, {more - crashes} new lines of crashes, ours {look.isOurs}", flush=True)
    for part, (one, other) in differs.items():
        print(f"  {part}: {one!r} -> {other!r}", flush=True)
    if gone or new:
        print(f"  gone {gone[:25]}\n  new {new[:25]}", flush=True)
    if more > crashes:
        print(shell("logcat -d -b crash")[-4000:], flush=True)
    return {"name": name, "before": before, "after": after, "way": way, "crashes": more - crashes}


def main():
    folder, which = Path(sys.argv[1]), sys.argv[2]
    phone = Phone(folder)
    report = []
    recipes = [one for one in json.loads((Path(__file__).parent / "ends.json").read_text()) if which in one["phones"]]
    for recipe in recipes:
        for time_ in (1, 2):
            name = f"{recipe['id']}-{which}-{time_}"
            try:
                report.append(tries(phone, recipe, name))
            except (Gone, RuntimeError, ValueError, OSError) as e:
                print(f"RESULT {name}: COULD NOT: {re.sub(chr(10), ' ', str(e))[:1500]}", flush=True)
                shot = phone.shot()
                pair(shot, shot, folder / "sheets" / f"{name}-stuck.webp")
            (folder / "report.json").write_text(json.dumps(report, ensure_ascii=False))


if __name__ == "__main__":
    main()
