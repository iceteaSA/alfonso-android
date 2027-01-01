"""What the person at the computer does, on a throwaway computer with the released CortexKit.

    computer.py enroll                 joins the account of the stand-in
    computer.py group NAME             a permission group with what the app asks for, without the vault
    computer.py settings               takes the protection of the settings away if the address of the stand-in doesn't count yet
    computer.py key                    the invented model of 127.0.0.1:4010 as a gateway
    computer.py project NAME FOLDER    a project in the workspace Home
    computer.py hire PROJECT NAME      an agent in it, by a paired app without a screen
    computer.py opencode               install OpenCode and set its model address before the service starts again
    computer.py fan PROJECT            hire Fan on OpenCode and start its chat
    computer.py animals NAME…          a fox for the first agent and an owl for the second, folded from paper
    computer.py says NAME TEXT         a message to that agent, by the same kind of app
    computer.py update VERSION         all parts of the list as it is now; Connected Devices has to have this version then
    computer.py ck ARGUMENTS           any command of ck

The folder PAIR (an environment variable) has the files of the stand-in, and WORD names a file with the password of this throwaway
user. The password is never printed. Each question of CortexKit is, with its text.
"""
import json
import os
import pty
import re
import select
import shutil
import subprocess
import sys
import threading
import time
import uuid
from pathlib import Path

PAIR = Path(os.environ["PAIR"])
WORD = Path(os.environ["WORD"]).read_text().strip()
CK = os.path.expanduser("~/.local/share/cortexkit/cmd/ck")
ACCOUNT, SERVICE = "01JFAKEACCT000000000000000", "http://127.0.0.1:4700"
MODEL, HEAD = "anthropic-gw-relay", "@cortexkit/persona-swe-head"
FAN_PROVIDER = "anthropic-platform"
FAN_MODELS = ("claude-opus-5-5", "claude-opus-5-6", "claude-sonnet-4-6")
# What nobody lends to a phone for a test: the vault, and what Connected Devices decides by itself.
NOT_LENT = ("CLAUSTRUM", "CALLOSUM")


def say(*words):
    print(time.strftime("%H:%M:%SZ", time.gmtime()), *words, flush=True)


def clean(raw):
    text = re.sub(r"\x1b\[[0-9;?]*[a-zA-Z]|\r", "", raw.decode(errors="replace")).replace(WORD, "********")
    text = re.sub(r"ckpair:\S+", "ckpair:…", text)
    return "\n".join(line for line in text.split("\n") if line.strip() and not set(line) <= set("▀▄█ "))


class Terminal:
    """One command of ck in a terminal of its own, with somebody in front of it who says yes with the password."""

    def __init__(self, *arguments):
        self.pid, self.fd = pty.fork()
        if self.pid == 0:
            os.environ["TERM"] = "dumb"
            os.execv(CK, ["ck", *arguments])
        self.raw, self.asked, self.code = b"", 0, None

    def reads(self, seconds):
        """False when the command has ended."""
        if select.select([self.fd], [], [], seconds)[0]:
            try:
                part = os.read(self.fd, 65536)
            except OSError:
                part = b""
            if not part:
                self.code = os.waitstatus_to_exitcode(os.waitpid(self.pid, 0)[1])
                return False
            self.raw += part
            if re.search(rb"[Pp]assword: ?$", self.raw[self.asked:]):
                self.asked = len(self.raw)
                time.sleep(0.2)
                self.types(WORD)
            # The page that sets up "Verify it's you" offers this first: yes.
            if re.search(rb"Choose an answer \[\d+\]: ?$", self.raw[self.asked:]):
                self.asked = len(self.raw)
                self.types("1")
        return True

    def types(self, words):
        os.write(self.fd, (words + "\n").encode())

    def ends(self, limit=120):
        end = time.monotonic() + limit
        while self.reads(0.2):
            if time.monotonic() > end:
                os.kill(self.pid, 9)
        return clean(self.raw)


def ck(*arguments, limit=120, shows=True):
    terminal = Terminal(*arguments)
    said = terminal.ends(limit)
    if shows:
        say("ck", " ".join(arguments)[:120], "→", terminal.code, "\n" + said[-1500:])
    return terminal.code, said


def when_ready(*arguments, tries=40):
    """Right after a start the lists may still wait for the message hub."""
    for _ in range(tries):
        code, said = ck(*arguments, shows=False)
        if not re.search(r"hub_not_ready|hub_unavailable|not_ready|try again", said) or code == 0:
            break
        time.sleep(5)
    say("ck", " ".join(arguments)[:120], "→", code, "\n" + said[-1200:])
    return code, said


