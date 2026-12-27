"""pair.py FOLDER: the first ten steps of a person with this app and a real, released CortexKit, on one simulated phone.

After each step there's a picture, the time, what the phone's page has, and what the computer says. A step that goes wrong is written
down, and the next one is tried all the same. What the person at the computer does is in computer.py.
"""
import json
import os
import re
import subprocess
import sys
import time
import traceback
from pathlib import Path

import computer
from phone import APP, Phone, adb, shell

FOLDER = Path(sys.argv[1])
FONSO = "Mina"
MODEL = Path(os.environ["PAIR"]) / "model/requests.jsonl"
steps, phone = [], None


def seen(look):
    return [one.own for one in look.texts]


def picture(name, look=None):
    look = look or phone.look()
    number = sum(1 for _ in FOLDER.glob("*.png"))
    path = FOLDER / f"{number:02}-{name}.png"
    phone.shot().save(path)
    print(time.strftime("%H:%M:%SZ", time.gmtime()), path.name, json.dumps(seen(look), ensure_ascii=False), flush=True)
    steps[-1]["pictures"].append({"name": path.name, "utc": time.strftime("%H:%M:%SZ", time.gmtime()), "sees": seen(look)})
    return look


def waits(words, limit=40):
    """The thing with one of these words, once it's there. `None` after the limit."""
    words = [words] if isinstance(words, str) else words
    end = time.monotonic() + limit
    while time.monotonic() < end:
        look = phone.look()
        for one in words:
            found = look.isOurs and phone.finds(one, look)
            if found:
                return found
        time.sleep(0.4)
    return None


def taps(words, limit=40):
    found = waits(words, limit)
    if not found:
        raise RuntimeError(f"{words!r} never came, but {seen(phone.look())}")
    phone.rests()
    # It may have moved meanwhile.
    found = waits(words, 5) or found
    phone.tap(found.middle)
    time.sleep(0.6)


def field():
    for _ in range(20):
        look = phone.look()
        fields = [one for one in look.things if one.edit]
        if fields:
            return max(fields, key=lambda one: one.bottom)
        time.sleep(0.5)
    raise RuntimeError(f"no field, but {seen(phone.look())}")


def types(words):
    phone.tap(field().middle)
    time.sleep(1.2)
    shell("input text '{}'".format(words.replace(" ", "%s")))
    time.sleep(0.6)


def sends(words):
    types(words)
    look = phone.look()
    button = phone.finds("Send message", look)
    if not button:
        raise RuntimeError(f"no button to send among {[one.words for one in look.touched]}")
    phone.tap(button.middle)
    time.sleep(0.5)


def puts_off():
    """Questions of the app that a person can put off, such as the one about notifications."""
    for _ in range(4):
        later = next((one for one in phone.look().touched if one.words in ("Later", "Not now")), None)
        if not later:
            return
        picture("question-of-the-app")
        phone.tap(later.middle)
        time.sleep(1.5)


def model_got(words):
    """How many of the person's messages with these words the model has seen in its newest request."""
    if not MODEL.exists():
        return 0
    lines = MODEL.read_text().splitlines()
    return max((line.count(words) for line in lines[-6:]), default=0)


def computer_says():
    said = [computer.ck("callosum", *what, shows=False)[1][-1200:] for what in (("devices", "list"), ("audit",))]
    log = computer.ck("module", "logs", "callosum", shows=False)[1].splitlines()[-14:]
    return {"devices": said[0], "audit": said[1].splitlines()[-4:], "log": log}


def step(name, does):
    steps.append({"step": name, "utc": time.strftime("%H:%M:%SZ", time.gmtime()), "pictures": []})
    print(f"== {name}", flush=True)
    try:
        steps[-1]["result"] = does()
    except Exception as error:
        steps[-1]["result"] = f"STOPPED: {error}"
        traceback.print_exc()
        try:
            picture("stopped")
        except Exception as again:
            print("no picture:", again)
    print("   ", steps[-1]["result"], flush=True)
    steps[-1]["computer"] = computer_says()
    (FOLDER / "steps.json").write_text(json.dumps(steps, indent=1, ensure_ascii=False))


def signs_in(code=None):
    """From the first page to the one that waits for a computer. The code goes to the clipboard on the way, as if copied from a message."""
    phone.fresh()
    picture("first-page")
    taps("Get started")
    waits("Sign in with email")
    picture("sign-in")
    taps("Sign in with email")
    if code:
        # Android gives its shell no clipboard, so the words are cut out of the one field that there is.
        types(code)
        shell("input keycombination KEYCODE_CTRL_LEFT KEYCODE_A; input keyevent KEYCODE_CUT")
        time.sleep(7)
    types("somebody@example.test")
    picture("address")
    shell("input keyevent KEYCODE_ENTER")
    if not waits("Check your email", 8):
        taps("Send a code", 5)
    if not waits("Check your email", 30):
        raise RuntimeError(f"no page for the code, but {seen(phone.look())}")
    types("04711234")
    picture("code-of-the-mail")
    shell("input keyevent KEYCODE_ENTER")
    # With a computer in the account it's "Pair studio" with the button, and otherwise "Set up your computer".
    if not waits(["Paste the code", "Set up your computer"], 40):
        raise RuntimeError(f"the account wasn't joined, but {seen(phone.look())}")
    picture("no-computer", phone.rests())


