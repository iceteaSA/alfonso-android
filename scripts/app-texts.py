#!/usr/bin/env python3
"""The app's own sentences on their way to a translator, and their translations on the way back.

scripts/app-texts.py export <folder>                             writes <folder>/en/<area>.json: each sentence with its note
scripts/app-texts.py import <folder> <language>                  makes values-<language>/strings.xml of <folder>/<language>/*.json
scripts/app-texts.py import <folder> <language> --for-people     the same, and from now on the released app has this language, too
scripts/app-texts.py changed <commit>                            lists as JSON the sentences whose English has changed since

A new language goes to words/src/debug/res, so only test builds have it. Once somebody who speaks it has read the sentences that protect
people, --for-people moves it to words/src/main/res. After that every import goes there, also without --for-people.

A translator gets a sentence with names between braces for what the app puts in, "Waiting for {computer}", and without Android's own signs.
How the English, its notes and its areas are written stands at the top of words/src/main/res/values/strings.xml. The sentences of page/ stand in
a small file of their own, words/src/page/res/values/strings.xml, and go the same way.
"""
import json
import re
import subprocess
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# The app's sentences, and those of page/, whose build takes only this folder. Its process shows a web page and loads as little as possible.
RESOURCES = Path("words/src/main/res")
OF_PAGES = Path("words/src/page/res")
FOLDERS = (RESOURCES, OF_PAGES)
# What stands above is in every build. A language that isn't for people yet stands here, and only a test build has it.
FOR_TESTS = {RESOURCES: Path("words/src/debug/res"), OF_PAGES: Path("words/src/pageDebug/res")}
PLACE_TAG = "{urn:oasis:names:tc:xliff:document:1.2}g"
PLACE = re.compile(r"%(\d+)\$([sd])")
NAME = re.compile(r"\{([a-z_]+)\}")
# How the iPhone writes such a name in its own areas.
IPHONES_NAME = re.compile(r"%\(([a-z_]+)\)(?:@|lld)")
AREA = re.compile(r"\[([a-z][a-z-]*)\] (.+)", re.S)
OURS_ALONE = "Not for translators:"
# This sentence isn't one: it says of which language a file is, and the app asks for it.
LANGUAGE = "app_language"
# The forms that a count can need, for each language that the apps have.
FORMS = {"tr": ("one", "other"), "de": ("one", "other"), "es": ("one", "many", "other"), "fr": ("one", "many", "other"), "zh-Hans": ("other",)}
ESCAPES = {"n": "\n", "t": "\t", "'": "'", '"': '"', "\\": "\\", "@": "@", "?": "?"}


class Text:
    """One form of a sentence: as a translator reads it, and which of Android's places belongs to each name."""

    def __init__(self, element, key):
        self.android = "".join(element.itertext())
        self.places = []
        parts = [unescaped(element.text or "", key)]
        for child in element:
            place = PLACE.fullmatch("".join(child.itertext()))
            if child.tag != PLACE_TAG or not place or not child.get("id"):
                raise SystemExit(f"{key}: only a place with a name can stand inside a sentence")
            self.places.append((child.get("id"), place[0]))
            parts += ["{" + child.get("id") + "}", unescaped(child.tail or "", key)]
        self.text = "".join(parts)
        if PLACE.search(self.text):
            raise SystemExit(f"{key}: a place has no name")


class Sentence:
    def __init__(self, key, element, area, notes):
        self.key, self.area, self.note = key, area, " ".join(notes)
        self.is_translated = element.get("translatable") != "false"
        if element.tag == "string":
            self.forms = {None: Text(element, key)}
        else:
            self.forms = {item.get("quantity"): Text(item, key) for item in element if item.tag == "item"}

    @property
    def english(self):
        return self.forms[None].text if None in self.forms else {form: text.text for form, text in self.forms.items()}

    @property
    def android(self):
        return self.forms[None].android if None in self.forms else {form: text.android for form, text in self.forms.items()}


def unescaped(text, key):
    if "{" in text or "}" in text:
        raise SystemExit(f"{key}: braces are only for the names of places")

    def sign(match):
        if match[1]:
            return chr(int(match[1], 16))
        if match[2] not in ESCAPES:
            raise SystemExit(f"{key}: \\{match[2]} isn't known here")
        return ESCAPES[match[2]]

    return re.sub(r"\\(?:u([0-9A-Fa-f]{4})|(.))", sign, text, flags=re.S)


def escaped(text):
    text = text.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
    text = re.sub(r"""[\\'"]""", lambda sign: "\\" + sign[0], text).replace("\n", "\\n").replace("\t", "\\t")
    if text[:1] in ("@", "?"):
        text = "\\" + text
    # Android makes one space of several and takes those at an end away.
    return re.sub(r"^ | $|(?<= ) ", r"\\u0020", text)