def pairs(kind, group, words_of, limit=100):
    """Shows a code and types the words that `words_of` gets from the device for it. Says whether the computer has confirmed."""
    terminal = Terminal("callosum", "pair", "--qr", "--class", kind, *(["--group", group] if group else []))
    end, words = time.monotonic() + limit, None
    while time.monotonic() < end and terminal.reads(0.2):
        code = re.search(rb"ckpair:[0-9]+/[A-Za-z0-9_-]+(?=\s)", terminal.raw)
        if code and words is None:
            words = words_of(code[0].decode())
            # Whoever signs in first has taken minutes for it.
            end = time.monotonic() + limit
        if words and b"Type the four words" in terminal.raw:
            terminal.types(" ".join(words))
            words = ()
    said = clean(terminal.raw)
    say(f"pairing a {kind}: exit {terminal.code}\n" + said[-1500:])
    if kind == "phone":
        # With the code as it's drawn, to see how large it is and whether a camera could read it. It has expired long before.
        (PAIR / "pairing-terminal.raw").write_bytes(terminal.raw.replace(WORD.encode(), b"********"))
    return terminal.code == 0


def answers(question, answer, *arguments, limit=60):
    """A command that asks something, with the answer that a person types."""
    terminal, end, asked = Terminal(*arguments), time.monotonic() + limit, False
    while time.monotonic() < end and terminal.reads(0.2):
        if not asked and question.encode() in terminal.raw:
            terminal.types(answer)
            asked = True
    said = clean(terminal.raw)
    say("ck", " ".join(arguments), f"→ {terminal.code}, asked: {asked}\n" + said[-1500:])
    return terminal.code, said


class App:
    """The makers' app without a screen, fed-app-stdio. One process is one device."""

    def __init__(self, name):
        self.process = subprocess.Popen(
            [os.environ.get("APP", "target/walk/fed-app-stdio")], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
            text=True, env={**os.environ, "CALLOSUM_ALLOW_INSECURE_ENROLLMENT": "1"},
        )
        self.lines, self.last = [], 0
        threading.Thread(target=self.hears, daemon=True).start()
        joined = self.ends(self.asks("join", control_url=SERVICE, account_id=ACCOUNT, account_token=(PAIR / "token").read_text(), signin_context=(PAIR / "context").read_text(), device_name=name))
        say("the app joined:", "ok" in joined or joined)
        time.sleep(2)
        if not pairs("app", None, self.words):
            raise SystemExit("the app isn't paired")
        self.finds(self.pairing, lambda line: "granted" in line.get("event", {}) or "error" in line, 20)
        yes = self.ends(self.asks("pair_confirm", pair=self.pairing, accepted=True), 20)
        say("the person's yes in the app:", json.dumps(yes)[:200])
        say("the app is paired:", json.dumps(self.ends(self.pairing))[:200])

    def hears(self):
        for line in self.process.stdout:
            self.lines.append(json.loads(line))

    def asks(self, op, **members):
        self.last += 1
        self.process.stdin.write(json.dumps({"id": self.last, "op": op, **members}) + "\n")
        self.process.stdin.flush()
        return self.last

    def finds(self, number, fits, limit):
        end = time.monotonic() + limit
        while time.monotonic() < end:
            found = next((line for line in self.lines if line["id"] == number and fits(line)), None)
            if found:
                return found
            time.sleep(0.05)
        return {"error": {"code": "no answer in time"}}

    def ends(self, number, limit=120):
        return self.finds(number, lambda line: "ok" in line or "error" in line, limit)

    def words(self, code):
        self.pairing = self.asks("pair", code=code)
        found = self.finds(self.pairing, lambda line: "words" in line.get("event", {}) or "error" in line, 40)
        return found.get("event", {}).get("words") or [f"no words: {found}"]

    def call(self, module, method, params, limit=60):
        """The answer, or the refusal."""
        said = self.ends(self.asks("call", module=module, method=method, params=params, timeout_ms=limit * 1000), limit + 10)
        reply = said.get("ok", {}).get("reply", said)
        return reply.get("result", reply) if isinstance(reply, dict) else reply


def project_id(name):
    found = re.search(rf"(pj-[0-9a-f]+)\s+{re.escape(name)}\b", ck("projects", "list", shows=False)[1])
    return found and found[1]


