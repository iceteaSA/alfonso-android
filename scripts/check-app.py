#!/usr/bin/env python3
"""Builds the release app, runs the tests and lint, and compares the finished APK with app/allowed-in-apk.txt.

The APK is what a person installs. The sources don't show what a library adds to it: permissions,
parts that other apps can start, native code. So nothing here reads the sources.

    scripts/check-app.py                                  build, then look at the release APK
    scripts/check-app.py some.apk --map mapping.txt       only look at this one
    scripts/check-app.py target/release/12 --release 12   look at what scripts/build-release.sh has made
    scripts/check-app.py --test                           only try the check of services, on small APKs that are wrong on purpose

The number is compared with the one that a person gives, or with 1 for an ordinary build. The lists in app/ say what is
meant to be in the app, and scripts/release_checks.py has the checks that go beyond the manifest.
"""
import argparse
import json
import os
import re
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

# A folder of compiled files beside the scripts would count as a change that isn't committed.
sys.dont_write_bytecode = True

import release_checks
from release_checks import CouldNotLook

ROOT = Path(__file__).resolve().parent.parent
ALLOWED = ROOT / "app/allowed-in-apk.txt"
OUTPUTS = ROOT / "target/gradle/app/outputs"
RELEASE = OUTPUTS / "apk/release"
BUILD_TOOLS = "37.0.0"
PLATFORM = "android-37.2"

# Said here a second time on purpose: when the build drops one of them, this must notice.
PROCESSORS = ("arm64-v8a", "armeabi-v7a", "x86_64")

# Where the languages of the app are looked up. The tests have a small one of their own.
SOURCES = ROOT
FOR_PEOPLE, FOR_TESTS = "words/src/main/res", "words/src/debug/res"

PERMISSION_TAGS = ("uses-permission", "uses-permission-sdk-23", "uses-permission-sdk-m", "permission", "permission-group", "permission-tree")
COMPONENT_TAGS = ("activity", "activity-alias", "service", "receiver", "provider")

# The icon in each of its colors is an alias of the one screen. The app counts on this one being on from the beginning.
ICONS = 18
SCREEN = "io.cortexkit.alfonso.MainActivity"
FIRST_ICON = "io.cortexkit.alfonso.icon.butter"

# Every folder of an app that Android can copy, and every way in which it does.
FOLDERS = ("root", "file", "database", "sharedpref", "external", "device_root", "device_file", "device_database", "device_sharedpref")
WAYS_BEFORE_12 = ("full-backup-content",)
WAYS_SINCE_12 = ("cloud-backup", "device-transfer", "cross-platform-transfer")

# What the manifest has to say to Firebase, so that it sends no statistics, begins nothing by itself, and shows nothing by itself.
FIREBASE = {
    "firebase_messaging_auto_init_enabled": "false",
    "firebase_messaging_installation_id_enabled": "true",
    "firebase_messaging_notification_delegation_enabled": "false",
    "firebase_data_collection_default_enabled": "false",
    "firebase_analytics_collection_deactivated": "true",
    "delivery_metrics_exported_to_big_query_enabled": "false",
}
# Parts that would do it all the same. A name begins with one of these.
NOT_OF_FIREBASE = {
    "com.google.android.datatransport.": "it sends statistics",
    "com.google.firebase.datatransport.": "it sends statistics",
    "com.google.android.gms.measurement.": "it sends statistics",
    "com.google.firebase.analytics.": "it sends statistics",
    "com.google.firebase.provider.FirebaseInitProvider": "it begins with each process, and nobody has allowed alerts yet",
    "com.google.firebase.messaging.FirebaseMessagingService": "it would show what stands in a message as it is",
}
# Google's services wake the app through this one, and nobody else may.
WAKES = "com.google.firebase.iid.FirebaseInstanceIdReceiver"
ONLY_GOOGLE = "com.google.android.c2dm.permission.SEND"


class Element:
    def __init__(self, tag):
        self.tag, self.attributes, self.children = tag, {}, []

    def all(self, *tags):
        for child in self.children:
            if child.tag in tags:
                yield child
            yield from child.all(*tags)