def words_on_the_phone(code):
    global signed
    signs_in(code)
    signed = "the page that waits for a computer is there"
    # It stands at the end of the page. The first tap only shows what to do.
    if not waits("Paste the code", 2):
        taps("Add a computer")
        time.sleep(1)
        picture("add-a-computer", phone.rests())
    taps("Paste the code")
    if not waits("Type these four words", 60):
        raise RuntimeError(f"no words, but {seen(phone.look())}")
    look = picture("four-words", phone.rests())
    # Each stands behind its number, one below the other. The row and the word in it can both be there.
    found = {}
    for one in look.texts:
        word = re.fullmatch(r"(?:\d\W*)?([a-z]{3,})", one.own.strip())
        if word and word[1] != "studio":
            found.setdefault(word[1], one.top)
    words = sorted(found, key=found.get)
    if len(words) != 4:
        raise RuntimeError(f"not four words, but {seen(look)}")
    return words


def pairs():
    confirmed = computer.pairs("phone", None, words_on_the_phone)
    steps[0]["result"] = signed
    asks = waits("Yes, it accepted them", 25)
    picture("did-it-accept")
    if asks:
        taps("Yes, it accepted them")
        # One yes can need a second tap.
        time.sleep(1)
        if waits("Yes, it accepted them", 2):
            taps("Yes, it accepted them")
    time.sleep(6)
    look = picture("paired", phone.rests())
    return f"the computer confirmed: {confirmed}; the phone says {seen(look)[:4]}"


def after_plain_pairing():
    """What a person with this build really has."""
    for _ in range(4):
        look = phone.look()
        out = next((one for one in look.touched if one.words in ("Done", "Close", "Later", "Not now", "Continue")), None)
        if not out:
            break
        phone.tap(out.middle)
        phone.rests()
    look = picture("home-after-plain-pairing", phone.rests())
    return f"the home page has {seen(look)}"


def with_the_group():
    code, said = computer.ck("callosum", "peer", "set-profile", "--peer", os.environ.get("PHONE_NAME") or phone_name(), "--profile", "walk")
    # A question of the app can lie over the page.
    time.sleep(6)
    puts_off()
    found = waits(FONSO, 60)
    if not found:
        # The offer of a session is made at its beginning.
        phone.starts()
        shell(f"am force-stop {APP}")
        phone.starts()
        found = waits(FONSO, 60)
    puts_off()
    look = picture("list-of-agents", phone.rests())
    return f"{FONSO} is on the page: {bool(found)}; {seen(look)}"


def phone_name():
    listed = computer.ck("callosum", "expose", "show", shows=False)[1]
    # "a desk without a screen" is the app that has hired.
    names = [line.rsplit(" ", 1)[0] for line in listed.splitlines() if re.search(r" [0-9a-f]{64}$", line)]
    phones = [name for name in names if not name.startswith("a desk")]
    if not phones:
        raise RuntimeError(f"the computer has no phone, only {names}")
    return phones[-1]


def is_paired():
    try:
        return bool(phone_name())
    except RuntimeError:
        return False


def to_the_chat():
    """The chat lies beside the home page."""
    puts_off()
    # A question or a card has a page of its own.
    closes = phone.finds("Close", exact=True)
    if closes and not phone.finds(f"Message {FONSO}"):
        phone.tap(closes.middle)
        time.sleep(1.5)
    for _ in range(3):
        if waits(f"Message {FONSO}", 4):
            return
        phone.swipe(phone.look(), "right")
        time.sleep(1.5)
    taps(FONSO, 10)
    if not waits(f"Message {FONSO}", 20):
        raise RuntimeError(f"no chat, but {seen(phone.look())}")


def opens_chat():
    to_the_chat()
    look = picture("chat", phone.rests())
    return f"the chat has {seen(look)}"


def says_hello():
    # The mark tells the invented model to answer in the chat with these words.
    sends("hello DAY-NOTE friend")
    before = time.monotonic()
    picture("hello-sent")
    came = waits("Noted friend", 60)
    took = time.monotonic() - before
    look = picture("hello-answered", phone.rests())
    return f"the answer {'came' if came else 'did NOT come'} within {took:.0f} s, the model got it: {model_got('DAY-NOTE friend') > 0}; {seen(look)}"


def answers_a_question():
    sends("DAY-ASK style=plain")
    asks = waits(["Which color should", "Use green"], 60)
    look = picture("question", phone.rests())
    if not asks:
        return f"no question came: {seen(look)}"
    if not waits("Use green", 2):
        taps("Which color should", 10)
    taps("Use green", 20)
    picture("question-chosen", phone.rests())
    # The first tap only arms the answer, for some seconds.
    for words in ("Tap again", "Send answer", "Tap again"):
        found = waits(words, 2)
        if found:
            phone.tap(found.middle)
            time.sleep(0.8)
    time.sleep(5)
    look = picture("question-answered", phone.rests())
    return f"the model got the answer: {model_got('Use green') > 0}; {seen(look)}"