def parsed(xml):
    """All sentences in the order of the file. A file from an old commit names no areas, and its sentences have None there."""
    root = ET.fromstring(xml, ET.XMLParser(target=ET.TreeBuilder(insert_comments=True)))
    sentences, area, about, own = {}, None, "", []
    for element in root:
        if element.tag is ET.Comment:
            comment = " ".join(element.text.split())
            if start := AREA.fullmatch(comment):
                area, about = start[1], start[2]
            elif not comment.startswith(OURS_ALONE):
                own.append(comment)
            continue
        key = element.get("name")
        if key in sentences:
            raise SystemExit(f"{key} is there twice")
        if key != LANGUAGE:
            sentences[key] = Sentence(key, element, area, [about, *own] if about else own)
        own = []
    return sentences


def english_of(resources):
    return resources / "values/strings.xml"


def ours_in(resources):
    return parsed((ROOT / english_of(resources)).read_text())


def ours():
    """Both files as one. The app has one table of sentences, so a key can't be in both."""
    sentences = {}
    for resources in FOLDERS:
        its = ours_in(resources)
        if twice := sentences.keys() & its.keys():
            raise SystemExit(f"{min(twice)} is there twice")
        sentences.update(its)
    return sentences


def dump(value):
    return json.dumps(value, ensure_ascii=False, indent=1) + "\n"


def export(folder):
    areas = {}
    for sentence in ours().values():
        if not sentence.is_translated:
            continue
        if not sentence.area:
            raise SystemExit(f"{sentence.key} is in no area")
        areas.setdefault(sentence.area, {})[sentence.key] = {"en": sentence.english, **({"note": sentence.note} if sentence.note else {})}
    place = Path(folder) / "en"
    place.mkdir(parents=True, exist_ok=True)
    for area, sentences in sorted(areas.items()):
        (place / f"{area}.json").write_text(dump(sentences))
        print(f"{len(sentences):5} {area}")
    print(f"{sum(map(len, areas.values()))} sentences in {len(areas)} areas")


def in_android(text, english, every):
    """The translation with Android's places, and the names of the English that it lacks. A sentence can say one thing twice, so the second
    {computer} gets the second place.

    `every` is the form of the English that has all places, whichever form this is.
    """
    places = {}
    for name, place in english.places:
        places.setdefault(name, []).append(place)
    # "One file" has no number in English. French says "one" also of zero, so there the number has to stand.
    for name, place in every.places:
        if name not in dict(english.places):
            places.setdefault(name, []).append(place)
    used = {name: 0 for name in places}

    def place(match):
        name = match[1]
        if name not in places:
            raise ValueError(f"it has a place {{{name}}} that the English hasn't")
        at = min(used[name], len(places[name]) - 1)
        used[name] += 1
        return places[name][at]

    if PLACE.search(text):
        raise ValueError("it has one of Android's places in place of a name")
    pieces = NAME.split(text)
    if any("{" in piece or "}" in piece for piece in pieces[::2]):
        raise ValueError("it has a brace that belongs to no place")
    # The signs of the text are escaped first. Those of a place mean something to Android.
    done = NAME.sub(place, escaped(text))
    return done, [name for name, _ in english.places if not used[name]]


def translated(sentence, entry, language):
    """The finished forms. Raises a ValueError with the reason if this translation can't be taken."""
    if entry.get("en") != sentence.english:
        raise ValueError("its English has changed")
    text = entry.get("is")
    if not text:
        raise ValueError("it has no translation yet")
    if None in sentence.forms:
        if not isinstance(text, str):
            raise ValueError("it has forms for a count, and the English has none")
        done, missing = in_android(text, sentence.forms[None], sentence.forms[None])
        if missing:
            raise ValueError(f"{{{missing[0]}}} is missing")
        return {None: done}
    if not isinstance(text, dict):
        raise ValueError("it needs a form for each count")
    if missing := [form for form in FORMS[language] if not text.get(form)]:
        raise ValueError(f"the form \"{missing[0]}\" is missing")
    if more := [form for form in text if form not in FORMS[language]]:
        raise ValueError(f"{language} has no form \"{more[0]}\"")
    forms = {}
    for form in FORMS[language]:
        done, missing = in_android(text[form], sentence.forms.get(form, sentence.forms["other"]), sentence.forms["other"])
        # "One file" needs no number. Everything else has to be said in each form.
        count = next((name for name, place in sentence.forms["other"].places if PLACE.fullmatch(place)[1] == "1"), None)
        if missing := [name for name in missing if form != "one" or name != count]:
            raise ValueError(f"{{{missing[0]}}} is missing in \"{form}\"")
        forms[form] = done
    return forms


def folder_of(resources, language):
    """Android writes a language with a script or a region in a form of its own."""
    return resources / ("values-" + (f"b+{language.replace('-', '+')}" if "-" in language else language))


def place_of(resources, language, is_for_people):
    """The folder of the language, which is in one of the two places and never in both."""
    ours, tests = folder_of(resources, language), folder_of(FOR_TESTS[resources], language)
    if not is_for_people:
        return tests
    if (ROOT / tests).is_dir():
        # Everything in it comes along: a language that is written from the right has a second file there, made by hand.
        (ROOT / ours).mkdir(parents=True, exist_ok=True)
        for file in (ROOT / tests).iterdir():
            file.replace(ROOT / ours / file.name)
        (ROOT / tests).rmdir()
    return ours