class Apk:
    def __init__(self, path):
        self.path = path
        self.aapt2 = Path(os.environ["ANDROID_HOME"], "build-tools", BUILD_TOOLS, "aapt2")
        self.resources = None

    def dump(self, *what):
        return subprocess.run([self.aapt2, "dump", *what, self.path], check=True, stdout=subprocess.PIPE, text=True).stdout

    def xml(self, file):
        """The compiled XML file as a tree. The first element hangs below a nameless one."""
        top = Element("")
        above = [(-1, top)]
        for line in self.dump("xmltree", "--file", file).splitlines():
            depth = len(line) - len(line.lstrip())
            element = re.match(r"\s*E: (\S+)", line)
            attribute = re.match(r'\s*A: (?:[^"=(]*[:/])?([\w-]+)(?:\(0x[0-9a-f]+\))?=(?:"(.*)" \(Raw: .*\)|(.*))$', line)
            if element:
                while above[-1][0] >= depth:
                    above.pop()
                new = Element(element.group(1))
                above[-1][1].children.append(new)
                above.append((depth, new))
            elif attribute:
                name, text, value = attribute.groups()
                above[-1][1].attributes[name] = value if text is None else text
            elif re.match(r"\s*A: ", line):
                raise SystemExit(f"{file}: this line of aapt2 is new to me: {line.strip()}")
        return top

    def files_of(self, reference):
        """All files behind a reference like @0x7f080000. There can be one for each version of Android."""
        if self.resources is None:
            self.resources = {}
            current = None
            for line in self.dump("resources").splitlines():
                start = re.match(r"\s*resource (0x[0-9a-f]+) ", line)
                file = re.match(r"\s*\(.*\) \(file\) (\S+)", line)
                if start:
                    current = self.resources.setdefault("@" + start.group(1), [])
                elif file and current is not None:
                    current.append(file.group(1))
        return self.resources.get(reference, [])


def open_folders(rules, way):
    """What one file of rules lets out of the phone on this way."""
    sections = list(rules.all(way))
    if not sections:
        return {f"backup {way} {folder}" for folder in FOLDERS}
    found = set()
    for section in sections:
        closed = {rule.attributes.get("domain") for rule in section.all("exclude") if rule.attributes.get("path", ".") in ("", ".", "./")}
        found |= {f"backup {way} {folder}" for folder in FOLDERS if folder not in closed}
        found |= {f"backup {way} {rule.attributes.get('domain')}" for rule in section.all("include")}
    return found


def backups(apk, application):
    found = set()
    if application.get("allowBackup") != "false":
        found.add("backup allowBackup")
    if "backupAgent" in application:
        # Code of its own decides what goes into the backup, whatever the rules say.
        found.add(f"backup agent {application['backupAgent']}")
    for attribute, ways in (("fullBackupContent", WAYS_BEFORE_12), ("dataExtractionRules", WAYS_SINCE_12)):
        files = apk.files_of(application.get(attribute))
        for rules in [apk.xml(file) for file in files] or [Element("")]:
            for way in ways:
                found |= open_folders(rules, way)
    return found


def exported(component):
    said = component.attributes.get("exported")
    # Anything but a plain "false" counts, also a value that depends on the version of Android.
    return said != "false" if said is not None else any(component.all("intent-filter"))


def is_on_home_screens(component):
    """Whether one of its filters is the one with which home screens look for apps."""
    return any(
        "android.intent.action.MAIN" in {action.attributes.get("name") for action in each.all("action")}
        and "android.intent.category.LAUNCHER" in {category.attributes.get("name") for category in each.all("category")}
        for each in component.all("intent-filter")
    )


def icons(manifest):
    """Without an icon nobody can open the app, and with two of them it looks like two apps."""
    aliases = list(manifest.all("activity-alias"))
    problems = [] if len(aliases) == ICONS else [f"{len(aliases)} aliases for the icon and not {ICONS}"]
    pictures = {}
    for alias in aliases:
        name, target, picture = (alias.attributes.get(attribute) for attribute in ("name", "targetActivity", "icon"))
        if target != SCREEN:
            problems.append(f"{name} opens {target} and not {SCREEN}")
        if not is_on_home_screens(alias):
            problems.append(f"home screens don't show {name}, so without another one the app has no icon")
        if picture is None:
            problems.append(f"{name} has no icon of its own")
        elif picture in pictures:
            problems.append(f"{name} has the same icon as {pictures[picture]}")
        pictures.setdefault(picture, name)
    # Anything but a plain "false" counts as on, also a value that depends on the version of Android.
    on = [alias.attributes.get("name") for alias in aliases if alias.attributes.get("enabled") != "false"]
    if on != [FIRST_ICON]:
        problems.append(f"switched on from the beginning: {', '.join(map(str, on)) or 'no icon'}. Only {FIRST_ICON} is meant to be")
    for component in manifest.all(*COMPONENT_TAGS):
        name = component.attributes.get("name")
        if component.tag != "activity-alias" and is_on_home_screens(component):
            problems.append(f"{name} has an icon that stays when another color is chosen")
        if name == SCREEN and exported(component):
            problems.append(f"other apps can start {name} itself, and not only through its icons")
    return problems


