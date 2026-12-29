#!/usr/bin/env python3
"""Every check of a finished package breaks once, on purpose, with a small package made by the real tools of the SDK.

It needs scripts/android-env.sh. Each test plants one thing and expects exactly that one problem, so a check that has
stopped looking fails here, and so does one that finds too much.
"""
import contextlib
import io
import json
import os
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest
import warnings
import zipfile
import zlib
from pathlib import Path
from unittest import mock

sys.dont_write_bytecode = True

from support import script, zip_of

import package_parts
import release_checks

check_app = script("check-app")
compare_builds = script("compare-builds")

ROOT = release_checks.ROOT
SDK = Path(os.environ["ANDROID_HOME"])
TOOLS = SDK / "build-tools" / check_app.BUILD_TOOLS
PROCESSORS = {"arm64-v8a": "aarch64-linux-android29", "armeabi-v7a": "armv7a-linux-androideabi29", "x86_64": "x86_64-linux-android29"}
MAP_ID = "0123456789abcdef"
FORMATS = "alfonso-files: sent.db=001 cache.db=001 alerts.db=001;"
CRATE = "/build/cargo-home/registry/src/index.crates.io-1/serde-1.0.1/src/lib.rs"

MANIFEST = """<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="{name}">
<application android:allowBackup="false" android:hasCode="true" android:dataExtractionRules="@xml/data_extraction_rules" android:fullBackupContent="@xml/full_backup_content" android:localeConfig="@xml/languages" {more}>
{parts}
</application>
</manifest>"""
ICON = """<activity-alias android:name="{name}" android:targetActivity="io.cortexkit.alfonso.MainActivity" android:icon="@drawable/{picture}" android:exported="true"{off}>
<intent-filter><action android:name="android.intent.action.MAIN" /><category android:name="android.intent.category.LAUNCHER" /></intent-filter>
</activity-alias>"""
OFF = ' android:enabled="false"'
META = '<meta-data android:name="{name}" android:value="{value}" />'
WAKES = f'<receiver android:name="{check_app.WAKES}" android:exported="true" android:permission="{check_app.ONLY_GOOGLE}" />'
# Made-up colors, apart from the one that has to be on from the beginning.
ICONS = [check_app.FIRST_ICON, *(f"some.icon.c{number}" for number in range(2, check_app.ICONS + 1))]
EXPORTED = [*ICONS, check_app.WAKES]
DENIED = '<deny-permission android:name="android.permission.INTERNET" />'
PARTS = "\n".join([
    f'<processes><process /><process android:process=":page" /><process android:process=":page_alone">{DENIED}</process></processes>',
    '<activity android:name="io.cortexkit.alfonso.MainActivity" android:exported="false" />',
    '<activity android:name="io.cortexkit.alfonso.page.PageActivity" android:process=":page" android:exported="false" />',
    '<activity android:name="io.cortexkit.alfonso.page.PageWithoutNetworkActivity" android:process=":page_alone" android:exported="false" />',
    '<activity android:name="some.Other" android:exported="false" />',
    *(ICON.format(name=name, picture=f"picture_{number}", off=OFF if number else "") for number, name in enumerate(ICONS)),
    *(META.format(name=name, value=value) for name, value in check_app.FIREBASE.items()),
    WAKES,
])
CODE = """package io.cortexkit.alfonso; public class Main {
  public static String map() { return "~~R8{\\"pg-map-id\\":\\"%s\\"}"; }
  public static String said() { return "%s"; }
  public static String[] google() { return new String[] {%s}; }
}"""
# What the build takes out of Google's file, in the same order.
GOOGLE = json.loads(release_checks.GOOGLE.read_text())
RELEASED = next(client for client in GOOGLE["client"] if client["client_info"]["android_client_info"]["package_name"] == release_checks.NAME)
OF_GOOGLE = {
    "number": GOOGLE["project_info"]["project_number"],
    "name": GOOGLE["project_info"]["project_id"],
    "id for this app": RELEASED["client_info"]["mobilesdk_app_id"],
    "key": RELEASED["api_key"][0]["current_key"],
}


def run(*command, **options):
    done = subprocess.run([str(part) for part in command], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, **options)
    if done.returncode:
        raise AssertionError(f"{command[0]} failed:\n{done.stdout}")


def message(*fields):
    """A small message in the form of protobuf, out of (number, bytes)."""
    return b"".join(bytes([number << 3 | 2, len(content)]) + content for number, content in fields)


