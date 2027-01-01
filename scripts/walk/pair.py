"""pair.py FOLDER: a person with this app and a real, released CortexKit, on one simulated phone.

After each step there's a picture, the time, what the phone's page has, and what the computer says. A step that goes wrong is written
down, and the next one is tried all the same. What the person at the computer does is in computer.py.
"""
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import time
import traceback
from pathlib import Path

import computer
from phone import APP, Phone, adb, shell

FOLDER = Path(sys.argv[1])
# The screen lock of this phone, set by the workflow.
PIN = "2580"
FONSO = "Mina"
FAN = "Fan"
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
    if os.environ.get("ONLY"):
        return "there's none"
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
    try:
        steps[-1]["computer"] = computer_says()
    except Exception as error:
        steps[-1]["computer"] = f"STOPPED: {error}"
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
    confirmed = computer.pairs("phone", "phone", words_on_the_phone)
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
    # The phone got the group in the pairing itself, so nobody types anything here. A question of the app can lie over the page.
    time.sleep(6)
    puts_off()
    found = waits([FONSO, FAN], 60)
    if not found:
        # The offer of a session is made at its beginning.
        phone.starts()
        shell(f"am force-stop {APP}")
        phone.starts()
        found = waits([FONSO, FAN], 60)
    puts_off()
    if found and not phone.finds(FONSO, exact=True):
        choose(FONSO)
    look = picture("list-of-agents", phone.rests())
    return f"{FONSO} is on the page: {FONSO in seen(look)}; {seen(look)}"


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