def language_of(configuration):
    """Android names what a resource is for like "de-rAT-night" or "b+sr+Latn", and the language is always in front. "car" is a screen in a car."""
    found = re.match(r"(?:mcc\d+-?)?(?:mnc\d+-?)?(?:b\+)?([a-z]{2,3})(?=[-+]|$)", configuration)
    return found.group(1) if found and found.group(1) != "car" else None


def folders(where):
    """The languages that have a folder there, each with the name that Android's page "App languages" gives it: "de", or "zh-Hans"."""
    names = [folder.name[len("values-"):] for folder in (SOURCES / where).glob("values-*")]
    return {re.sub(r"^b-|(?<=-)r(?=[A-Z]{2}$)", "", name.replace("+", "-")): language_of(name) for name in names if language_of(name)}


def languages(apk, manifest):
    """A release speaks English and what lies in FOR_PEOPLE, and nothing else. A language that a library brings along costs a place for each
    of our sentences, one that is only in test builds hasn't been read by anybody who speaks it, and one of ours can get lost, because the
    build takes out what it isn't told to keep and says nothing."""
    ours, tests = {"en": "en", **folders(FOR_PEOPLE)}, folders(FOR_TESTS)
    there = {language_of(line.strip()) for line in apk.dump("configurations").splitlines()} - {None}
    problems = []
    for name in sorted(there - set(ours.values())):
        problems.append(f"it has a language that only test builds may have, from {FOR_TESTS}: {name}" if name in tests.values() else f"it has sentences in a language that isn't in {FOR_PEOPLE}: {name}")
    # A package without a second language doesn't say that it has English.
    problems += [f"it is without a language that is in {FOR_PEOPLE}: {name}" for name, language in sorted(ours.items()) if language not in there | {"en"}]
    # Another module can bring a language only along with all the others.
    for folder in sorted(SOURCES.glob("*/src/main/res/values-*")):
        if (language := language_of(folder.name[len("values-"):])) and language not in ours.values():
            problems.append(f"{folder.relative_to(SOURCES)} is in a language that isn't in {FOR_PEOPLE}: {language}")
    reference = next(manifest.all("application")).attributes.get("localeConfig")
    listed = {locale.attributes.get("name") for file in apk.files_of(reference) for locale in apk.xml(file).all("locale")}
    if listed != set(ours):
        problems.append(f"Android's page \"App languages\" has {', '.join(sorted(listed)) or 'nothing'} and not {', '.join(sorted(ours))}")
    return problems


def firebase(manifest):
    """Alerts come through a library of Google's, which by itself would do more than bring them."""
    said = {}
    for each in manifest.all("meta-data"):
        said[each.attributes.get("name")] = each.attributes.get("value")
    problems = [
        f"the manifest says {said[name]} for {name} and not {value}" if name in said else f"the manifest doesn't say {value} for {name}"
        for name, value in FIREBASE.items() if said.get(name) != value
    ]
    # Firebase finds its own parts by names like "com.google.firebase.components:<class>".
    names = [component.attributes.get("name", "") for component in manifest.all(*COMPONENT_TAGS)] + [str(name).rpartition(":")[2] for name in said]
    for name in names:
        problems += [f"{name} is in the manifest: {reason}" for start, reason in NOT_OF_FIREBASE.items() if name.startswith(start)]
    for receiver in manifest.all("receiver"):
        if receiver.attributes.get("name") == WAKES and receiver.attributes.get("permission") != ONLY_GOOGLE:
            problems.append(f"any app can send a message to {WAKES}, because it doesn't ask for {ONLY_GOOGLE}")
    return problems


def isolated(service):
    # Only a plain "true". Android takes everything else for a "no", and a value that depends on its version for a maybe.
    return service.attributes.get("isolatedProcess") == "true"


def open_isolated_services(manifest):
    """An isolated service reads what strangers have written. No line on the list can allow other apps to start one."""
    return [
        f"isolated, but other apps can start it: {service.attributes.get('name')}"
        for service in manifest.all("service")
        if isolated(service) and exported(service)
    ]


def needed_features(apk):
    """What a phone must have. aapt2 also names the features that a permission implies when the manifest is silent about them."""
    names = re.findall(r"^\s*uses-(?:implied-)?feature(?:-sdk-23)?: name='([^']+)'", apk.dump("badging"), re.M)
    # Every phone and tablet has this one. aapt2 names it for each app.
    return set(names) - {"android.hardware.faketouch"}


