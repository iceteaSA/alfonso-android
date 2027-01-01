#!/usr/bin/env python3
"""The way of the app's sentences to a translator and back, with a small file of made-up ones and with the real one."""
import contextlib
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.dont_write_bytecode = True

from support import script

texts = script("app-texts")

NAMES = 'xmlns:xliff="urn:oasis:names:tc:xliff:document:1.2"'
SMALL = f"""<?xml version="1.0" encoding="utf-8"?>
<!-- For translators. -->
<resources {NAMES}>
    <!-- Not for translators: the language. -->
    <string name="app_language">en</string>

    <!-- [garden] The page with the gardens. -->
    <!-- Button. A command. -->
    <string name="open">Open</string>
    <string name="move">Move <xliff:g id="fonso" example="Mila">%1$s</xliff:g> to <xliff:g id="computer" example="Studio">%2$s</xliff:g> &amp; don\\'t wait\\nHere</string>
    <!-- Not for translators: only a sign. -->
    <string name="both" translatable="false"><xliff:g id="first" example="a">%1$s</xliff:g> · <xliff:g id="second" example="b">%2$s</xliff:g></string>

    <!-- [files] What lies in a folder. -->
    <!-- Below a folder. -->
    <plurals name="files">
        <item quantity="one"><xliff:g id="count" example="1">%1$d</xliff:g> file in <xliff:g id="path" example="/a">%2$s</xliff:g></item>
        <item quantity="other"><xliff:g id="count" example="3">%1$d</xliff:g> files in <xliff:g id="path" example="/a">%2$s</xliff:g></item>
    </plurals>
    <string name="twice"><xliff:g id="computer" example="Studio">%2$s</xliff:g> is <xliff:g id="computer" example="Studio">%3$s</xliff:g>, says <xliff:g id="fonso" example="Mila">%1$s</xliff:g></string>
</resources>
"""

# The small file of the module that shows a web page.
PAGE = f"""<resources {NAMES}>
    <!-- [garden] Around a web page. -->
    <!-- Button. A command. -->
    <string name="page_open">Open</string>
</resources>
"""