def choose(name):
    """On a phone the dock gives only the name of the agent in the middle."""
    puts_off()
    for _ in range(5):
        look = phone.rests()
        if phone.finds("Filter", look, exact=True):
            break
        if not look.isOurs:
            phone.starts()
        else:
            phone.back()
        time.sleep(1)
    # The other agent can be on the left or the right.
    for side in (1, -1):
        if name in seen(look):
            break
        dock = next((one for one in look.things if one.role == "SeekBar" and one.width > 3 * one.height), None)
        if not dock:
            break
        x, y = dock.middle
        phone.tap((x + side * dock.width // 7, y))
        look = phone.rests()
    if not phone.finds("Filter", look, exact=True) or name not in seen(look):
        raise RuntimeError(f"could not select {name} in the dock: {seen(look)}")
    return look


def in_chat(name, look=None):
    """The chat's own field. The board has a way to the chat with the same words, and nobody can write there."""
    look = look or phone.look()
    return look.isOurs and any(one.edit for one in look.things) and phone.finds(f"Message {name}", look)


def waits_for_chat(name, limit):
    end = time.monotonic() + limit
    while time.monotonic() < end:
        if in_chat(name):
            return True
        time.sleep(0.4)
    return False


def to_the_chat(name=FONSO):
    """The chat lies beside the home page."""
    puts_off()
    # A question or a card has a page of its own.
    closes = phone.finds("Close", exact=True)
    if closes and not in_chat(name):
        phone.tap(closes.middle)
        time.sleep(1.5)
    look = phone.look()
    other = FONSO if name == FAN else FAN
    if in_chat(other, look) or (phone.finds("Filter", look, exact=True) and other in seen(look)):
        choose(name)
    for _ in range(3):
        if waits_for_chat(name, 4):
            return
        phone.swipe(phone.look(), "right")
        time.sleep(1.5)
    taps(name, 10)
    if not waits_for_chat(name, 20):
        raise RuntimeError(f"no chat with {name}, but {seen(phone.look())}")


def opens_chat():
    to_the_chat()
    look = picture("chat", phone.rests())
    return f"the chat has {seen(look)}"


def says_hello(mark="friend"):
    to_the_chat()
    # The mark tells the invented model to answer in the chat with these words.
    sends(f"hello DAY-NOTE {mark}")
    before = time.monotonic()
    picture("hello-sent")
    came = waits(f"Noted {mark}", 60)
    took = time.monotonic() - before
    look = picture("hello-answered", phone.rests())
    return f"the answer {'came' if came else 'did NOT come'} within {took:.0f} s, the model got it: {model_got(f'DAY-NOTE {mark}') > 0}; {seen(look)}"


def answers_a_question(name=FONSO, answer="Use green"):
    to_the_chat(name)
    sends("DAY-ASK style=plain")
    # Words of an earlier question stay in the chat, so only the state of the open one counts.
    asks = waits(["Waiting for your answer", "Waits for", f"{name} asks"], 60)
    look = picture("question", phone.rests())
    if not asks:
        return f"no question came: {seen(look)}"
    if not waits(f"{name} asks", 2):
        taps("Which color should", 10)
    if not waits(f"{name} asks", 10):
        raise RuntimeError(f"no question from {name}: {seen(phone.look())}")
    before = len(MODEL.read_text().splitlines()) if MODEL.exists() else 0
    taps(answer, 20)
    picture("question-chosen", phone.rests())
    # The first tap only arms the answer, for some seconds.
    for words in ("Tap again", "Send answer", "Tap again"):
        found = waits(words, 2)
        if found:
            phone.tap(found.middle)
            time.sleep(0.8)
    confirmed = waits(["Answered", "Answer sent."], 10)
    look = picture("question-answered", phone.rests())
    # The options in the question contain the answer too. Only a new message with it counts.
    end = time.monotonic() + 15
    while time.monotonic() < end:
        rows = (json.loads(line) for line in MODEL.read_text().splitlines()[before:])
        heard = any(row["who"] == name and role == "user" and f"Answer: {answer}" in text
                    for row in rows for role, parts in row["tail"] for text in parts)
        if heard:
            break
        time.sleep(1)
    return f"the phone confirmed: {bool(confirmed)}; {name} got the answer: {heard}; {seen(look)}"


def back_to_the_chat():
    """Out of the page of a request and the list below it."""
    for _ in range(4):
        if in_chat(FONSO):
            return
        phone.back()
        time.sleep(1.5)
        if not phone.look().isOurs:
            phone.starts()
            time.sleep(2)
    to_the_chat()


def yes_of(look):
    """The way to allow it. Its words come from the computer, and one that lasts the shortest goes first."""
    offers = [one for one in look.touched if re.match(r"(Tap again|Allow|Yes|Approve|Let)\b", one.words)]
    # After the first tap, the same button says "Tap again to allow", for a short time only.
    return min(offers, key=lambda one: (not one.words.startswith("Tap again"), "lways" in one.words, "once" not in one.words.lower(), one.top), default=None)


def allows():
    outside = Path(os.environ["PAIR"]) / "outside"
    rows = lambda: MODEL.read_text().splitlines()
    files = lambda: sorted(one.name for one in outside.iterdir())
    told = {}
    to_the_chat()
    sends("DAY-OUTSIDE file=walk.txt")
    end, bell = time.monotonic() + 25, None
    while time.monotonic() < end and not bell:
        look = phone.look()
        found = phone.finds("Needs you", look, exact=True)
        bell = found and found.state
        time.sleep(0.5)
    look = picture("permission-in-the-chat", phone.rests())
    told["the bell says"] = bell
    # The model repeats what its tool has said, so only the words of the request itself count.
    told["a card in the chat"] = any("wants to change" in one for one in seen(look))
    taps("Needs you", 10)
    time.sleep(1.5)
    picture("needs-you", phone.rests())
    taps("wants to change", 20)
    time.sleep(2)
    look = picture("permission-page", phone.rests())
    told["the page"] = seen(look)
    before, pressed = len(rows()), []
    for _ in range(8):
        look = phone.rests()
        if not look.isOurs:
            # Android asks for the screen lock.
            pressed.append(f"the screen lock, asked by {seen(look)[:4]}")
            picture("asks-for-the-screen-lock")
            shell(f"input text {PIN}; input keyevent KEYCODE_ENTER")
            time.sleep(3)
            continue
        # A long request first wants to be read to its end.
        button = phone.finds("Scroll down to allow", look, exact=True) or yes_of(look)
        if not button or button.off:
            break
        pressed.append(button.words)
        phone.tap(button.middle)
        time.sleep(1.5)
        picture("permission-pressed")
    told["pressed"] = pressed
    time.sleep(8)
    told["the page at the end"] = seen(picture("permission-end", phone.rests()))
    told["the model heard"] = [str(json.loads(one)["tail"][-1])[:500] for one in rows()[before:]]
    told["files after the yes"] = files()
    back_to_the_chat()
    told["a card in the chat afterwards"] = any("wants to change" in one for one in seen(phone.look()))
    if pressed and not files():
        # The invented model doesn't repeat its call by itself, so the person asks for it once more.
        before = len(rows())
        sends("DAY-OUTSIDE file=walk.txt")
        end = time.monotonic() + 30
        while time.monotonic() < end and not files():
            time.sleep(1)
        time.sleep(3)
        picture("asked-once-more", phone.rests())
        told["files after asking once more"] = files()
        told["the model heard then"] = [str(json.loads(one)["tail"][-1])[:500] for one in rows()[before:]]
    return json.dumps(told, ensure_ascii=False)


def home_again():
    """The home page lies to the left of the chat."""
    shell("input keyevent KEYCODE_BACK")
    time.sleep(1)
    if phone.look().isOurs:
        phone.swipe(phone.look(), "left")
    else:
        phone.starts()
    time.sleep(2)


def newer_app():
    """The newer app goes over the one that is paired, as on a real phone. Nothing is paired again."""
    print(adb("install", "-r", "-t", os.environ["NEWER_APP"], limit=240))
    phone.starts()
    time.sleep(6)
    told = [seen(picture("newer-app-first-page", phone.rests()))]
    to_the_chat()
    told.append(seen(picture("newer-app-chat", phone.rests())))
    return f"{shell('dumpsys package ' + APP + ' | grep -m2 -E Time')}; the check for a paired phone says {proof()} (0 is yes); {told}"


def updates_everything():
    """The computer gets every newer part while the phone is paired and its chat is open, as on the day of a real update."""
    to_the_chat()
    walk = Path(__file__).parent
    subprocess.run(["systemctl", "--user", "stop", "pair-parts"], check=True)
    # The makers' list stands here with line breaks. Without them it is theirs again, byte for byte, and their signature fits.
    newest = (walk / "parts-now/index.lines").read_bytes().replace(b"\n", b"")
    if hashlib.sha256(newest).hexdigest() != "947e3441a5240cf1431346165705c6cf55a8eb8201b2a1c5ac959be3ae10039b":
        raise RuntimeError("the list of parts is not the makers' one")
    (walk / "parts/index.json").write_bytes(newest)
    shutil.copy(walk / "parts-now/index.json.sig", walk / "parts/index.json.sig")
    subprocess.run(["systemd-run", "--user", "--quiet", "--unit=pair-parts-new", "python3", str(walk / "parts.py"), "8765"], check=True)
    time.sleep(1)
    began = time.monotonic()
    good = computer.update("0.1.18")
    took = time.monotonic() - began
    told = [seen(picture("updated-just-now"))]
    end = time.monotonic() + 120
    while time.monotonic() < end and not waits(f"Message {FONSO}", 5):
        time.sleep(5)
    told.append(seen(picture("updated-and-waited", phone.rests())))
    print(computer.ck("callosum", "devices", "list", shows=False)[1])
    return f"Connected Devices is the newest: {good}, {took:.0f} s; the check for a paired phone says {proof()} (0 is yes); the phone, not touched: {told}"


def list_after_the_update():
    told = [seen(picture(f"list-after-the-update-{name.lower()}", choose(name))) for name in ([FONSO, FAN] if os.environ.get("PAIR_FAN") == "1" else [FONSO])]
    to_the_chat()
    return f"both are in the list: {[name in one for name, one in zip([FONSO, FAN], told)]}; {told}"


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


def other_ways(name=FONSO):
    """Does a tap on the creature, the name or the words above it lead to the chat, too?"""
    told = {}
    look = choose(name)
    picture("board", look)
    dock = next(one for one in look.things if one.role == "SeekBar")
    title = min((one for one in look.texts if one.own == name), key=lambda one: one.top)
    words = next((one for one in look.texts if one.own.startswith("Nothing posted")), None)
    places = {"the creature in the dock": dock.middle, "the name at the top": title.middle}
    if words:
        places |= {"the words": words.middle, "the large creature": (words.middle[0], words.bottom + phone.height // 12)}
    for what, place in places.items():
        phone.tap(place)
        time.sleep(2)
        told[what] = "opens the chat" if in_chat(name) else "nothing" if phone.finds("Filter", exact=True) else f"something else: {seen(phone.look())[:6]}"
        picture("tapped-" + what.replace(" ", "-"))
        choose(name)
    return told


def fan_first():
    to_the_chat(FAN)
    look = picture("fan-before-the-update", phone.rests())
    to_the_chat()
    return f"Fan's chat has {seen(look)}"


def fan_in_list():
    look = picture("fan-in-list", choose(FAN))
    return f"Fan is in the dock: {seen(look)}"


def fan_chat():
    to_the_chat(FAN)
    return f"the chat with Fan has {seen(picture('fan-chat', phone.rests()))}"


def fan_history():
    to_the_chat(FAN)
    came = waits("Noted garden", 25)
    look = picture("fan-earlier-message", phone.rests())
    return f"Fan's answer to the computer is there: {bool(came)}; {seen(look)}"


def fan_hello():
    to_the_chat(FAN)
    sends("hello DAY-NOTE fan")
    picture("fan-hello-sent")
    came = waits("Noted fan", 60)
    look = picture("fan-hello-answered", phone.rests())
    return f"Fan answered: {bool(came)}; {seen(look)}"


def fan_returns():
    shell(f"input keyevent KEYCODE_HOME; am force-stop {APP}")
    phone.starts()
    waits([FAN, FONSO], 40)
    picture("fan-opened-again", phone.rests())
    to_the_chat(FAN)
    came = waits("Noted fan", 25)
    look = picture("fan-chat-again", phone.rests())
    return f"Fan's answer is still there: {bool(came)}; {seen(look)}"


def fan_again():
    to_the_chat(FAN)
    sends("hello DAY-NOTE evening")
    came = waits("Noted evening", 60)
    look = picture("fan-answered-again", phone.rests())
    return f"Fan answered after the app was opened again: {bool(came)}; {seen(look)}"


def port():
    """Where the computer takes connections of devices without the relay."""
    said = subprocess.run(["ss", "-Hltnp"], capture_output=True, text=True).stdout
    found = {line.split()[3].rsplit(":", 1)[1] for line in said.splitlines() if "callosum" in line}
    # The modules also listen for each other on addresses of this machine alone. The devices come to this one.
    own = [one for one in sorted(found, key=int) if any(f"{side}:{one} " in said for side in ("0.0.0.0", "*", "[::]"))]
    if not own:
        raise RuntimeError(f"no port of the computer among {said[-1500:]}")
    return own[0]


def shuts(number, on):
    """Nothing gets to this port any more and nothing comes from it. Nobody is told that a connection has ended."""
    for chain, side in (("INPUT", "--dport"), ("OUTPUT", "--sport")):
        subprocess.run(["sudo", "iptables", "-I" if on else "-D", chain, "-p", "tcp", side, number, "-j", "DROP"], check=True)


def direct(number):
    """How many devices are connected without the relay."""
    return len(subprocess.run(["ss", "-Htn", "state", "established", f"( sport = :{number} )"], capture_output=True, text=True).stdout.splitlines())


def sleeps():
    """The lid of the computer closes for three minutes. All its programs stand still, and its network is silent.

    The stand-in goes on calling the computer "online", which the makers' service may do differently.
    """
    to_the_chat()
    number, told, words = port(), {}, "ritten while it slept"
    told["connected without the relay before"] = direct(number)
    subprocess.run(["systemctl", "--user", "freeze", "cortexkit-subc.service"], check=True)
    shuts(number, True)
    began = time.monotonic()
    try:
        time.sleep(5)
        told["5 s asleep"] = seen(picture("asleep-five-seconds"))
        sends("written while it slept")
        for seconds in (30, 90):
            time.sleep(max(0, began + seconds - time.monotonic()))
            told[f"{seconds} s asleep"] = seen(picture(f"asleep-{seconds}-seconds"))
        home_again()
        told["at home, asleep"] = seen(picture("asleep-at-home", phone.rests()))
        time.sleep(max(0, began + 180 - time.monotonic()))
        told["180 s asleep"] = seen(picture("asleep-180-seconds"))
    finally:
        shuts(number, False)
        subprocess.run(["systemctl", "--user", "thaw", "cortexkit-subc.service"], check=True)
    woke = time.monotonic()
    while time.monotonic() - woke < 240 and not model_got(words):
        time.sleep(0.5)
    told["awake again"] = f"the model got it {model_got(words)} time(s), {time.monotonic() - woke:.0f} s after waking"
    time.sleep(10)
    to_the_chat()
    told["the chat, awake"] = seen(picture("awake-again", phone.rests()))
    return json.dumps(told, ensure_ascii=False)


def far_away():
    """The phone is in another network: no way to the computer but the relay. The relay is the one of the stand-in."""
    number, told = port(), {}
    told["connected without the relay before"] = direct(number)
    shuts(number, True)
    try:
        shell(f"input keyevent KEYCODE_HOME; am force-stop {APP}")
        time.sleep(3)
        phone.starts()
        began = time.monotonic()
        told["its list came"] = bool(waits([f"Message {FONSO}", FONSO], 90))
        to_the_chat()
        sends("hello DAY-NOTE faraway")
        told["the answer came"] = bool(waits("Noted faraway", 120))
        told["seconds since the start of the app"] = round(time.monotonic() - began)
        told["the page"] = seen(picture("far-away", phone.rests()))
        told["packets that were stopped"] = subprocess.run(["sudo", "iptables", "-L", "INPUT", "-v", "-n"], capture_output=True, text=True).stdout.splitlines()[2:3]
        told["the computer's own words"] = [line[-260:] for line in computer.ck("module", "logs", "callosum", shows=False)[1].splitlines() if re.search(r"relay|carrier|pipe", line, re.I)][-8:]
        told["the stand-in"] = (Path(os.environ["PAIR"]) / "stand-in.txt").read_text().splitlines()[-6:]
    finally:
        shuts(number, False)
    return json.dumps(told, ensure_ascii=False)


def notices():
    """Whether Google gives this build an address for notices. The makers' service, which sends them, isn't there."""
    told = {"Google's services": re.findall(r"versionCode=(\d+)", shell("dumpsys package com.google.android.gms") or "")[:1]}
    shell(f"input keyevent KEYCODE_HOME; am force-stop {APP}; pm grant {APP} android.permission.POST_NOTIFICATIONS")
    phone.starts()
    time.sleep(25)
    puts_off()
    for words in ("Menu", "Settings", "Notifications"):
        if not waits(words, 10):
            home_again()
        taps(words, 15)
        time.sleep(1.5)
        told[words] = seen(picture(f"notices-{words.lower()}", phone.rests()))
    said = adb("logcat", "-d", limit=120).splitlines()
    told["what Android wrote"] = [line[-300:] for line in said if re.search(r"firebase|Google gives no address|FIS_|API_KEY|PERMISSION_DENIED", line, re.I)][:16]
    asked = (Path(os.environ["PAIR"]) / "stand-in.txt").read_text().splitlines()
    told["the service heard of an address"] = [line[:300] for line in asked if "push" in line][-4:]
    shell(f"input keyevent KEYCODE_HOME; am force-stop {APP}")
    phone.starts()
    return json.dumps(told, ensure_ascii=False)


def only_notices():
    """Without a computer: signs in and looks whether Google knows this build."""
    signs_in()
    return "signed in"


def is_removed():
    to_the_chat()
    name = phone_name()
    print(computer.ck("module", "status", "callosum", shows=False)[1][:400])
    # By its number of 32 characters from the list, as on the page for a phone that is lost.
    listed = computer.ck("callosum", "devices", "list")[1]
    number = re.search(rf"^\s*{re.escape(name)} \(android\) ([0-9a-f]{{32}})$", listed, re.M)[1]
    code, said = computer.answers("Type yes to unpair", "yes", "callosum", "unpair", number)
    if code:
        raise RuntimeError(f"unpair by number ended with {code}: {said[-300:]}")
    time.sleep(2)
    told_at_once = seen(picture("removed-two-seconds-ago"))
    time.sleep(6)
    told_at_once = [told_at_once, seen(picture("removed-in-the-chat", phone.rests()))]
    sends("is anybody there")
    time.sleep(60)
    look = picture("removed-and-sent-a-minute-ago", phone.rests())
    told = [*told_at_once, seen(look)]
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


def proof():
    """What the check for "is a phone paired?" says."""
    done = subprocess.run(["bash", "scripts/walk/phone-paired.sh"], env={**os.environ, "CK": computer.CK}, capture_output=True, text=True)
    print("PROOF", done.returncode, done.stdout.strip(), done.stderr.strip()[-300:], flush=True)
    return done.returncode


def only_proof():
    """The check has to say no before the pairing, yes after it, and no again when the phone is removed."""
    said = [proof()]
    pairs()
    said.append(proof())
    print(computer.ck("callosum", "expose", "show", shows=False)[1][:300])
    print(computer.ck("callosum", "peer", "access", phone_name(), shows=False)[1][:200])
    computer.answers("Type yes to unpair", "yes", "callosum", "unpair", phone_name())
    said.append(proof())
    print(computer.ck("callosum", "devices", "list", shows=False)[1])
    return f"no, yes, no: {said == [1, 0, 1]} {said}"


def main():
    global phone, signed
    signed = "never got there"
    FOLDER.mkdir(parents=True, exist_ok=True)
    phone = Phone(FOLDER)
    print(adb("reverse", "tcp:4700", "tcp:4700"))
    if os.environ.get("ONLY") == "notices":
        try:
            step("1 sign in", only_notices)
            step("13 notices", notices)
        finally:
            (FOLDER / "logcat.txt").write_text(adb("logcat", "-d", limit=120))
        return
    if os.environ.get("ONLY") == "proof":
        steps.append({"step": "1 sign in", "pictures": []})
        step("14 the check for a paired phone", only_proof)
        return
    steps.append({"step": "1 sign in", "utc": time.strftime("%H:%M:%SZ", time.gmtime()), "pictures": [], "result": "see step 2"})
    try:
        step("2 paste the code, four words, approve", pairs)
        if not is_paired():
            step("2 once more, with a phone as new and a new code", pairs)
        if not is_paired():
            print("nothing is paired, so the other steps have nothing to show")
            return
        proof()
        step("2b what this build has after a plain pairing", after_plain_pairing)
        step("3 the list of real agents (with the permission group of the test)", with_the_group)
        if os.environ.get("WAY") == "1":
            step("W1 what a tap on the board does", other_ways)
            step("W2 a swipe from the right to the left", opens_chat)
            return
        step("4 open a chat", opens_chat)
        step("5 say hello", says_hello)
        if os.environ.get("NEWER_APP"):
            step("N1 the newer app over the paired one", newer_app)
            step("N2 say hello from the newer app", lambda: says_hello("meadow"))
            step("N3 what a tap on the board does in the newer app", other_ways)
            step("N4 answer a question", answers_a_question)
            step("U the computer updates everything, the phone stays paired", updates_everything)
            step("U3 the list after the update", list_after_the_update)
            step("U5 say hello after the update", lambda: says_hello("neighbour"))
            step("U6 answer a question after the update", lambda: answers_a_question(answer="Use blue"))
            step("8 close and open the app", comes_back)
            step("8a say hello after it was opened again", lambda: says_hello("harvest"))
            return
        step("6 answer a question", answers_a_question)
        if os.environ.get("PAIR_FAN") == "1":
            step("6a say hello to Fan before the update", fan_first)
        step("U the computer updates everything, the phone stays paired", updates_everything)
        step("U3 the list after the update", list_after_the_update)
        step("U5 say hello after the update", lambda: says_hello("neighbour"))
        step("U6 answer a question after the update", lambda: answers_a_question(answer="Use blue"))
        step("7 allow a permission", allows)
        step("8 close and open the app", comes_back)
        step("8a say hello after it was opened again", lambda: says_hello("harvest"))
        step("9 write while the service restarts", restart_while_writing)
        if os.environ.get("PAIR_FAN") == "1":
            step("9a Fan in the list", fan_in_list)
            step("9b open Fan's OpenCode chat", fan_chat)
            step("9c Fan's earlier message", fan_history)
            step("9d say hello to Fan", fan_hello)
            step("9e answer Fan's question", lambda: answers_a_question(FAN))
            step("9f close and open the app with Fan", fan_returns)
            step("9h say hello to Fan after it was opened again", fan_again)
            step("9g back to Mina", opens_chat)
        else:
            step("9a Fan on OpenCode", lambda: "NOT PREPARED: see the computer's OpenCode and Fan steps")
        step("11 the phone is in another network", far_away)
        step("12 the computer sleeps for three minutes", sleeps)
        step("13 notices", notices)
        home_again()
        step("10 the phone is removed on the computer while it's connected", is_removed)
        proof()
    finally:
        (FOLDER / "logcat.txt").write_text(adb("logcat", "-d", limit=120))


if __name__ == "__main__":
    main()