def compare(apk, allowed):
    """Returns the problems, everything that was found, and the native code by processor."""
    manifest = apk.xml("AndroidManifest.xml")
    application = next(manifest.all("application")).attributes
    problems = []

    found = {f"permission {e.attributes.get('name')}" for e in manifest.all(*PERMISSION_TAGS)}
    found |= {f"exported {e.attributes.get('name')}" for e in manifest.all(*COMPONENT_TAGS) if exported(e)}
    found |= {f"lends {e.attributes.get('name')}" for e in manifest.all("provider") if e.attributes.get("grantUriPermissions", "false") != "false"}
    found |= {f"process {e.attributes['process']}" for e in manifest.all("application", *COMPONENT_TAGS) if "process" in e.attributes}
    found |= {f"isolated {e.attributes.get('name')}" for e in manifest.all("service") if isolated(e)}
    found |= {f"needs {name}" for name in needed_features(apk)}
    found |= backups(apk, application)

    problems += open_isolated_services(manifest)
    if application.get("debuggable", "false") != "false":
        problems.append("it is debuggable: anybody with a cable can read everything in it")

    with zipfile.ZipFile(apk.path) as zipped:
        entries = sorted(zipped.infolist(), key=lambda entry: entry.header_offset)
        end = zipped.start_dir
    native = {}
    # From one file to the next, so that the empty bytes in front of a library count for its processor.
    for entry, after in zip(entries, [entry.header_offset for entry in entries[1:]] + [end]):
        inside = re.fullmatch(r"lib/([^/]+)/(.+)", entry.filename)
        if inside:
            native.setdefault(inside.group(1), {})[inside.group(2)] = after - entry.header_offset
            found.add(f"library {inside.group(2)}")
        elif entry.filename.endswith(".so"):
            found.add(f"library {entry.filename}")

    problems += [f"not on the list: {name}" for name in sorted(found - allowed)]
    problems += [f"on the list, but not in the app: {name}" for name in sorted(allowed - found)]
    problems += [f"libraries for a processor that we don't build for: {other}" for other in sorted(set(native) - set(PROCESSORS))]
    names = {name for files in native.values() for name in files}
    for processor in PROCESSORS:
        problems += [f"missing for {processor}: {name}" for name in sorted(names - set(native.get(processor, {})))]
    return problems, found, native


def look_at(path, allowed):
    problems, found, native = compare(Apk(path), allowed)
    size = os.path.getsize(path)
    print(f"  {len(found)} things to compare with {ALLOWED.relative_to(ROOT)}. For one phone the app has:")
    for processor in PROCESSORS:
        others = sum(sum(files.values()) for other, files in native.items() if other != processor)
        print(f"  {processor:<12} {(size - others) / 1000:>9,.1f} kB")
    return problems


def test():
    """Breaks an isolated service in every way that matters, and moves it into a process of its own, in real APKs. Wants to hear of each."""
    right = 'android:exported="false" android:isolatedProcess="true"'
    listed = {"isolated some.Reader"}
    cases = [
        # what stands in the manifest, what the list allows, what has to be said about it
        (right, listed, []),
        ('android:exported="false"', listed, ["on the list, but not in the app: isolated some.Reader"]),
        ('android:exported="false" android:isolatedProcess="false"', listed, ["on the list, but not in the app: isolated some.Reader"]),
        ('android:exported="true" android:isolatedProcess="true"', listed, ["isolated, but other apps can start it: some.Reader", "not on the list: exported some.Reader"]),
        ('android:exported="true" android:isolatedProcess="true"', listed | {"exported some.Reader"}, ["isolated, but other apps can start it: some.Reader"]),
        (right, set(), ["not on the list: isolated some.Reader"]),
        (f'{right} android:process=":new"', listed, ["not on the list: process :new"]),
    ]
    home = Path(os.environ["ANDROID_HOME"])
    with tempfile.TemporaryDirectory() as folder:
        manifest, apk = Path(folder, "AndroidManifest.xml"), Path(folder, "small.apk")
        for attributes, allowed, expected in cases:
            manifest.write_text(
                '<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="some.app">'
                f'<application android:allowBackup="false"><service android:name="some.Reader" {attributes} /></application></manifest>'
            )
            subprocess.run([home / "build-tools" / BUILD_TOOLS / "aapt2", "link", "-o", apk, "--manifest", manifest, "-I", home / "platforms" / PLATFORM / "android.jar"], check=True)
            # These APKs say nothing about backups, and that isn't what is tried here.
            problems, _, _ = compare(Apk(apk), allowed)
            heard = [problem for problem in problems if "backup" not in problem]
            if sorted(heard) != sorted(expected):
                sys.exit(f"this check is broken. For a service with {attributes} it says {heard} and not {expected}")
    print(f"the check itself: {len(cases)} services tried, each judged as it should be")