class Small(unittest.TestCase):
    def setUp(self):
        self.root = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.root)
        self.folder = self.root / "texts"
        self.write(SMALL)
        self.write("<resources />", texts.OF_PAGES)
        patch = mock.patch.object(texts, "ROOT", self.root)
        patch.start()
        self.addCleanup(patch.stop)

    def write(self, xml, resources=texts.RESOURCES):
        file = self.root / resources / "values/strings.xml"
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(xml)

    def run_it(self, *words):
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            texts.main([str(word) for word in words])
        return said.getvalue()

    def english(self, area):
        return json.loads((self.folder / "en" / f"{area}.json").read_text())

    def translate(self, language, **files):
        place = self.folder / language
        place.mkdir(parents=True, exist_ok=True)
        for area, entries in files.items():
            (place / f"{area.replace('_', '-')}.json").write_text(json.dumps(entries))

    def result(self, folder, place="debug"):
        return (self.root / "words/src" / place / "res" / folder / "strings.xml").read_text()

    def test_what_goes_out(self):
        said = self.run_it("export", self.folder)
        self.assertEqual(["files.json", "garden.json"], sorted(file.name for file in (self.folder / "en").iterdir()))
        self.assertEqual({
            "open": {"en": "Open", "note": "The page with the gardens. Button. A command."},
            "move": {"en": "Move {fonso} to {computer} & don't wait\nHere", "note": "The page with the gardens."},
        }, self.english("garden"))
        self.assertEqual({"one": "{count} file in {path}", "other": "{count} files in {path}"}, self.english("files")["files"]["en"])
        self.assertIn("4 sentences in 2 areas", said)

    def test_there_and_back(self):
        self.run_it("export", self.folder)
        garden, files = self.english("garden"), self.english("files")
        self.translate(
            "fr",
            garden={
                "open": {"en": garden["open"]["en"], "is": "Ouvrir"},
                "move": {"en": garden["move"]["en"], "is": "Sur {computer}, l'\"ami\" {fonso} & <moi>\n@"},
            },
            files={
                "files": {"en": files["files"]["en"], "is": {"one": "Un fichier dans {path}", "many": "{count} de fichiers dans {path}", "other": "Dans {path} : {count} fichiers"}},
                "twice": {"en": files["twice"]["en"], "is": "{fonso} : {computer} = {computer}"},
            },
        )
        self.assertIn("4 sentences", self.run_it("import", self.folder, "fr"))
        made = self.result("values-fr")
        self.assertIn('<string name="app_language">fr</string>', made)
        # The two places have changed sides, and every sign that means something to Android has its mark.
        self.assertIn("""<string name="move">Sur %2$s, l\\'\\"ami\\" %1$s &amp; &lt;moi&gt;\\n@</string>""", made)
        self.assertIn('<item quantity="one">Un fichier dans %2$s</item>', made)
        self.assertIn('<item quantity="many">%1$d de fichiers dans %2$s</item>', made)
        self.assertIn('<item quantity="other">Dans %2$s : %1$d fichiers</item>', made)
        self.assertIn('<string name="twice">%1$s : %2$s = %3$s</string>', made)
        self.assertNotIn("both", made)
        self.compiles("values-fr")

    def test_a_name_as_the_iphone_writes_it(self):
        self.run_it("export", self.folder)
        shared = {"en": "Move %(fonso)@ to %(computer)@ & don't wait\nHere", "is": "%(computer)@: %(fonso)@"}
        self.translate("de", iphone_garden={"move": shared})
        self.run_it("import", self.folder, "de")
        self.assertIn('<string name="move">%2$s: %1$s</string>', self.result("values-de"))

    def compiles(self, folder):
        if "ANDROID_HOME" not in os.environ:
            self.skipTest("Android's compiler needs scripts/android-env.sh")
        newest = max(Path(os.environ["ANDROID_HOME"], "build-tools").iterdir(), key=lambda version: [int(part) for part in version.name.split(".") if part.isdigit()])
        file = self.root / "words/src/debug/res" / folder / "strings.xml"
        done = subprocess.run([newest / "aapt2", "compile", "-o", self.root, file], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        self.assertEqual((0, ""), (done.returncode, done.stdout))

    def test_the_sentences_around_a_web_page_go_the_same_way_and_come_back_into_their_own_file(self):
        self.write(PAGE, texts.OF_PAGES)
        self.run_it("export", self.folder)
        self.assertEqual({"en": "Open", "note": "Around a web page. Button. A command."}, self.english("garden")["page_open"])
        self.translate("de", garden={"open": {"en": "Open", "is": "Öffnen"}, "page_open": {"en": "Open", "is": "Aufmachen"}})
        self.run_it("import", self.folder, "de")
        its = self.result("values-de", "pageDebug")
        self.assertIn('<string name="page_open">Aufmachen</string>', its)
        self.assertNotIn('name="open"', its)
        # Two marks for the language in one app would be one too many.
        self.assertNotIn("app_language", its)
        self.assertNotIn("page_open", self.result("values-de"))
        self.run_it("import", self.folder, "de", "--for-people")
        self.assertEqual(its, self.result("values-de", "page"))
        self.assertFalse((self.root / "words/src/pageDebug/res/values-de").exists())
        self.write(PAGE.replace("page_open", "open"), texts.OF_PAGES)
        with self.assertRaisesRegex(SystemExit, "open is there twice"):
            self.run_it("export", self.folder)

    def test_chinese_has_a_folder_and_one_form_of_its_own(self):
        self.run_it("export", self.folder)
        english = self.english("files")["files"]["en"]
        self.translate("zh-Hans", files={"files": {"en": english, "is": {"other": "{path} 中有 {count} 个文件"}}})
        self.run_it("import", self.folder, "zh-Hans")
        made = self.result("values-b+zh+Hans")
        self.assertIn('<string name="app_language">zh-Hans</string>', made)
        self.assertIn('<item quantity="other">%2$s 中有 %1$d 个文件</item>', made)
        self.compiles("values-b+zh+Hans")

    def test_what_is_left_out_and_why(self):
        self.run_it("export", self.folder)
        move, files = self.english("garden")["move"]["en"], self.english("files")["files"]["en"]

        def reason(key, entry):
            shutil.rmtree(self.folder / "de", ignore_errors=True)
            self.translate("de", garden={key: entry})
            said = self.run_it("import", self.folder, "de")
            self.assertNotIn(f'name="{key}"', self.result("values-de"))
            return next(line for line in said.splitlines() if line.startswith(f"left out: {key}:"))

        self.assertIn("its English has changed", reason("open", {"en": "Open it", "is": "Öffnen"}))
        self.assertIn("no translation yet", reason("open", {"en": "Open"}))
        self.assertIn("{computer} is missing", reason("move", {"en": move, "is": "{fonso} umziehen"}))
        self.assertIn("a place {garden} that the English hasn't", reason("move", {"en": move, "is": "{fonso} {computer} {garden}"}))
        self.assertIn("belongs to no place", reason("move", {"en": move, "is": "{fonso} {computer} {Garten}"}))
        self.assertIn("one of Android's places", reason("move", {"en": move, "is": "{fonso} {computer} %1$s"}))
        self.assertIn('the form "one" is missing', reason("files", {"en": files, "is": {"other": "{count} {path}"}}))
        self.assertIn('de has no form "many"', reason("files", {"en": files, "is": {form: "{count} {path}" for form in ("one", "many", "other")}}))
        self.assertIn('{count} is missing in "other"', reason("files", {"en": files, "is": {"one": "{path}", "other": "{path}"}}))
        self.assertIn('{path} is missing in "one"', reason("files", {"en": files, "is": {"one": "eine", "other": "{count} {path}"}}))
        self.assertIn("it isn't translated", reason("both", {"en": "x", "is": "y"}))
        self.assertIn("no such sentence", reason("gone", {"en": "x", "is": "y"}))
        self.assertIn("left out: twice: nobody has translated it", self.run_it("import", self.folder, "de"))

    def test_a_language_is_for_tests_until_somebody_says_that_it_is_for_people(self):
        def places():
            return [place for place in ("main", "debug") if (self.root / "words/src" / place / "res/values-tr").exists()]

        def says(text, *more):
            self.translate("tr", garden={"open": {"en": "Open", "is": text}})
            said = self.run_it("import", self.folder, "tr", *more)
            self.assertIn(f">{text}<", self.result("values-tr", *places()))
            self.assertIn(f"words/src/{places()[0]}/res/values-tr/strings.xml", said)

        says("Aç")
        self.assertEqual(["debug"], places())
        says("Açın")
        self.assertEqual(["debug"], places())
        # Written by hand beside the sentences, for a language from the right.
        direction = self.root / "words/src/debug/res/values-tr/direction.xml"
        direction.write_text("<resources/>")
        says("Açar", "--for-people")
        self.assertEqual(["main"], places())
        self.assertEqual("<resources/>", (self.root / "words/src/main/res/values-tr/direction.xml").read_text())
        says("Açıl")
        self.assertEqual(["main"], places())
        with self.assertRaises(SystemExit):
            self.run_it("import", self.folder, "tr", "--for-all")

    def test_a_number_can_stand_where_the_english_has_none(self):
        self.write(SMALL.replace('<item quantity="one"><xliff:g id="count" example="1">%1$d</xliff:g> file in', '<item quantity="one">A file in'))
        self.run_it("export", self.folder)
        english = self.english("files")["files"]["en"]
        self.assertEqual("A file in {path}", english["one"])
        self.translate("fr", files={"files": {"en": english, "is": {"one": "{count} fichier dans {path}", "many": "{count} de {path}", "other": "{count} {path}"}}})
        self.run_it("import", self.folder, "fr")
        self.assertIn('<item quantity="one">%1$d fichier dans %2$s</item>', self.result("values-fr"))

    def test_a_sentence_of_both_apps_can_stand_in_an_area_of_the_iphone(self):
        self.translate("tr", iphone_garden={"open": {"en": "Open", "is": "Aç"}, "tap": {"en": "Tap", "is": "Dokun"}, "both": {"en": "Both", "is": "İkisi"}})
        self.assertIn("3 left out, 2 are the iPhone's alone", self.run_it("import", self.folder, "tr"))
        self.assertIn(">Aç<", self.result("values-tr"))
        # Our own area goes first, and an old translation there doesn't hide a good one.
        self.translate("tr", garden={"open": {"en": "Open", "is": "Açın"}})
        self.run_it("import", self.folder, "tr")
        self.assertIn(">Açın<", self.result("values-tr"))
        self.translate("tr", garden={"open": {"en": "Opens", "is": "Açar"}})
        self.run_it("import", self.folder, "tr")
        self.assertIn(">Aç<", self.result("values-tr"))

    def test_a_file_that_nobody_could_translate_is_refused(self):
        for wrong, why in (
            (SMALL.replace('<xliff:g id="fonso" example="Mila">%1$s</xliff:g> to', "%1$s to"), "a place has no name"),
            (SMALL.replace("<!-- [garden] The page with the gardens. -->", ""), "open is in no area"),
            (SMALL.replace('name="twice"', 'name="open"'), "open is there twice"),
            (SMALL.replace("Open<", "Open {it}<"), "braces"),
        ):
            self.write(wrong)
            with self.assertRaisesRegex(SystemExit, why):
                self.run_it("export", self.folder)
        with self.assertRaisesRegex(SystemExit, "forms of xx"):
            self.run_it("import", self.folder, "xx")

    def test_what_has_changed_since_a_commit(self):
        def git(*words):
            subprocess.run(["git", "-c", "user.name=Mila", "-c", "user.email=mila@example.com", "-c", "commit.gpgsign=false", *words], cwd=self.root, check=True, stdout=subprocess.PIPE)

        # Before the places had names and the sentences notes.
        self.write("""<resources><string name="app_language">en</string><!-- Moves --><string name="move">Send %1$s to %2$s</string>
            <string name="twice">%2$s is %3$s, says %1$s</string><string name="gone">Gone</string><string name="open">Open</string></resources>""")
        git("init", "-q")
        git("add", "words/src/main")
        git("commit", "-qm", "before")
        self.write(SMALL)
        self.write(PAGE, texts.OF_PAGES)
        self.assertEqual({
            "page_open": {"was": None, "now": "Open"},
            "move": {"was": "Send %1$s to %2$s", "now": "Move %1$s to %2$s & don\\'t wait\\nHere"},
            "gone": {"was": "Gone", "now": None},
            "both": {"was": None, "now": "%1$s · %2$s"},
            "files": {"was": None, "now": {"one": "%1$d file in %2$s", "other": "%1$d files in %2$s"}},
        }, json.loads(self.run_it("changed", "HEAD")))


class TheRealOne(unittest.TestCase):
    def test_every_sentence_comes_back_as_it_was(self):
        with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stdout(io.StringIO()):
            texts.export(folder)
            areas = {file.stem: json.loads(file.read_text()) for file in Path(folder, "en").iterdir()}
        going = {key: sentence for key, sentence in texts.ours().items() if sentence.is_translated}
        self.assertEqual(sorted(going), sorted(key for area in areas.values() for key in area))
        self.assertIn("page_run_ask", areas["documents"])
        # The English is its own translation here, so each place has to land where it was.
        for area in areas.values():
            for key, entry in area.items():
                self.assertEqual(going[key].android, self.back(going[key], entry), key)

    def back(self, sentence, entry):
        forms = texts.translated(sentence, {**entry, "is": entry["en"]}, "de")
        plain = {form: texts.ET.fromstring(f"<a>{text}</a>").text for form, text in forms.items()}
        return plain[None] if None in plain else plain


if __name__ == "__main__":
    unittest.main()