def opencode():
    if ck("harness", "install", "opencode", limit=155)[0]:
        return False
    code, said = ck("harness", "status", "--json", limit=30, shows=False)
    if code:
        say("Fan: no harness status", said[-400:])
        return False
    row = next(one for one in json.loads(said)["result"]["harnesses"] if one["harness"] == "opencode")
    say("Fan: OpenCode", row)
    if row["state"] != "ready" or row.get("source") != "thalamus" or row.get("switched_off"):
        return False
    program = Path(row["path"])
    data = next(folder.parent for folder in program.parents if folder.name == "harnesses")
    cache = data / "harness-versions.cache.json"
    if cache.exists():
        versions = json.loads(json.loads(cache.read_text())["document"])["harnesses"]["opencode"]["versions"]
        for version in versions:
            if version["version"] == row["version"]:
                archive = version["artifacts"]["linux-x64"]
                say("Fan: OpenCode", row["version"], archive.get("bytes", "unknown"), "bytes from", archive["url"])

    # A deployment cannot name a program in the managed store. Use a copy of the program that the installer checked.
    copy = Path(os.environ["RUNNER_TEMP"]) / "opencode"
    shutil.copy2(program, copy)
    plugin, = (data / "host-plugins").glob("opencode2-????????????")
    # The gateway for Mina is not an OpenCode provider. The test supplies the address and a dummy key directly.
    provider = {
        "npm": "@ai-sdk/anthropic", "name": "Local model",
        "options": {"baseURL": "http://127.0.0.1:4010/v1", "apiKey": "not-a-real-key"},
        "models": {name: {"name": name, "limit": {"context": 200000, "output": 8192}} for name in FAN_MODELS},
    }
    with (data / "config.json").open("x") as file:
        json.dump({"format": 2, "opencode2": {
            "executable": str(copy), "plugin": str(plugin), "providers": {"provider": {FAN_PROVIDER: provider}},
        }}, file)
    say("Fan: the OpenCode test uses a local provider, not the sign-in plugin")
    return True


def hire(project, name, harness="broca"):
    fan = harness == "opencode2"
    route = {"runner_module": "thalamus-harness", "harness": harness} if fan else {"runner_module": "broca"}
    provider = FAN_PROVIDER if fan else MODEL
    placement = {"project_id": project_id(project)}
    if fan:
        # Mina is the head of the project. The router checks for a provider in the vault.
        placement["hire"] = True
        if ck("auth", "put", "--id", "apikey:anthropic", "--payload-file", str(PAIR / "key.txt"))[0]:
            return False
    app, hired = App("a desk for Fan" if fan else "a desk without a screen"), {}
    for tries in range(60):
        choices = app.call("striatum", "route.head_choices", route)
        fitting = [one for one in choices.get("models") or [] if one.get("provider") == provider
                   and (one.get("model") in FAN_MODELS if fan else "opus" in one.get("model", "").lower())]
        if fitting:
            one = fitting[0]
            model = {"provider": provider, "model": one["model"]}
            say("hiring", name, "on", harness, model)
            hired = app.call("prefrontal", "agent.hire", {
                "request_key": str(uuid.uuid4()), "name": name, "tag": name.lower(), "purpose": "Work in the project.",
                "placement": placement, "harness": harness, "model": model, "persona": {"package": HEAD},
            })
            if hired.get("code") not in ("persona_not_ready", "model_not_offered"):
                break
        if tries % 6 == 0:
            say("waits:", hired.get("code") or f"{len(choices.get('models') or [])} models, none fit {provider}; {json.dumps(choices)[:300]}")
        time.sleep(5)
    say("hired:", json.dumps(hired)[:900])
    if hired.get("state") != "started" or not hired.get("agent_id"):
        return False
    end = time.monotonic() + 90
    while time.monotonic() < end:
        rows = app.call("prefrontal", "fleet.status", {}).get("agents") or []
        mine = next((row for row in rows if row.get("agentId") == hired.get("agent_id")), {})
        if mine.get("residence") and mine.get("activity") == "idle":
            break
        time.sleep(3)
    say("it is:", json.dumps(mine)[:500])
    if not fan:
        return True
    residence = mine.get("residence") or {}
    if residence.get("harness") != harness or not residence.get("session"):
        say("Fan has no OpenCode chat:", residence)
        return False
    say("Fan on OpenCode:", residence)
    sent = enqueue(app, residence, "DAY-NOTE garden")
    if sent.get("ok") is not True:
        say("Fan did not accept the earlier message. Try the chat on the phone anyway.")
    return True


def enqueue(app, residence, text):
    sent = app.call("occipital", "session.enqueue_user_message", {"session": residence["session"], "harness": residence["harness"], "clientMessageId": str(uuid.uuid4()), "text": text})
    say("sent:", json.dumps(sent)[:400])
    return sent