def written(resources, language, taken):
    # Only the large file says which language it is in: the app asks for one, and has one table for both files.
    marks = [f'    <string name="{LANGUAGE}">{language}</string>'] if resources == RESOURCES else []
    lines = [
        '<?xml version="1.0" encoding="utf-8"?>',
        "<!-- Written by scripts/app-texts.py import. A change belongs into the translation that it was made of. -->",
        "<!-- Lint's list of German misspellings has \"seit dem\", which is right before a noun. And French says \"one\" also of zero, but nothing happens every 0 hours. -->",
        '<resources xmlns:tools="http://schemas.android.com/tools" tools:ignore="ImpliedQuantity,Typos">',
        *marks,
    ]
    for key, forms in taken.items():
        if None in forms:
            lines.append(f'    <string name="{key}">{forms[None]}</string>')
        else:
            items = [f'        <item quantity="{form}">{text}</item>' for form, text in forms.items()]
            lines += [f'    <plurals name="{key}">', *items, "    </plurals>"]
    return "\n".join([*lines, "</resources>", ""])


def bring_in(folder, language, word=None):
    if word not in (None, "--for-people"):
        raise SystemExit(__doc__)
    if language not in FORMS:
        raise SystemExit(f"the forms of {language} aren't known: add them to FORMS in scripts/app-texts.py")
    files = sorted((Path(folder) / language).glob("*.json"))
    if not files:
        raise SystemExit(f"there are no translations in {Path(folder) / language}")
    # The iPhone's areas have sentences that both apps share. A translation in one of Android's areas goes before one in those.
    entries, elsewhere = {}, set()
    sentences = ours()
    for file in sorted(files, key=lambda file: file.name.startswith("iphone-")):
        text = file.read_text()
        if file.name.startswith("iphone-"):
            text = IPHONES_NAME.sub(r"{\1}", text)
        for key, entry in json.loads(text).items():
            # A key can also be the name of something that Android has and nobody translates.
            if file.name.startswith("iphone-") and (key not in sentences or not sentences[key].is_translated):
                elsewhere.add(key)
            else:
                entries.setdefault(key, []).append((file.name, entry))
    taken, left = {}, {}
    for key, sentence in sentences.items():
        if not sentence.is_translated:
            continue
        reasons = []
        for name, entry in entries.get(key, []):
            try:
                taken[key] = translated(sentence, entry, language)
                break
            except ValueError as reason:
                reasons.append(f"{name}: {reason}")
        else:
            left[key] = "; ".join(reasons) or "nobody has translated it"
    for key in entries:
        if key not in sentences:
            left[key] = "the app has no such sentence"
        elif not sentences[key].is_translated:
            left[key] = "it isn't translated"
    for key, reason in left.items():
        print(f"left out: {key}: {reason}")
    is_for_people = word is not None or (ROOT / folder_of(RESOURCES, language)).is_dir()
    for resources in FOLDERS:
        its = {key: taken[key] for key in ours_in(resources) if key in taken}
        target = place_of(resources, language, is_for_people) / "strings.xml"
        (ROOT / target).parent.mkdir(parents=True, exist_ok=True)
        (ROOT / target).write_text(written(resources, language, its))
        print(f"{len(its)} sentences in {target}")
    print(f"{len(left)} left out, {len(elsewhere)} are the iPhone's alone")


def changed(commit):
    """As Android has them, because an older file has no names for its places. null where a side has no such sentence."""
    old = {}
    for resources in FOLDERS:
        file = english_of(resources).as_posix()
        # An older commit has no file for page/ yet.
        if resources == RESOURCES or subprocess.run(["git", "ls-tree", "--name-only", commit, file], cwd=ROOT, check=True, stdout=subprocess.PIPE).stdout:
            old.update(older(subprocess.run(["git", "show", f"{commit}:{file}"], cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True).stdout))
    was, now = ({key: sentence.android for key, sentence in side.items()} for side in (old, ours()))
    print(dump({key: {"was": was.get(key), "now": now.get(key)} for key in [*was, *(key for key in now if key not in was)] if was.get(key) != now.get(key)}), end="")


def older(xml):
    """A file from before the places had names is read like one of today."""
    if "urn:oasis:names:tc:xliff:document:1.2" not in xml:
        xml = PLACE.sub(lambda place: f'<g xmlns="{PLACE_TAG[1:-2]}" id="place">{place[0]}</g>', re.sub(r"<!--.*?-->", "", xml, flags=re.S))
    return parsed(xml)


def main(words):
    known = {"export": (export, (1,)), "import": (bring_in, (2, 3)), "changed": (changed, (1,))}
    if not words or words[0] not in known or len(words) - 1 not in known[words[0]][1]:
        raise SystemExit(__doc__)
    known[words[0]][0](*words[1:])


if __name__ == "__main__":
    main(sys.argv[1:])
