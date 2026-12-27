#!/usr/bin/env python3
"""Lets chance touch the app: as many events and seeds as scripts/walk/plan.json says. A seed after which the app has ended is played a second time.

    scripts/walk/chance.py FOLDER
"""
import json
import re
import subprocess
import sys
import threading
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from phone import APP, Phone, shell

PLAN = json.loads((Path(__file__).parent / "plan.json").read_text())
SEEDS, EVENTS, PAUSE = PLAN["seeds"], PLAN["events"], 40


def pictures(folder, stop):
    """One picture every few seconds, and only the last forty stay: what a person needs to see how it came to a crash."""
    number = 0
    while not stop.is_set():
        raw = subprocess.run(["adb", "exec-out", "screencap", "-p"], capture_output=True).stdout
        (folder / f"{number % 40:02}.png").write_bytes(raw)
        (folder / f"{number % 40:02}.txt").write_text(shell("date +%H:%M:%S.%N"))
        number += 1
        stop.wait(1.5)


def plays(folder, seed, time_):
    name = f"seed-{seed}-{time_}"
    shell(f"am force-stop {APP}; pm clear {APP}; logcat -b all -c")
    # Chance would need long for the questions before the home page.
    phone = Phone(folder)
    phone.fresh()
    phone.eyes.kill()
    seen = folder / name
    seen.mkdir(parents=True, exist_ok=True)
    stop = threading.Event()
    beside = threading.Thread(target=pictures, args=(seen, stop))
    if time_ > 1:
        beside.start()
    said = subprocess.run(
        ["adb", "shell", f"monkey -p {APP} -s {seed} --throttle {PAUSE} --pct-syskeys 0 --pct-anyevent 0 -v -v {EVENTS}"],
        capture_output=True, text=True, errors="replace", timeout=3600,
    ).stdout
    stop.set()
    if time_ > 1:
        beside.join()
    (folder / f"{name}.txt").write_text(said[-400_000:])
    crash = shell("logcat -d -b crash")
    (folder / f"{name}-crash.txt").write_text(crash)
    (folder / f"{name}-log.txt").write_text(shell("logcat -d -v time -t 6000"))
    injected = re.search(r"Events injected: (\d+)", said)
    ended = re.search(r"^// (CRASH|NOT RESPONDING).*$", said, re.M)
    print(f"RESULT {name}: {injected.group(1) if injected else '?'} events, {ended.group(0) if ended else 'no crash'}", flush=True)
    if ended or crash.strip():
        print(crash[:6000], flush=True)
    return bool(ended) or APP in crash


def main():
    folder = Path(sys.argv[1])
    # A page for those who build the app has icons of its own, and no person has them.
    for page in ("TryPage", "TryWebPages"):
        print(shell(f"pm disable {APP}/io.cortexkit.alfonso.{page}").strip())
    for seed in SEEDS:
        if plays(folder, seed, 1):
            plays(folder, seed, 2)


if __name__ == "__main__":
    main()