def allows():
    outside = Path(os.environ["PAIR"]) / "outside"
    to_the_chat()
    sends("DAY-OUTSIDE file=walk.txt")
    card = waits(["Approval needed", "Allow"], 25)
    if not card:
        # At the level that setup chooses, such a file may be written without a question.
        picture("no-permission-asked", phone.rests())
        print("written without a question:", [one.name for one in outside.iterdir()], flush=True)
        computer.ck("safety", "set", "careful")
        time.sleep(5)
        sends("DAY-OUTSIDE file=again.txt")
        card = waits(["Approval needed", "Allow"], 45)
    look = picture("permission", phone.rests())
    if not card:
        return f"no card came: {seen(look)}"
    for words in (["Open the card", "Approval needed"], ["Allow once", "Allow"], ["Tap again"]):
        if waits(words, 4):
            taps(words)
            picture("permission-next", phone.rests())
    time.sleep(4)
    look = picture("permission-end", phone.rests())
    return f"files outside the project: {[one.name for one in outside.iterdir()]}; {seen(look)}"


def home_again():
    """The home page lies to the left of the chat."""
    shell("input keyevent KEYCODE_BACK")
    time.sleep(1)
    if phone.look().isOurs:
        phone.swipe(phone.look(), "left")
    else:
        phone.starts()
    time.sleep(2)


def comes_back():
    to_the_chat()
    before = {text for text in seen(phone.look()) if len(text) > 3}
    shell(f"input keyevent KEYCODE_HOME; am force-stop {APP}")
    time.sleep(2)
    phone.starts()
    waits([f"Message {FONSO}", FONSO], 60)
    picture("opened-again", phone.rests())
    to_the_chat()
    look = phone.rests()
    missing = sorted(before - set(seen(look)))
    return f"the same chat, and these words of before aren't on the page: {missing}"


def restart_while_writing():
    # The keyboard makes the first letter a capital.
    words = "ritten during the restart"
    to_the_chat()
    types("written during the restart")
    picture("written")
    send = phone.finds("Send message")
    subprocess.run(["systemctl", "--user", "restart", "--no-block", "cortexkit-subc.service"], check=True)
    began = time.monotonic()
    time.sleep(0.7)
    phone.tap(send.middle)
    print(f"sent {time.monotonic() - began:.1f} s after the restart began", flush=True)
    picture("sent-during-the-restart")
    while time.monotonic() - began < 120 and not model_got(words):
        time.sleep(0.5)
    took = time.monotonic() - began
    time.sleep(10)
    look = picture("after-the-restart", phone.rests())
    on_page = sum(words in text for text in seen(look))
    return f"the model got it {model_got(words)} time(s), {took:.0f} s after the restart began; the page shows it {on_page} time(s); {seen(look)}"


def is_removed():
    to_the_chat()
    name = phone_name()
    computer.ck("callosum", "unpair", name, "--yes")
    time.sleep(8)
    picture("removed-in-the-chat", phone.rests())
    sends("is anybody there")
    time.sleep(60)
    look = picture("removed-and-sent-a-minute-ago", phone.rests())
    told = [seen(look)]
    home_again()
    told.append(seen(picture("removed-at-home", phone.rests())))
    taps("Menu", 10)
    taps("Computers", 10)
    told.append(seen(picture("removed-in-computers", phone.rests())))
    if waits("studio", 3):
        taps("studio", 5)
        told.append(seen(picture("removed-the-computer", phone.rests())))
    shell(f"input keyevent KEYCODE_HOME; am force-stop {APP}")
    phone.starts()
    time.sleep(20)
    told.append(seen(picture("removed-opened-again", phone.rests())))
    return f"the phone said, page after page: {told}"


def main():
    global phone, signed
    signed = "never got there"
    FOLDER.mkdir(parents=True, exist_ok=True)
    phone = Phone(FOLDER)
    print(adb("reverse", "tcp:4700", "tcp:4700"))
    steps.append({"step": "1 sign in", "utc": time.strftime("%H:%M:%SZ", time.gmtime()), "pictures": [], "result": "see step 2"})
    try:
        step("2 paste the code, four words, approve", pairs)
        if not is_paired():
            step("2 once more, with a phone as new and a new code", pairs)
        if not is_paired():
            print("nothing is paired, so the other steps have nothing to show")
            return
        step("2b what this build has after a plain pairing", after_plain_pairing)
        step("3 the list of real agents (with the permission group of the test)", with_the_group)
        step("4 open a chat", opens_chat)
        step("5 say hello", says_hello)
        step("6 answer a question", answers_a_question)
        step("7 allow a permission", allows)
        step("8 close and open the app", comes_back)
        step("9 restart the computer's service while writing", restart_while_writing)
        step("10 remove the phone on the computer", is_removed)
    finally:
        (FOLDER / "logcat.txt").write_text(adb("logcat", "-d", limit=120))


if __name__ == "__main__":
    main()