def says(name, text):
    app = App("a desk without a screen")
    rows = app.call("prefrontal", "fleet.status", {}).get("agents") or []
    known = ck("agents", "list", shows=False)[1]
    agent = re.search(rf"(agent_[0-9a-f]+)\s+{re.escape(name)}\b", known)[1]
    residence = next(row for row in rows if row["agentId"] == agent)["residence"]
    enqueue(app, residence, text)


def operations():
    """The app's own table of what it asks for."""
    rust = Path(os.environ.get("RUST", "rust")) / "phone-wire/src"
    names = dict(re.findall(r'pub const (\w+): &str = "([^"]+)"', (rust / "services.rs").read_text()))
    table = (rust / "operations.rs").read_text().split("pub const OPERATIONS", 1)[1].split("];", 1)[0]
    return [(names[service], name) for service, name in re.findall(r'\(\s*([A-Z_]+),\s*"([^"]+)",', table) if service not in NOT_LENT]


def animals(*names):
    known = ck("agents", "list", shows=False)[1]
    genomes = (Path(__file__).parent / "animals.txt").read_text().split()
    rows = []
    for name, genome in zip(names, genomes):
        found = re.search(rf"(agent_[0-9a-f]+)\s+{re.escape(name)}\b", known)
        if found:
            rows.append({"agent_id": found[1], "avatar_genome": genome, "avatar_type": "creature.folded-paper", "avatar_version": 1})
    file = PAIR / "animals.json"
    file.write_text(json.dumps(rows))
    said = ck("agents", "avatars", "--manifest", str(file), "--replace", "--yes")[1]
    return f"{len(names)} avatar(s) applied" in said


def update(wanted):
    ck("upgrade", "--no-backup", limit=580)
    for _ in range(60):
        if "listen_addr: 0" in ck("module", "status", "callosum", limit=30, shows=False)[1]:
            break
        time.sleep(2)
    programs = Path(CK).parent.parent / "bin"
    versions = {}
    for name in ("ck-callosum", "ck-prefrontal", "ck-broca", "ck-claustrum", "ck-account"):
        versions[name] = subprocess.run([programs / name, "--version"], capture_output=True, text=True).stdout.split("\n")[0]
        say(versions[name])
    for command in (["--version"], ["module", "list"], ["config", "show", "callosum"], ["callosum", "devices", "list"]):
        ck(*command)
    return f" {wanted} " in versions["ck-callosum"]


def main():
    what, *given = sys.argv[1:]
    good = True
    if what == "enroll":
        good = ck("callosum", "enroll", "--account-file", str(PAIR / "token"), "--signin-context-file", str(PAIR / "context"), "--device-name", "studio")[0] == 0
    elif what == "group":
        # A file with "module operation" in each line makes a smaller group than everything that the app asks for.
        wanted = [line.split() for line in Path(given[1]).read_text().splitlines()] if len(given) > 1 else operations()
        added = [ck("callosum", "expose", "add", "--profile", given[0], "--module", service, "--operation", name, shows=False)[0] == 0 for service, name in wanted]
        say(f"the group {given[0]} has {sum(added)} of {len(added)} operations")
    elif what == "key":
        (PAIR / "key.txt").write_text("not-a-real-key")
        good = ck("auth", "put", "--id", f"apikey:{MODEL}", "--payload-file", str(PAIR / "key.txt"), "--gateway-base-url", "http://127.0.0.1:4010", "--gateway-auth-header", "x-api-key", "--gateway-auth-scheme", "raw", "--provider-id", MODEL)[0] == 0
    elif what == "project":
        when_ready("projects", "register", *given)
        when_ready("workspaces", "assign", project_id(given[0]) or "none", "wk-home")
        good = bool(project_id(given[0]))
    elif what == "hire":
        good = hire(*given)
    elif what == "opencode":
        good = opencode()
    elif what == "fan":
        good = hire(given[0], "Fan", "opencode2")
    elif what == "settings":
        # `ck config apply` needs a paired phone or the app for a changed file. Without protection the file counts at once.
        if ck("config", "show", "callosum", shows=False)[1].count("127.0.0.1:4700") != 2:
            ck("config", "protect", "off")
    elif what == "update":
        good = update(*given)
    elif what == "animals":
        good = animals(*given)
    elif what == "says":
        says(*given)
    else:
        good = ck(*given, limit=580)[0] == 0
    raise SystemExit(0 if good else 1)


if __name__ == "__main__":
    main()
