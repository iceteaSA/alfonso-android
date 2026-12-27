#!/usr/bin/env python3
"""The page with the licenses: another library or a license that isn't allowed stops scripts/check.sh."""
import json
import re
import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

sys.dont_write_bytecode = True

from support import script, zip_of

licenses = script("licenses")
LOCK, SECOND_LOCK = (library.lock for library in licenses.LIBRARIES)

CRATE = '\n[[package]]\nname = "{}"\nversion = "{}"\nsource = "registry+https://example.test"\nchecksum = "{}"\n'
OWN = '\n[[package]]\nname = "{}"\nversion = "0.1.0"\n'
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
MIT_TEMPLATE = "Copyright (c) <year> <copyright holders>\n\nPermission is hereby granted, free of charge"
MIT_FILE = "Copyright (c) 2024 Example Author\n\nPermission is hereby granted, free of charge\n"


class Licenses(unittest.TestCase):
    def setUp(self):
        self.root = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.root)
        self.write(LOCK, "version = 4\n" + CRATE.format("serde", "1.0.1", "aa") + OWN.format("phone-core"))
        self.write(SECOND_LOCK, "version = 4\n" + CRATE.format("log", "0.4.0", "dd"))
        self.write(licenses.GRADLE_LOCK, "# a comment\nandroidx.core:core:1.0.0=releaseRuntimeClasspath\nempty=\n")
        self.write(licenses.ALLOWED, "MIT\nApache-2.0 # why\nMPL-2.0 only usvg\n")
        for _, *files in (*licenses.TYPEFACES, licenses.SIGNS, licenses.MARKS):
            for file in files:
                self.write(file, "made up")
        self.libraries = [{"name": "serde", "version": "1.0.1", "license": "MIT", "texts": ["words"]}]
        self.keep()

    def write(self, file, text):
        (self.root / file).parent.mkdir(parents=True, exist_ok=True)
        (self.root / file).write_text(text)

    def keep(self):
        page = licenses.make_page(self.libraries)
        self.write(licenses.PAGE, page.decode())
        self.write(licenses.RECORD, json.dumps(licenses.record_of(self.root, page)))

    def refused(self, expected):
        with self.assertRaises(licenses.LicensesError) as error:
            licenses.check_pins(self.root)
        self.assertIn(expected, str(error.exception))

    def test_a_page_for_these_lock_files_is_right(self):
        self.assertEqual(len(licenses.check_pins(self.root)), 1)

    def test_another_crate_needs_a_new_page(self):
        self.write(LOCK, CRATE.format("serde", "1.0.2", "bb"))
        self.refused("crates: serde 1.0.2 is new\n  crates: serde 1.0.1 is gone")

    def test_a_crate_with_other_contents_needs_a_new_page(self):
        self.write(LOCK, CRATE.format("serde", "1.0.1", "bb"))
        self.refused("sums of the crates isn't the same any more")

    def test_a_crate_of_our_own_needs_no_new_page(self):
        self.write(LOCK, CRATE.format("serde", "1.0.1", "aa") + OWN.format("phone-core") + OWN.format("phone-new"))
        licenses.check_pins(self.root)

    def test_another_library_of_android_needs_a_new_page(self):
        self.write(licenses.GRADLE_LOCK, "androidx.core:core:1.0.0=releaseRuntimeClasspath\nandroidx.more:more:1.0.0=releaseRuntimeClasspath\n")
        self.refused("Android's libraries: androidx.more:more:1.0.0 is new")

    def test_another_crate_in_the_second_library_needs_a_new_page(self):
        self.write(SECOND_LOCK, CRATE.format("log", "0.4.1", "ee"))
        self.refused("crates: log 0.4.1 is new\n  crates: log 0.4.0 is gone")

    def test_a_crate_in_both_libraries_counts_once(self):
        self.write(SECOND_LOCK, CRATE.format("serde", "1.0.1", "aa"))
        self.assertEqual(licenses.record_of(self.root, b"")["crates"], ["serde 1.0.1"])

    def test_a_new_native_library_needs_a_new_page(self):
        (self.root / licenses.LIBRARIES[1].folder).mkdir(parents=True)
        self.refused("native libraries: alfonso-diagram-jni is new")

    def test_a_page_that_somebody_has_changed_is_refused(self):
        self.write(licenses.PAGE, licenses.make_page([{**self.libraries[0], "texts": ["other words"]}]).decode())
        self.refused("page isn't the same any more")

    def test_a_license_that_is_not_allowed_is_refused(self):
        self.libraries.append({"name": "copyleft", "version": "2.0.0", "license": "MIT AND GPL-3.0-only", "texts": ["words"]})
        self.keep()
        self.refused("copyleft 2.0.0: GPL-3.0-only")

    def test_a_license_for_one_library_is_for_no_other(self):
        self.libraries += [{"name": name, "version": "1", "license": "MPL-2.0", "texts": ["words"], "source": "https://example.test"} for name in ("usvg", "other")]
        self.keep()
        self.refused("app/allowed-licenses.txt:\n  other 1: MPL-2.0")

    # ---- A library whose parts are listed by hand ----

    def with_webrtc(self, version="1.0", listed="1.0"):
        """The app has WebRTC in this version, and the list of its parts was made for that one."""
        library, file = next(iter(licenses.PARTS.items()))
        self.write(licenses.GRADLE_LOCK, f"{':'.join(library)}:{version}=releaseRuntimeClasspath\n")
        parts = [{"name": "webrtc/opus", "version": "abc", "license": "MIT", "texts": ["opus.txt"]}]
        self.write(file, json.dumps({"library": ":".join(library), "version": listed, "sha256": "aa", "license": "MIT", "texts": ["webrtc.txt"], "parts": parts}))
        self.write(file.parent / "webrtc.txt", "words of WebRTC\n")
        self.write(file.parent / "opus.txt", "words of Opus\n")
        self.known = {(*library, version): {f"android-{version}.aar": {"aa"}, f"android-{version}.pom": {"bb"}}}
        return (*library, version)

    def test_the_reader_of_the_crates_can_read_its_configuration(self):
        only = {"MPL-2.0": ["resvg"], "Some-License": ["webrtc/g711", "com.example:thing"]}
        config = licenses.about_config((["MIT"], only))
        self.assertEqual(re.findall(r"^\[.*", config, re.MULTILINE), ["[resvg]"])

    def rust_texts(self, name="example", version="1.0", files=()):
        library = licenses.LIBRARIES[0]
        manifest = self.root / "package" / "Cargo.toml"
        for path, content in files:
            self.write(Path("package") / path, content)
        crate = {"name": name, "version": version, "source": REGISTRY, "manifest_path": str(manifest), "license": "MIT"}
        result = {"licenses": [{"id": "MIT", "text": MIT_TEMPLATE, "used_by": [{"crate": crate}]}]}

        def run(*args, **options):
            if args[:2] == ("cargo", "metadata"):
                return json.dumps({"packages": [crate]})
            self.assertEqual(args[:2], ("about", "generate"))
            self.write("about.json", json.dumps(result))

        with patch.object(licenses, "LIBRARIES", (library,)), patch.object(licenses, "crates_in", return_value={(name, version)}), \
             patch.object(licenses, "cargo_about", return_value="about"), patch.object(licenses, "run", side_effect=run), \
             patch.object(licenses, "rust_itself", return_value={}):
            return licenses.rust_libraries(self.root, self.root, (["MIT"], {}))[0]["texts"]

    def test_a_rust_template_takes_the_packaged_text_with_the_author(self):
        both = MIT_FILE + "\nApache License\n"
        files = [("LICENSE-OTHER", "Copyright 2019 Different Author\n\nApache License"), ("LICENSE.txt", both)]
        self.assertEqual(self.rust_texts(files=files), [both])

    def test_a_rust_template_without_an_author_is_refused(self):
        with self.assertRaisesRegex(licenses.LicensesError, r"example 1\.0.*MIT.*copyright holder"):
            self.rust_texts(files=[("LICENSE", MIT_TEMPLATE)])

    def test_the_jni_license_is_used_without_a_packaged_file(self):
        self.write("scripts/texts/jni-MIT.txt", MIT_FILE)
        self.assertEqual(self.rust_texts(name="jni", version="0.22.5"), [MIT_FILE])

    def test_our_rust_crates_keep_their_text(self):
        self.assertEqual(self.rust_texts(name="aft-secret-rules"), [MIT_TEMPLATE])

    def test_the_parts_of_a_library_are_on_the_page(self):
        library = self.with_webrtc()
        self.libraries += licenses.with_its_parts(self.root, library, self.known)
        self.keep()
        page = json.loads(licenses.make_page(self.libraries))
        self.assertEqual([entry["name"] for entry in licenses.check_pins(self.root)], ["io.github.webrtc-sdk:android", "serde", "webrtc/opus"])
        self.assertIn("words of Opus", page["texts"])

    def test_another_version_needs_another_look_at_its_parts(self):
        self.with_webrtc()
        self.keep()
        self.with_webrtc(version="1.1")
        self.refused("says what is in io.github.webrtc-sdk:android 1.0, and the app has 1.1. Look at the parts again")

    def test_another_file_needs_another_look_at_its_parts(self):
        library = self.with_webrtc()
        self.known[library]["android-1.0.aar"] = {"cc"}
        with self.assertRaisesRegex(licenses.LicensesError, "was made for another file"):
            licenses.with_its_parts(self.root, library, self.known)

    def test_another_text_of_a_part_needs_a_new_page(self):
        self.with_webrtc()
        self.keep()
        self.write(next(iter(licenses.PARTS.values())).parent / "opus.txt", "other words\n")
        self.refused("parts isn't the same any more")

    def test_the_real_list_fits_the_library_that_gradle_takes(self):
        """It's looked at here because the app itself may not have the library yet."""
        root = licenses.ROOT
        for (group, name), file in licenses.PARTS.items():
            catalog = (root / "gradle/libs.versions.toml").read_text()
            reference = re.search(rf'module = "{group}:{name}", version.ref = "([^"]+)"', catalog).group(1)
            library = (group, name, re.search(rf'^{reference} = "([^"]+)"', catalog, re.M).group(1))
            entries = licenses.with_its_parts(root, library, licenses.checksums(root))
            self.assertGreater(len(entries), 1)
            licenses.check_page(root, licenses.make_page(entries))
            listed = json.loads((root / file).read_text())
            used = {(root / file.parent / text).resolve() for entry in [listed, *listed["parts"]] for text in entry["texts"]}
            there = {text.resolve() for text in (root / file.parent).glob("*.txt")}
            self.assertEqual(there - used, set(), "nobody shows these texts")

    def test_an_entry_without_a_text_is_refused(self):
        self.libraries[0]["texts"] = [" "]
        self.keep()
        self.refused("serde has no license text")

    def test_a_library_that_must_name_its_source_does(self):
        self.libraries.append({"name": "usvg", "version": "1", "license": "MPL-2.0", "texts": ["words"]})
        self.keep()
        self.refused("usvg has to say where its source is")

    def test_the_notices_of_rust_are_taken_apart(self):
        crate = "<h3>one-1.0</h3><p><b>License:</b> MIT</p><pre>\nPermission &amp; so on\n</pre>"
        document = f"<title>no</title><h2>Out-of-tree dependencies</h2>\n\n{crate}\n{crate.replace('one', 'two')}"
        self.assertEqual(licenses.texts_of_rust(document), ["Out-of-tree dependencies\none-1.0License: MIT\ntwo-1.0License: MIT", "\nPermission & so on\n"])
        with self.assertRaises(licenses.LicensesError):
            licenses.texts_of_rust("<p>something else</p>")

    def test_a_license_for_a_library_of_android_is_no_matter_of_the_crates(self):
        text = licenses.about_config((["MIT"], {"MPL-2.0": {"usvg"}, "LicenseRef-Android-SDK": {"com.google.android.gms:play-services-base"}}))
        self.assertIn('[usvg]\naccepted = ["MPL-2.0"]', text)
        self.assertNotIn("play-services", text)

    def test_link_words_carries_its_mpl_list_and_notice_beside_its_mit(self):
        folder = self.root / "link-words"
        folder.mkdir()
        (folder / "LICENSE-MPL-2.0").write_text("Mozilla Public License Version 2.0\nfull text\n")
        (folder / "public_suffix_list.dat").write_text(
            "// This Source Code Form is subject to the terms of the Mozilla Public\n"
            "// file, You can obtain one at https://mozilla.org/MPL/2.0/.\n"
            "\n"
            "// Please pull from https://publicsuffix.org/list/public_suffix_list.dat\n"
            "// VERSION: 1\n\nexample.com\n"
        )
        crate = {"source": "git+https://example.test/rules.git?rev=abc#0123456789abcdef"}
        entry = licenses.link_words_with_its_list({"licenses": {"MIT"}, "texts": {"mit text"}}, folder, crate)
        self.assertEqual(entry["licenses"], {"MIT", "MPL-2.0"})
        self.assertEqual(entry["source"], "https://example.test/rules/tree/0123456789abcdef")
        self.assertEqual(len(entry["texts"]), 3)
        notices = [text for text in entry["texts"] if "VERSION: 1" in text]
        self.assertEqual(len(notices), 1)
        self.assertIn("Mozilla Public", notices[0])
        self.assertTrue("\n\n" in notices[0], notices[0])

        (folder / "LICENSE-MPL-2.0").unlink()
        with self.assertRaises(licenses.LicensesError):
            licenses.link_words_with_its_list({"licenses": {"MIT"}, "texts": {"mit text"}}, folder, crate)

    def test_what_google_says_of_the_open_code_in_its_own_libraries(self):
        text = "\n\nOne:\n\nMIT ©\n\nTwo, Three:\n\nApache".encode()
        first, second = text.index(b"MIT"), text.index(b"Apache")
        places = {"One": {"start": first, "length": 6}, "Two": {"start": second, "length": 6}, "Three": {"start": second, "length": 6}}
        archive = zip_of(self.root / "a.aar", {"third_party_licenses.json": json.dumps(places).encode(), "third_party_licenses.txt": text}).read_bytes()
        self.assertEqual(licenses.texts_in(archive), (set(), {"One:\n\nMIT ©", "Three, Two:\n\nApache"}))
        empty = zip_of(self.root / "b.aar", {"third_party_licenses.json": b"{}", "third_party_licenses.txt": b""}).read_bytes()
        self.assertEqual(licenses.texts_in(empty), (set(), set()))

    def test_equal_texts_stand_in_the_page_once(self):
        page = json.loads(licenses.make_page([{**self.libraries[0], "name": name, "texts": texts} for name, texts in (("b", ["x\r\n"]), ("A", ["x", "y"]))]))
        self.assertEqual(page["texts"], ["x", "y"])
        self.assertEqual([(library["name"], library["texts"]) for library in page["libraries"]], [("A", [0, 1]), ("b", [0])])


if __name__ == "__main__":
    unittest.main()