def profile(code, wanted, is_hot=True):
    """The list that Android's build tools make of the methods of these classes, for a package with one DEX file."""
    dex = package_parts.Dex(code)
    count = dex._tables["method"][0]
    numbers = [number for number in range(count) if dex.method(number).startswith(wanted)]
    if not numbers:
        raise AssertionError(f"the sample has no method of {wanted}")
    steps = [number - before for before, number in zip([0, *numbers], numbers)]
    hot = b"".join(struct.pack("<HH", step, 0) for step in steps) if is_hot else b""
    name = b"classes.dex"
    content = struct.pack("<HHIII", len(name), 0, len(hot), 0, count) + name + hot + b"\xff" * ((2 * count + 7) // 8)
    packed = zlib.compress(content)
    return b"pro\x00010\x00" + struct.pack("<BII", 1, len(content), len(packed)) + packed


class SmallApp(unittest.TestCase):
    """A package that every check likes, and one place to plant something in each part of it."""

    @classmethod
    def setUpClass(cls):
        cls.made = Path(tempfile.mkdtemp())
        cls.addClassCleanup(shutil.rmtree, cls.made)
        cls.kept = {}
        compilers = list((SDK / "ndk" / os.environ["ANDROID_NDK_VERSION"] / "toolchains/llvm/prebuilt").glob("*/bin"))
        cls.compilers = compilers[0]
        cls.jar = next((SDK / "platforms").glob("android-37*/android.jar"))

    def setUp(self):
        self.folder = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.folder)
        page = {"libraries": [{"name": "serde", "version": "1.0.1", "license": "MIT", "texts": [0]},
                              {"name": "androidx.core:core", "version": "1.19.1", "license": "Apache-2.0", "texts": [0]}], "texts": ["words"]}
        self.page = json.dumps(page).encode()
        (self.folder / "licenses.json").write_bytes(self.page)
        self.name_map = self.folder / "mapping.txt"
        self.name_map.write_text(f"# pg_map_id: {MAP_ID}\nio.cortexkit.alfonso.Main -> io.cortexkit.alfonso.Main:\n")
        self.limits = self.folder / "limits.txt"
        self.limits.write_text("".join(f"{part} 1000000\n" for part in ["code", "resources", "licenses", "other", *(
            f"{kind} {processor}{name}" for processor in PROCESSORS for kind, name in (("phone", ""), ("library", " libphone_jni.so")))]))
        for module, name, value in ((release_checks, "SIZES", self.limits), (release_checks, "PAGE", self.folder / "licenses.json"),
                                    (release_checks, "ROOT", self.folder), (check_app, "SOURCES", self.folder)):
            patch = mock.patch.object(module, name, value)
            patch.start()
            self.addCleanup(patch.stop)

    # Each tool runs once for the same input. A hundred starts of the compilers would make these tests slow.

    def base(self, name="io.cortexkit.alfonso", number=1, more="", debuggable=False, parts=PARTS, language=None, listed=("en",)):
        key = ("base", name, number, more, debuggable, parts, language, listed)
        if key not in self.kept:
            place = Path(tempfile.mkdtemp(dir=self.made))
            (place / "res/xml").mkdir(parents=True)
            for rules in ("data_extraction_rules.xml", "full_backup_content.xml"):
                shutil.copy(ROOT / "app/src/main/res/xml" / rules, place / "res/xml")
            locales = "".join(f'<locale android:name="{one}" />' for one in listed)
            (place / "res/xml/languages.xml").write_text(f'<locale-config xmlns:android="http://schemas.android.com/apk/res/android">{locales}</locale-config>')
            (place / "res/drawable").mkdir()
            for picture in range(len(ICONS)):
                (place / f"res/drawable/picture_{picture}.xml").write_text('<shape xmlns:android="http://schemas.android.com/apk/res/android" />')
            if language:
                (place / f"res/values-{language}").mkdir()
                (place / f"res/values-{language}/strings.xml").write_text('<resources><string name="word">word</string></resources>')
                (place / "res/values").mkdir()
                shutil.copy(place / f"res/values-{language}/strings.xml", place / "res/values")
            (place / "AndroidManifest.xml").write_text(MANIFEST.format(name=name, more=more, parts=parts))
            run(TOOLS / "aapt2", "compile", "--dir", place / "res", "-o", place / "res.zip")
            run(TOOLS / "aapt2", "link", "-I", self.jar, "--manifest", place / "AndroidManifest.xml", "-o", place / "base.apk", place / "res.zip",
                "--version-code", number, "--version-name", "1.0", "--min-sdk-version", 29, "--target-sdk-version", 37, *(["--debug-mode"] if debuggable else []))
            with zipfile.ZipFile(place / "base.apk") as zipped:
                self.kept[key] = {name: zipped.read(name) for name in zipped.namelist()}
        return dict(self.kept[key])

    def code(self, said="hello", webrtc=None, google=tuple(OF_GOOGLE.values())):
        key = ("code", said, webrtc, google)
        if key not in self.kept:
            place = Path(tempfile.mkdtemp(dir=self.made))
            (place / "Main.java").write_text(CODE % (MAP_ID, said, ", ".join(f'"{value}"' for value in google)))
            classes = [place / "io/cortexkit/alfonso/Main.class"]
            if webrtc:
                (place / f"{webrtc}.java").write_text(f"package org.webrtc; public class {webrtc} {{}}")
                classes.append(place / f"org/webrtc/{webrtc}.class")
            java = Path(os.environ["JAVA_HOME"], "bin/javac")
            run(java, "--release", "17", "-d", place, *place.glob("*.java"))
            run(TOOLS / "d8", "--release", "--min-api", 29, "--lib", self.jar, "--output", place, *classes)
            self.kept[key] = (place / "classes.dex").read_bytes()
        return self.kept[key]

    def library(self, processor, said=(), formats=FORMATS, page=16384, strip=True):
        key = ("library", processor, tuple(said), formats, page, strip)
        if key not in self.kept:
            place = Path(tempfile.mkdtemp(dir=self.made))
            texts = [formats, CRATE, *said]
            # Each character is one byte, so that a test can plant what is no text, too: C has no other way to write such a byte.
            octal = ["".join(f"\\{byte:03o}" for byte in text.encode("latin-1")) for text in texts]
            (place / "a.c").write_text("".join(f'const char text_{number}[] = "{text}";\n' for number, text in enumerate(octal)))
            run(self.compilers / f"{PROCESSORS[processor]}-clang", "-shared", "-nostdlib", "-o", place / "a.so", place / "a.c",
                f"-Wl,-z,max-page-size={page}", *(["-s"] if strip else []))
            self.kept[key] = (place / "a.so").read_bytes()
        return self.kept[key]

    def app(self, base=None, code=None, libraries=None, more=None):
        """The package. Whoever plants something gives the part that has it."""
        files = {**(base or self.base()), "classes.dex": code or self.code()}
        for processor in PROCESSORS:
            files[f"lib/{processor}/libphone_jni.so"] = self.library(processor)
        files.update(libraries or {})
        files["assets/licenses.json"] = self.page
        files["assets/dexopt/baseline.prof"] = profile(files["classes.dex"], "Lio/cortexkit/alfonso/Main;")
        files["META-INF/androidx.core_core.version"] = b"1.19.1\n"
        files.update(more or {})
        files = {name: content for name, content in files.items() if content is not None}
        # Libraries and resources aren't compressed in a real one either.
        zip_of(self.folder / "loose.apk", files, pack=zipfile.ZIP_STORED)
        run(TOOLS / "zipalign", "-f", "-P", 16, 4, self.folder / "loose.apk", self.folder / "app.apk")
        return self.folder / "app.apk"

    def bundle(self, package, libraries=("androidx.core:core:1.19.1",), **changed):
        with zipfile.ZipFile(package) as zipped:
            files = {name: zipped.read(name) for name in zipped.namelist()}
        inside = {"BundleConfig.pb": b"", "base/manifest/AndroidManifest.xml": b"other form"}
        for name, content in files.items():
            if name.endswith(".dex"):
                inside[f"base/dex/{name}"] = content
            elif name.startswith(("lib/", "assets/")):
                inside[f"base/{name}"] = content
            elif name.startswith("META-INF/"):
                inside[f"base/root/{name}"] = content
        listed = [message((1, message((1, message(*((number, part.encode()) for number, part in zip((1, 2, 5), library.split(":")))))))) for library in libraries]
        inside["BUNDLE-METADATA/com.android.tools.build.libraries/dependencies.pb"] = b"".join(listed)
        inside.update(changed.get("files", {}))
        return zip_of(self.folder / "app.aab", {name: content for name, content in inside.items() if content is not None})

    def problems(self, package, name_map=None, bundle=None, release=None, exported=EXPORTED):
        with contextlib.redirect_stdout(io.StringIO()) as said:
            found = check_app.look_at(package, {"library libphone_jni.so", "process :page", "process :page_alone", *(f"exported {name}" for name in exported)})
            found += check_app.look_deeper(package, name_map or self.name_map, bundle, release)
        self.said = said.getvalue()
        return found

    def finds(self, *expected, **given):
        """Exactly these problems, one for each of the texts."""
        found = self.problems(**given)
        self.assertEqual(len(found), len(expected), found)
        for text, problem in zip(expected, found):
            self.assertIn(text, problem)