def look_deeper(path, name_map, bundle_file, release):
    """The checks of release_checks.py. One that can't look is a problem like any other."""
    try:
        package = release_checks.Package(path, name_map)
    except CouldNotLook as error:
        return [f"couldn't look: {error}"]
    manifest = next(Apk(path).xml("AndroidManifest.xml").all("manifest"))
    checks = [
        lambda: icons(manifest),
        lambda: languages(Apk(path), manifest),
        lambda: firebase(manifest),
        lambda: release_checks.kind_of_build(manifest, 1 if release is None else release),
        lambda: release_checks.page_without_network(manifest),
        lambda: release_checks.alerts(package),
        lambda: release_checks.test_switches(package),
        lambda: release_checks.addresses(package),
        lambda: release_checks.native_libraries(package, PROCESSORS),
        lambda: release_checks.classes_for_native_code(package),
        lambda: release_checks.size_limits(package, PROCESSORS),
        lambda: release_checks.file_formats(package, release is not None),
        lambda: release_checks.start_profile(package),
    ]
    if bundle_file is None:
        print("  the bundle for Google: NOT CHECKED, because none was given")
        checks.append(lambda: release_checks.licenses(package))
    else:
        bundle = release_checks.read_bundle(bundle_file)
        checks.append(lambda: release_checks.licenses(package, bundle))
        checks.append(lambda: release_checks.bundle_is_the_same(package, bundle))
    problems = []
    for check in checks:
        try:
            problems += check()
        except CouldNotLook as error:
            problems.append(f"couldn't look: {error}")
    return problems


def the_only(folder, pattern):
    files = list(folder.glob(pattern))
    if len(files) != 1:
        sys.exit(f"expected one {pattern} in {folder}, found {len(files)}")
    return files[0]


def of_build_release(folder, number):
    """The parts of a finished release, after they were compared with its receipt."""
    receipt = json.loads((folder / "receipt.json").read_text())
    if receipt["number"] != number:
        sys.exit(f"the receipt in {folder} is for number {receipt['number']} and not {number}")
    for name, said in receipt["files"].items():
        if release_checks.digest((folder / name).read_bytes()) != said["sha256"]:
            sys.exit(f"{folder / name} isn't the file that the receipt names")
    return the_only(folder, "*.apk"), folder / "mapping.txt", the_only(folder, "*.aab")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("package", nargs="?", type=Path, help="an APK, or a folder from scripts/build-release.sh")
    parser.add_argument("--map", type=Path, help="the name map of the shrinker for this APK")
    parser.add_argument("--bundle", type=Path, help="the bundle for Google from the same build")
    parser.add_argument("--release", type=int, metavar="NUMBER", help="this is to be the release with this number")
    parser.add_argument("--test", action="store_true", help="only try the check of services")
    asked = parser.parse_args()
    if "ANDROID_HOME" not in os.environ:
        sys.exit("ANDROID_HOME is not set. First: source scripts/android-env.sh")
    if asked.test:
        return test()
    if asked.release is not None and asked.release < 2:
        sys.exit("releases begin with 2, because every ordinary build has the number 1")
    lines = [line.split("#")[0].split() for line in ALLOWED.read_text().splitlines()]
    allowed = {" ".join(line) for line in lines if line}

    if asked.package is not None and asked.package.is_dir():
        if asked.release is None:
            sys.exit("which number is this release meant to have? --release NUMBER")
        apk, name_map, bundle = of_build_release(asked.package, asked.release)
    elif asked.package is not None:
        apk, name_map, bundle = asked.package, asked.map, asked.bundle
    else:
        test()
        # No daemon: it would stay behind with its 3 GB after the check.
        subprocess.run([ROOT / "gradlew", "--no-daemon", ":app:assembleRelease", ":app:bundleRelease", "check"], cwd=ROOT, check=True)
        apk = the_only(RELEASE, "*.apk")
        apk = apk.relative_to(Path.cwd()) if Path.cwd() in apk.parents else apk
        name_map, bundle = OUTPUTS / "mapping/release/mapping.txt", the_only(OUTPUTS / "bundle/release", "*.aab")

    problems = look_at(apk, allowed) + look_deeper(apk, name_map, bundle, asked.release)
    for problem in problems:
        print(f"  {problem}", file=sys.stderr)
    if problems:
        sys.exit(1)
    print("  nothing else is in it")


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as failed:
        sys.exit(f"failed: {' '.join(str(part) for part in failed.cmd)}")