class Checks(SmallApp):
    def test_a_right_package_and_its_bundle_have_no_problem(self):
        package = self.app(self.base(number=12))
        self.finds(package=package, bundle=self.bundle(package), release=12)
        self.assertNotIn("NOT CHECKED", self.said)

    def test_a_debuggable_package(self):
        self.finds("it is debuggable", package=self.app(self.base(debuggable=True)))

    def test_a_package_that_is_only_for_tests(self):
        self.finds("made only for tests", package=self.app(self.base(more='android:testOnly="true"')))

    def test_a_language_that_the_app_does_not_speak(self):
        self.finds("a language that isn't in words/src/main/res: de", package=self.app(self.base(language="de-rAT")))
        self.assertEqual(self.problems(self.app(self.base(language="en-rGB"))), [])
        self.assertEqual(self.problems(self.app(self.base(language="car"))), [])

    def sources(self, *names):
        for name in names:
            (self.folder / name).mkdir(parents=True)

    def test_a_language_for_people_is_in_the_package(self):
        self.sources("words/src/main/res/values-night", "words/src/main/res/values-v31", "words/src/main/res/values-car", "page/src/main/res/values-night")
        self.finds(package=self.app())
        self.sources("words/src/main/res/values-b+sr+Latn")
        self.finds(package=self.app(self.base(language="b+sr+Latn", listed=("en", "sr-Latn"))))
        self.finds("without a language that is in words/src/main/res: sr-Latn", package=self.app(self.base(listed=("en", "sr-Latn"))))

    def test_a_language_for_tests_is_not_in_the_package(self):
        self.sources("words/src/debug/res/values-de")
        self.finds(package=self.app())
        self.finds("that only test builds may have, from words/src/debug/res: de", package=self.app(self.base(language="de")))

    def test_android_lists_the_languages_of_the_package(self):
        self.sources("words/src/main/res/values-de", "words/src/debug/res/values-fr")
        self.finds('"App languages" has en and not de, en', package=self.app(self.base(language="de")))
        self.finds('"App languages" has de, en, fr and not de, en', package=self.app(self.base(language="de", listed=("en", "de", "fr"))))
        self.finds('"App languages" has nothing and not de, en', package=self.app(self.base(language="de", listed=())))

    def test_a_module_with_a_language_that_the_app_does_not_have(self):
        self.sources("page/src/main/res/values-de")
        self.finds("page/src/main/res/values-de is in a language that isn't in words/src/main/res: de", package=self.app())

    def with_parts(self, old, new, count=1):
        """The package with one thing changed in the parts of its manifest."""
        self.assertIn(old, PARTS)
        return self.app(self.base(parts=PARTS.replace(old, new, count)))

    def test_an_icon_too_few_and_one_too_many(self):
        last = ICON.format(name=ICONS[-1], picture=f"picture_{len(ICONS) - 1}", off=OFF)
        self.finds("17 aliases for the icon and not 18", package=self.with_parts(last, ""), exported=[*ICONS[:-1], check_app.WAKES])
        more = ICON.format(name="some.icon.more", picture="more", off=OFF)
        more = more.replace("@drawable/more", "@xml/full_backup_content")
        self.finds("19 aliases for the icon and not 18", package=self.with_parts(last, last + more), exported=[*EXPORTED, "some.icon.more"])

    def test_another_number_of_icons_that_are_on(self):
        second = 'picture_1" android:exported="true"'
        self.finds(f"switched on from the beginning: {ICONS[0]}, {ICONS[1]}. Only", package=self.with_parts(second + OFF, second))
        first = 'picture_0" android:exported="true"'
        self.finds("switched on from the beginning: no icon. Only", package=self.with_parts(first, first + OFF))
        self.finds(f"switched on from the beginning: {ICONS[1]}. Only", package=self.app(self.base(parts=PARTS.replace(first, first + OFF).replace(second + OFF, second))))

    def test_an_icon_of_another_screen(self):
        old = f'{ICONS[3]}" android:targetActivity="io.cortexkit.alfonso.MainActivity"'
        self.finds(f"{ICONS[3]} opens some.Other and not", package=self.with_parts(old, old.replace("io.cortexkit.alfonso.MainActivity", "some.Other")))

    def test_an_icon_that_no_home_screen_shows(self):
        self.finds(f"home screens don't show {ICONS[0]}", package=self.with_parts("android.intent.category.LAUNCHER", "android.intent.category.DEFAULT"))

    def test_an_icon_without_a_picture_of_its_own(self):
        self.finds(f"{ICONS[5]} has the same icon as {ICONS[4]}", package=self.with_parts("picture_5", "picture_4"))
        self.finds(f"{ICONS[5]} has no icon of its own", package=self.with_parts(' android:icon="@drawable/picture_5"', ""))

    def test_a_screen_that_can_be_started_past_its_icons(self):
        screen = 'android:name="io.cortexkit.alfonso.MainActivity" android:exported='
        # Also when somebody has put it on the list.
        self.finds("other apps can start io.cortexkit.alfonso.MainActivity itself", package=self.with_parts(screen + '"false"', screen + '"true"'),
                   exported=[*EXPORTED, check_app.SCREEN])

    def test_an_icon_that_no_choice_takes_away(self):
        other = '<activity android:name="some.Other" android:exported="false"'
        launcher = PARTS[PARTS.index("<intent-filter>"):PARTS.index("</activity-alias>")]
        self.finds("some.Other has an icon that stays when another color is chosen", package=self.with_parts(other + " />", other + f">{launcher}</activity>"))

    def test_each_word_to_firebase_that_is_missing_or_wrong(self):
        for name, value in check_app.FIREBASE.items():
            right = META.format(name=name, value=value)
            other = "true" if value == "false" else "false"
            self.finds(f"the manifest doesn't say {value} for {name}", package=self.with_parts(right, ""))
            self.finds(f"the manifest says {other} for {name} and not {value}", package=self.with_parts(right, META.format(name=name, value=other)))

    def test_each_part_of_firebase_that_would_do_more(self):
        for start, reason in check_app.NOT_OF_FIREBASE.items():
            name = start + "Planted" if start.endswith(".") else start
            for part in (f'<service android:name="{name}" android:exported="false" />', META.format(name=f"com.google.firebase.components:{name}", value="true")):
                self.finds(f"{name} is in the manifest: {reason}", package=self.with_parts(WAKES, WAKES + part))

    def test_a_receiver_of_messages_that_is_open_to_all(self):
        self.finds("any app can send a message to", package=self.with_parts(f' android:permission="{check_app.ONLY_GOOGLE}"', ""))

    def test_a_page_without_network_that_could_reach_it(self):
        reaches = "its process isn't denied the network"
        self.finds(reaches, package=self.with_parts(DENIED, ""))
        self.finds(reaches, package=self.with_parts(PARTS[:PARTS.index("</processes>") + len("</processes>")], ""))
        # Another process is denied it, and the page runs in the one with network.
        nowhere = "not in the app: process :page_alone"
        self.finds(nowhere, reaches, package=self.with_parts('Activity" android:process=":page_alone"', 'Activity" android:process=":page"'))
        self.finds(nowhere, reaches, package=self.with_parts('Activity" android:process=":page_alone"', 'Activity"'))
        self.finds("without network isn't in the manifest", package=self.with_parts("PageWithoutNetworkActivity", "PageActivity"))

    def test_a_wrong_number(self):
        self.finds("its number is 11 and not 12", package=self.app(self.base(number=11)), release=12)
        self.finds("its number is 12 and not 1", package=self.app(self.base(number=12)))

    def test_another_name(self):
        self.finds("its name is io.cortexkit.alfonso.debug", package=self.app(self.base(name="io.cortexkit.alfonso.debug")))

    def test_the_build_for_measuring(self):
        """Each of these alone is enough to refuse it."""
        name = "io.cortexkit.alfonso.measured"
        self.finds(f"its name is {name}", "is in AndroidManifest.xml", "is in resources.arsc", package=self.app(self.base(name=name)))
        parts = PARTS + '<profileable android:shell="true" />'
        self.finds("it's made for measuring", package=self.app(self.base(parts=parts)))
        self.finds(f'a test switch: "{name}" is in classes.dex', package=self.app(code=self.code(f"L{name}.Signals;".replace(".", "/"))))
        world = {f"lib/{processor}/libphone_jni.so": self.library(processor, ["x", "alfonso-demo-world: never in a release"]) for processor in PROCESSORS}
        self.finds(*["alfonso-demo-world: never in a release"] * len(PROCESSORS), package=self.app(libraries=world))

    def test_an_app_that_does_not_know_its_project_at_google(self):
        self.finds(*(f"no alert can come: the {what} of its project" for what in OF_GOOGLE), package=self.app(code=self.code(google=())))
        # The number is a part of the id, so without it alone nothing is missing.
        for what in list(OF_GOOGLE)[1:]:
            others = tuple(value for name, value in OF_GOOGLE.items() if name != what)
            self.finds(f"no alert can come: the {what} of its project", package=self.app(code=self.code(google=others)))

    def test_a_file_of_google_that_does_not_name_the_app(self):
        other = self.folder / "other.json"
        other.write_text(release_checks.GOOGLE.read_text().replace('"io.cortexkit.alfonso"', '"some.other.app"'))
        for file in (other, self.folder / "gone.json"):
            with mock.patch.object(release_checks, "GOOGLE", file):
                self.finds("doesn't say which project at Google the app belongs to", package=self.app())

    def test_a_planted_switch_in_the_code(self):
        self.finds('a test switch: "TryPage" is in classes.dex', package=self.app(code=self.code("open TryPage")))

    def test_a_planted_class_in_the_code(self):
        self.finds('"io.cortexkit.alfonso.bridge.Plant" is in classes.dex', package=self.app(code=self.code("Lio/cortexkit/alfonso/bridge/PlantKt;")))

    def test_a_planted_switch_behind_a_short_name(self):
        self.name_map.write_text(self.name_map.read_text() + "io.cortexkit.alfonso.bridge.TestHooks -> a.a:\n")
        self.finds('"TestHooks" is in the names of the code', package=self.app())

    def test_a_planted_switch_in_the_native_library(self):
        planted = {"lib/armeabi-v7a/libphone_jni.so": self.library("armeabi-v7a", ["x", "alfonso-demo-world: never in a release"])}
        self.finds('"alfonso-demo-world: never in a release" is in lib/armeabi-v7a/libphone_jni.so', package=self.app(libraries=planted))

    def test_the_world_of_the_demo_may_be_there(self):
        allowed = {"lib/armeabi-v7a/libphone_jni.so": self.library("armeabi-v7a", ["x", '"mark": "alfonso-demo-world-v1"', "phone-demo/src/player.rs"])}
        self.finds(package=self.app(libraries=allowed))

    def test_a_planted_switch_in_an_asset(self):
        self.finds('"phone-demo/src/test_world" is in assets/world.json', package=self.app(more={"assets/world.json": b'{"made": "phone-demo/src/test_world"}'}))

    def test_without_the_right_name_map_nobody_can_look(self):
        package = self.app()
        self.finds("couldn't look: the name map can't be read", package=package, name_map=self.folder / "none.txt")
        self.name_map.write_text("# pg_map_id: fedcba\na.b -> a.b:\n")
        self.finds("couldn't look: the name map belongs to another package", package=package)
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertIn("couldn't look: without the name map (mapping.txt) nobody can say which classes the short names in the code stand for",
                          check_app.look_deeper(package, None, None, None))

    def test_a_planted_address_in_the_code(self):
        for address in ("https://dev.example.test/v1", "http://127.0.0.1:4711", "ws://studio.local:80", "https://account.cortexkit.io.example.test"):
            host = "/".join(address.split("/")[:3])
            found = self.problems(self.app(code=self.code(address)))
            self.assertTrue(any(f"isn't on the list: {host} in classes.dex" in problem for problem in found), found)
        for address in ("192.0.2.7", "studio.local", "staging.cortexkit.io"):
            self.finds(f"isn't on the list: {address} in classes.dex", package=self.app(code=self.code(address)))

    def test_the_length_of_a_text_is_no_part_of_its_address(self):
        """Android's code has it in front of each text, and 66 is a "B" there, 98 a "b"."""
        for length in (66, 98):
            self.finds("isn't on the list: https://dev.example.test in classes.dex", package=self.app(code=self.code("https://dev.example.test/".ljust(length, "a"))))

    def test_a_planted_address_in_the_native_library(self):
        planted = {"lib/x86_64/libphone_jni.so": self.library("x86_64", ["https://staging.example.test/v1"])}
        self.finds("isn't on the list: https://staging.example.test in lib/x86_64/libphone_jni.so", package=self.app(libraries=planted))

    def test_texts_that_stand_side_by_side_in_a_native_library(self):
        """Rust puts nothing between them. What only looks like an address then is none, and one that is hidden so is found."""
        harmless = "failedhttps://rdv.cortexkit.iofatal ws://Deadlock blocking on it.internal error v1account.cortexkit.io http://www.w3.org/2000/svg localhost"
        self.finds(package=self.app(libraries={"lib/x86_64/libphone_jni.so": self.library("x86_64", [harmless])}))
        for text, address in (("xhttps://rdv.cortexkit.io.example.test/a", "https://rdv.cortexkit.io.example.test"), ("ahttp://studio:4711/", "http://studio:4711"),
                              ("https://dev-rdv.cortexkit.io", "https://dev-rdv.cortexkit.io"), ("toaccount.staging.cortexkit.io", "toaccount.staging.cortexkit.io"),
                              ("isstudio.local:80 ", "isstudio.local:80"), ("at192.0.2.7is", "192.0.2.7")):
            planted = {"lib/x86_64/libphone_jni.so": self.library("x86_64", [text])}
            self.finds(f"isn't on the list: {address} in lib/x86_64/libphone_jni.so", package=self.app(libraries=planted))

    def test_texts_of_ours_that_look_like_another_scheme(self):
        texts = {
            "module_no://too_largeelicitation_request.listreview.watch": None,
            "arpa://https-._": None,
            "https://https-.example.test ": "https://https-.example.test",
            "quic://some.example.test ": "quic://some.example.test",
            "quic://some.example.test_and more": "quic://some.example.test_and",
            "https://too_large.example.test ": "https://too_large.example.test",
        }
        for text, address in texts.items():
            package = self.app(libraries={"lib/x86_64/libphone_jni.so": self.library("x86_64", [text])})
            self.finds(*([f"isn't on the list: {address} in"] if address else []), package=package)

    def test_an_address_of_ours_in_front_of_many_names_of_operations(self):
        operations = "upload.chunkattachment.append" * 20
        fits = "upload.chunk" * 5
        texts = {
            f"https://rdv.cortexkit.io{operations}": None,
            # A computer could be called that.
            f"https://rdv.cortexkit.io{fits}": f"https://rdv.cortexkit.io{fits}",
            f"https://rdv.cortexkit.io.{operations}": f"https://rdv.cortexkit.io.{operations}",
            f"https://some.example.test{operations}": f"https://some.example.test{operations}",
        }
        for text, address in texts.items():
            package = self.app(libraries={"lib/x86_64/libphone_jni.so": self.library("x86_64", [text])})
            self.finds(*([f"isn't on the list: {address} in"] if address else []), package=package)

    def test_only_letters_may_follow_the_piece_that_the_compiler_leaves_of_one_address(self):
        texts = {
            "http://www.w3.orselector": None,
            "failedhttp://www.w3.orselector_of ": None,
            # Code for the processor right behind the piece, and behind another text that follows it.
            "http://www.w3.or\u00d0\u0013": None,
            "http://www.w3.orselector\u00d0b": None,
            "http://www.w3.org.somewhere.else": "http://www.w3.org.somewhere.else",
            "http://www.w3.or.example": "http://www.w3.or.example",
            "http://www.w3.orselector.example": "http://www.w3.orselector.example",
            "http://www.w3.orselector2": "http://www.w3.orselector2",
            "http://www.w3.orselector:80": "http://www.w3.orselector:80",
            "http://www.w3.orselector/a": "http://www.w3.orselector",
            "http://www.w3.orselector@some.example.test ": "http://some.example.test",
            # The same piece of another address that is on the list.
            "https://github.cn": "https://github.cn",
        }
        for text, address in texts.items():
            package = self.app(libraries={"lib/x86_64/libphone_jni.so": self.library("x86_64", [text])})
            self.finds(*([f"isn't on the list: {address} in"] if address else []), package=package)

    def test_only_the_one_list_of_domain_endings_may_name_addresses(self):
        right = (
            "// This Source Code Form is subject to the terms of the Mozilla Public\n// License: https://mozilla.example.test/\n"
            "// ===BEGIN ICANN DOMAINS===\n// ac : https://www.nic.example.test/\nac\n// ===END PRIVATE DOMAINS===\n"
        )
        lists = self.folder / "addresses.txt"
        lists.write_text(release_checks.ADDRESSES.read_text() + f"domain-endings {release_checks.digest(right.encode())}\n")
        with mock.patch.object(release_checks, "ADDRESSES", lists):
            for text, problems in (
                (right, []),
                # Another address in the list makes another list of it, which is one problem and not hundreds.
                (right.replace("ac\n", "ac\n// https://planted.example.test\n"), ["domain endings in lib/x86_64/libphone_jni.so isn't the one"]),
                (f"https://before.example.test/{right}https://after.example.test/", ["https://after.example.test in", "https://before.example.test in"]),
                # Without its end it's no list, and then every address in it counts.
                (right.replace("END PRIVATE", "END"), ["https://mozilla.example.test in", "https://www.nic.example.test in"]),
            ):
                package = self.app(libraries={"lib/x86_64/libphone_jni.so": self.library("x86_64", [text])})
                self.finds(*problems, package=package)

    def test_two_files_with_the_same_name(self):
        package = self.app()
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            with zipfile.ZipFile(package, "a") as zipped:
                zipped.writestr("classes.dex", self.code("other"))
        with self.assertRaises(release_checks.CouldNotLook):
            release_checks.Package(package)

    def test_a_planted_address_in_a_file_with_two_bytes_for_each_letter(self):
        self.finds("https://staging.example.test in assets/a.bin", package=self.app(more={"assets/a.bin": b"\1" + "https://staging.example.test".encode("utf-16-le")}))

    def test_a_library_too_many(self):
        planted = {f"lib/{processor}/libmore.so": self.library(processor) for processor in PROCESSORS}
        self.limits.write_text(self.limits.read_text() + "".join(f"library {processor} libmore.so 1000000\n" for processor in PROCESSORS))
        self.finds("not on the list: library libmore.so", package=self.app(libraries=planted))

    def test_a_library_of_android_that_is_not_on_the_page(self):
        self.finds("androidx.more:more 1.0.0 is in the package and not on the page", package=self.app(more={"META-INF/androidx.more_more.version": b"1.0.0"}))
        self.finds("androidx.core:core 1.20.0 is in the package and not on the page", package=self.app(more={"META-INF/androidx.core_core.version": b"1.20.0"}))
        package = self.app()
        bundle = self.bundle(package, ["androidx.core:core:1.19.1", "com.example:tracker:2.0"])
        self.finds("com.example:tracker 2.0 is in the package and not on the page", package=package, bundle=bundle)

    def test_a_crate_that_is_not_on_the_page(self):
        other = CRATE.replace("serde-1.0.1", "tracker-2.0.0")
        planted = {"lib/arm64-v8a/libphone_jni.so": self.library("arm64-v8a", [other])}
        self.finds("tracker 2.0.0 is in the package and not on the page", package=self.app(libraries=planted))

    def test_another_page_with_the_licenses(self):
        self.finds("the page with the licenses in the package isn't licenses.json", package=self.app(more={"assets/licenses.json": b"{}"}))
        self.finds("the page with the licenses in the package isn't licenses.json", package=self.app(more={"assets/licenses.json": None}))

    def test_a_missing_processor(self):
        found = self.problems(self.app(libraries={"lib/x86_64/libphone_jni.so": None}))
        self.assertEqual(found, ["missing for x86_64: libphone_jni.so", "no native library for x86_64"])

    def test_a_library_for_another_processor_in_the_folder(self):
        self.finds("lib/x86_64/libphone_jni.so is made for arm64-v8a", package=self.app(libraries={"lib/x86_64/libphone_jni.so": self.library("arm64-v8a")}))

    def test_a_library_that_is_not_stripped(self):
        self.finds("lib/arm64-v8a/libphone_jni.so isn't stripped: .symtab, .strtab", package=self.app(libraries={"lib/arm64-v8a/libphone_jni.so": self.library("arm64-v8a", strip=False)}))

    def test_a_library_for_small_pages(self):
        self.finds("is laid out for memory pages of 4096 bytes", package=self.app(libraries={"lib/arm64-v8a/libphone_jni.so": self.library("arm64-v8a", page=4096)}))

    def test_a_library_at_the_wrong_place_and_a_compressed_one(self):
        self.app()
        # Without zipalign, a file begins wherever the one before it ends.
        found = self.problems(self.folder / "loose.apk")
        self.assertTrue(any("doesn't begin at a page of 16384 bytes" in problem for problem in found), found)
        with zipfile.ZipFile(self.folder / "loose.apk") as zipped:
            files = {name: zipped.read(name) for name in zipped.namelist()}
        found = self.problems(zip_of(self.folder / "small.apk", files))
        self.assertEqual([problem.split(" is compressed")[0] for problem in found], [f"lib/{processor}/libphone_jni.so" for processor in PROCESSORS])

    def test_a_class_that_only_native_code_looks_for(self):
        planted = {"lib/arm64-v8a/libphone_jni.so": self.library("arm64-v8a", ["org/webrtc/IceCandidate", "org.webrtc.IceCandidate"])}
        self.finds(package=self.app(code=self.code(webrtc="IceCandidate"), libraries=planted))
        self.assertIn("looks for 1 classes by name", self.said)
        self.finds("libphone_jni.so looks for org.webrtc.IceCandidate, and the package has no such class", package=self.app(code=self.code(webrtc="A"), libraries=planted))
        planted = {"lib/x86_64/libphone_jni.so": self.library("x86_64", ["org.jni_zero.JniZero"])}
        self.finds("looks for org.jni_zero.JniZero", package=self.app(libraries=planted))

    def test_a_part_that_has_grown(self):
        self.limits.write_text(self.limits.read_text().replace("other 1000000", "other 10"))
        self.finds('"other" has', package=self.app())
        self.limits.write_text(self.limits.read_text().replace("licenses 1000000\n", ""))
        found = self.problems(self.app())
        self.assertEqual(len(found), 2, found)
        self.assertIn('the size of "licenses" has no limit', "\n".join(found))

    def test_an_older_format_than_the_last_release(self):
        last = self.folder / "formats.txt"
        last.write_text("sent.db 2\ncache.db 1\n")
        with mock.patch.object(release_checks, "LAST_FORMATS", last):
            self.finds(*(f"for {processor} knows sent.db up to format 1, and the last release has written 2" for processor in PROCESSORS), package=self.app())
            last.write_text("sent.db 1\ncache.db 0\n")
            self.finds(package=self.app())

    def test_a_package_that_lacks_our_list_of_what_is_compiled_ahead(self):
        # A list of the libraries alone has methods, too, but none of ours. Without a mark, a method is on the list and isn't compiled.
        for missing in (None, profile(self.code(), "Ljava/"), profile(self.code(), "Lio/cortexkit/alfonso/Main;", is_hot=False)):
            self.finds("nothing of our own is on the list of what Android compiles ahead", package=self.app(more={"assets/dexopt/baseline.prof": missing}))

    def test_a_native_library_that_does_not_say_its_formats(self):
        planted = {"lib/arm64-v8a/libphone_jni.so": self.library("arm64-v8a", formats="nothing")}
        self.finds("couldn't look: libphone_jni.so for arm64-v8a doesn't say the formats", package=self.app(libraries=planted))

    def test_a_release_without_our_library_cannot_be_looked_at(self):
        without = {f"lib/{processor}/libphone_jni.so": None for processor in PROCESSORS}
        without.update({f"lib/{processor}/libmore.so": self.library(processor) for processor in PROCESSORS})
        self.limits.write_text(self.limits.read_text() + "".join(f"library {processor} libmore.so 1000000\n" for processor in PROCESSORS))
        expected = ["not on the list: library libmore.so", "on the list, but not in the app: library libphone_jni.so"]
        self.finds(*expected, package=self.app(libraries=without))
        self.assertIn("NOT CHECKED, because libphone_jni.so isn't in this package", self.said)
        self.finds(*expected, "couldn't look: libphone_jni.so isn't in this package", package=self.app(self.base(number=2), libraries=without), release=2)

    def test_a_bundle_with_other_code(self):
        package = self.app()
        self.finds("base/dex/classes.dex in the bundle isn't the classes.dex of the package", package=package, bundle=self.bundle(package, files={"base/dex/classes.dex": self.code("other")}))
        self.finds("only the bundle has base/assets/more.txt", package=package, bundle=self.bundle(package, files={"base/assets/more.txt": b"x"}))
        self.finds("only the package has lib/x86_64/libphone_jni.so", package=package, bundle=self.bundle(package, files={"base/lib/x86_64/libphone_jni.so": None}))
        self.finds("only the bundle has other/dex/classes.dex", package=package, bundle=self.bundle(package, files={"other/dex/classes.dex": b"x"}))

    def test_a_missing_list_is_not_an_empty_one(self):
        for name in ("SWITCHES", "ADDRESSES", "SIZES", "LAST_FORMATS"):
            with mock.patch.object(release_checks, name, self.folder / "gone.txt"):
                self.finds("couldn't look: the list gone.txt is missing", package=self.app())


class ClassesInComparison(SmallApp):
    def test_a_class_that_differs_is_named(self):
        found = compare_builds.differences("classes.dex", self.code("hello"), self.code("hellp"), {"io.cortexkit.alfonso.Main": "its.real.Name"})
        self.assertEqual(found[0], "class io.cortexkit.alfonso.Main (its.real.Name) differs, in said:()Ljava/lang/String;")
        self.assertEqual(found[1], "texts that only one of them has: 'hello', 'hellp'")
        self.assertEqual(len(found), 2)


if __name__ == "__main__":
    unittest.main()
