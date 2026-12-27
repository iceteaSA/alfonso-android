#!/usr/bin/env python3
"""The page with the licenses of everything in the app: app/src/main/assets/licenses.json.

    scripts/licenses.py pins     fast, without network: was the page made for today's lock files, and is all of it allowed?
    scripts/licenses.py check    make it again and compare every byte
    scripts/licenses.py write    make it again and keep it

The page names what is really in the released app: the Rust crates that are compiled into its native libraries for one of
the three processors, Android's libraries from app/gradle.lockfile, and the typefaces. Tools of the build aren't on it.
app/allowed-licenses.txt is the one list of licenses that may be there.

`write` and `check` need the Rust of this repository, a network, and a build server or a Mac. cargo-about reads the licenses
of the crates. For Android's libraries nothing comparable exists that also gives the texts, so that part is done here.
"""
import hashlib
import json
import os
import platform
import re
import struct
import subprocess
import sys
import tarfile
import tempfile
import urllib.error
import urllib.request
import xml.etree.ElementTree as ElementTree
import zipfile
from html.parser import HTMLParser
from io import BytesIO
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
PAGE = Path("app/src/main/assets/licenses.json")
RECORD = Path("app/licenses-written-for.json")
ALLOWED = Path("app/allowed-licenses.txt")
GRADLE_LOCK = Path("app/gradle.lockfile")
CHECKSUMS = Path("gradle/verification-metadata.xml")
# For the many libraries that name their license and don't bring its text along.
TEXTS = {
    "Apache-2.0": Path("scripts/texts/Apache-2.0.txt"),
    # From dl.google.com/android/repository/repository2-3.xml, "android-sdk-license". It has no name on spdx.org.
    "LicenseRef-Android-SDK": Path("scripts/texts/android-sdk.txt"),
}
# A library that has more than one license, but brings the text of only one along. Or a crate that brings none.
MISSING_TEXTS = {
    # From github.com/jni-rs/jni-rs at v0.22.5, file LICENSE-MIT.
    ("jni", "MIT"): Path("scripts/texts/jni-MIT.txt"),
    # libyuv is in its native library. From chromium.googlesource.com/libyuv/libyuv, file LICENSE.
    ("androidx.camera:camera-core", "BSD-3-Clause"): Path("scripts/texts/libyuv-BSD-3-Clause.txt"),
    # Protocol Buffers under another package name. From github.com/protocolbuffers/protobuf, file LICENSE.
    ("androidx.datastore:datastore-preferences-external-protobuf", "BSD-3-Clause"): Path("scripts/texts/protobuf-BSD-3-Clause.txt"),
}
# CortexKit's own crates bring no license file along, so the text of theirs names nobody.
OWN_CRATES = re.compile(r"(aft|cingulate|cortexkit|subc)-|rune-(core|highlights|mermaid)$")
# WebRTC's package holds no license text at all, and its native file is made of the work of thirty others. What is in there has
# been looked up in its sources, for one version. README.md beside the list says how.
PARTS = {("io.github.webrtc-sdk", "android"): Path("scripts/texts/webrtc/parts.json")}
# Words that stand in the text of each license, to see whether a library brings the right one along.
WORDS = {
    "Apache-2.0": "Apache License",
    "MIT": "Permission is hereby granted, free of charge",
    "BSD-3-Clause": "Redistribution and use in source and binary forms",
    "ISC": "Permission to use, copy, modify, and/or distribute this software",
    "LicenseRef-Android-SDK": "Android Software Development Kit License Agreement",
}
# What stands in a license text where a name belongs.
TEMPLATE = re.compile(r"<(year|owner|copyright holders)>")

class Library(NamedTuple):
    """A crate that Gradle builds into the app, with its features there, and the workspace whose lock file pins what's in it."""

    workspace: Path
    crate: str
    features: tuple

    @property
    def folder(self):
        return self.workspace / self.crate

    @property
    def lock(self):
        return self.workspace / "Cargo.lock"


LIBRARIES = (
    Library(Path("rust"), "phone-jni", ("--no-default-features", "--features", "net")),
    Library(Path("diagram/rust"), "alfonso-diagram-jni", ()),
)
TARGETS = ("aarch64-linux-android", "armv7-linux-androideabi", "x86_64-linux-android")

CARGO_ABOUT = "0.9.3"
CARGO_ABOUT_SUMS = {
    "x86_64-unknown-linux-musl": "3ad1e94ea1e63d69d1961f4fb15ccbbe9575d906111f96d2cb4dce6df48f71b4",
    "aarch64-apple-darwin": "45520df8680978a6e7c4023ace0e3f311c73efc208cd68e5a7f4ed4822fa0349",
}

# Each typeface: its name on the page, the file in the app, and its license.
TYPEFACES = (
    ("Google Sans Flex", "design/src/main/res/font/google_sans_flex_rounded.ttf", "design/licenses/GoogleSansFlex-OFL.txt"),
    ("Source Serif 4", "design/src/main/res/font/source_serif.ttf", "design/licenses/SourceSerif4-OFL.txt"),
)

# The signs that a computer calls by their names: the file of lucide-static with this version, letter for letter. The typeface itself says
# "1.0" whatever version it's from, so the version stands here. Lucide's text has that of Feather in it, from which some of the signs come.
SIGNS = ("Lucide", "design/src/main/res/font/lucide.ttf", "design/licenses/Lucide-ISC.txt")
SIGNS_VERSION = "0.548.0"

# The drawings from which scripts/provider-marks.py makes the marks of the providers, by the commit of models.dev from which the iPhone took them.
MARKS = ("models.dev, the marks of the providers", "design/licenses/models.dev-MIT.txt")
MARKS_VERSION = "9afe121d524c"

REPOSITORIES = ("https://dl.google.com/dl/android/maven2", "https://maven-central-eu.storage-download.googleapis.com/maven2", "https://repo.maven.apache.org/maven2")

# What the makers of Android's libraries call their licenses. A name that isn't here stops the script, so that a person
# reads it once.
CALLED = {
    "Apache 2.0": "Apache-2.0",
    "Apache-2.0": "Apache-2.0",
    "Apache License V2.0": "Apache-2.0",
    "Apache License, Version 2.0": "Apache-2.0",
    "The Apache License, Version 2.0": "Apache-2.0",
    "The Apache Software License, Version 2.0": "Apache-2.0",
    "The MIT License": "MIT",
    "MIT": "MIT",
    "BSD-3-Clause": "BSD-3-Clause",
    "Android Software Development Kit License": "LicenseRef-Android-SDK",
}

# These want the reader to be told where the source is.
NAMES_ITS_SOURCE = {"MPL-2.0"}


class LicensesError(Exception):
    pass


def digest(data):
    return hashlib.sha256(data).hexdigest()


# ---- The list of allowed licenses ----


def allowed_licenses(root):
    """Which licenses anything may have, and which only some libraries by name."""
    everywhere, only = [], {}
    for line in (root / ALLOWED).read_text().splitlines():
        words = line.split("#")[0].split()
        if len(words) > 2 and words[1] == "only":
            only[words[0]] = set(words[2:])
        elif len(words) == 1:
            everywhere.append(words[0])
        elif words:
            raise LicensesError(f"{ALLOWED}: \"{line}\" is neither a license nor \"<license> only <library> ...\"")
    if not everywhere:
        raise LicensesError(f"{ALLOWED} names no license")
    return everywhere, only


def not_allowed(libraries, allowed):
    everywhere, only = allowed
    return [
        f"{library['name']} {library['version']}: {license}"
        for library in libraries
        for license in library["license"].replace(" WITH ", "_WITH_").split(" AND ")
        if license.replace("_WITH_", " WITH ") not in map(with_spaces, everywhere)
        and library["name"] not in only.get(license, ())
    ]


def with_spaces(license):
    """An exception stands in the list as Apache-2.0_WITH_LLVM-exception, because a space ends a word there."""
    return license.replace("_WITH_", " WITH ")


# ---- What the page was made for ----


def crates_of(lock):
    """The crates of others in Cargo.lock. Our own can come and go without a change of the page."""
    crates = []
    for block in lock.split("[[package]]")[1:]:
        fields = dict(re.findall(r'^(name|version|source|checksum) = "(.*)"$', block, re.M))
        if "source" in fields:
            crates.append((f"{fields['name']} {fields['version']}", fields.get("checksum", fields["source"])))
    if not crates:
        raise LicensesError("a Cargo.lock names no crate, so it has another form than this script knows")
    return crates


def android_libraries_of(lock):
    libraries = []
    for line in lock.splitlines():
        if line and not line.startswith(("#", "empty=")):
            place, _, _ = line.partition("=")
            if place.count(":") != 2:
                raise LicensesError(f"{GRADLE_LOCK}: this line is new to me: {line}")
            libraries.append(tuple(place.split(":")))
    if not libraries:
        raise LicensesError(f"{GRADLE_LOCK} names no library")
    return sorted(libraries)


def record_of(root, page):
    # Both libraries can have the same crate in them.
    crates = sorted({crate for library in LIBRARIES for crate in crates_of((root / library.lock).read_text())})
    typefaces = {file: digest((root / file).read_bytes()) for _, *files in (*TYPEFACES, SIGNS, MARKS) for file in files}
    libraries = android_libraries_of((root / GRADLE_LOCK).read_text())
    record = {
        "native libraries": [library.crate for library in LIBRARIES if (root / library.folder).is_dir()],
        "crates": [name for name, _ in crates],
        "sums of the crates": digest(repr(crates).encode()),
        "Android's libraries": [":".join(library) for library in libraries],
        "typefaces": typefaces,
        "page": digest(page),
    }
    # One that isn't in the app needs no line here.
    parts = {":".join(library[:2]): digest(repr(parts_of(root, library)[1]).encode()) for library in libraries if library[:2] in PARTS}
    return {**record, "parts": parts} if parts else record


def as_bytes(value):
    return (json.dumps(value, indent=1, ensure_ascii=False) + "\n").encode()


def check_pins(root):
    for file in (PAGE, RECORD):
        if not (root / file).is_file():
            raise LicensesError(f"{file} is missing: scripts/licenses.py write")
    page = (root / PAGE).read_bytes()
    record, now = json.loads((root / RECORD).read_text()), record_of(root, page)
    changed = []
    for key, value in now.items():
        before = record.get(key)
        if before == value:
            continue
        if isinstance(value, list) and isinstance(before, list):
            changed += [f"{key}: {name} is new" for name in value if name not in before]
            changed += [f"{key}: {name} is gone" for name in before if name not in value]
        else:
            changed.append(f"{key} isn't the same any more")
    if changed:
        raise LicensesError("the page with the licenses was made for something else:\n  " + "\n  ".join(changed) + "\nmake it anew on a build server: scripts/licenses.py write")
    return check_page(root, page)


def check_page(root, page):
    page = json.loads(page)
    libraries, texts = page["libraries"], page["texts"]
    if not libraries:
        raise LicensesError("the page is empty")
    refused = not_allowed(libraries, allowed_licenses(root))
    if refused:
        raise LicensesError(f"these licenses aren't on the list {ALLOWED}:\n  " + "\n  ".join(refused))
    for library in libraries:
        if not library["texts"] or any(not texts[number].strip() for number in library["texts"]):
            raise LicensesError(f"{library['name']} has no license text")
        if NAMES_ITS_SOURCE & set(library["license"].split(" AND ")) and not library.get("source"):
            raise LicensesError(f"{library['name']} has to say where its source is")
    return libraries


# ---- The network ----


def fetch(url):
    try:
        with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "alfonso-android-licenses"}), timeout=60) as reply:
            return reply.read()
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return None
        raise LicensesError(f"{url}: {error}") from error
    except OSError as error:
        raise LicensesError(f"{url}: {error}") from error


# ---- Rust ----


def run(*command, **options):
    result = subprocess.run([str(part) for part in command], stdout=subprocess.PIPE, text=True, **options)
    if result.returncode:
        raise LicensesError(f"failed: {' '.join(str(part) for part in command)}")
    return result.stdout


def cargo_about(folder):
    host = {("Linux", "x86_64"): "x86_64-unknown-linux-musl", ("Darwin", "arm64"): "aarch64-apple-darwin"}.get((platform.system(), platform.machine()))
    if host is None:
        raise LicensesError("cargo-about is pinned for x64 Linux and for Macs with Apple's processors only")
    name = f"cargo-about-{CARGO_ABOUT}-{host}"
    archive = fetch(f"https://github.com/EmbarkStudios/cargo-about/releases/download/{CARGO_ABOUT}/{name}.tar.gz")
    if archive is None or digest(archive) != CARGO_ABOUT_SUMS[host]:
        raise LicensesError("cargo-about isn't the file that is pinned here")
    with tarfile.open(fileobj=BytesIO(archive)) as packed:
        (folder / "cargo-about").write_bytes(packed.extractfile(f"{name}/cargo-about").read())
    (folder / "cargo-about").chmod(0o755)
    return folder / "cargo-about"


def about_config(allowed):
    everywhere, only = allowed
    lines = [
        f"accepted = {json.dumps([with_spaces(license) for license in everywhere])}",
        f"targets = {json.dumps(TARGETS)}",
        "ignore-build-dependencies = true",
        "ignore-dev-dependencies = true",
        "private = { ignore = true }",
        'workarounds = ["ring", "rustls"]',
    ]
    by_library = {}
    for license, names in only.items():
        # Android's libraries have a colon in their names, and cargo-about knows nothing of them.
        for name in (name for name in names if ":" not in name):
            by_library.setdefault(name, []).append(license)
    for name, licenses in sorted(by_library.items()):
        # The list also has parts of libraries (webrtc/g711) and Android's libraries (group:name). They're no crates, and as the
        # name of a section nobody could read them.
        if re.fullmatch(r"[\w-]+", name):
            lines += [f"[{name}]", f"accepted = {json.dumps(licenses)}"]
    return "\n".join(lines) + "\n"


def crates_in(root, library):
    """The crates that are compiled into a native library, without the tools and macros that run on the building computer."""
    crates = set()
    for target in TARGETS:
        tree = run("cargo", "tree", "--locked", "--package", library.crate, *library.features, "--target", target,
                   "--edges", "normal,no-proc-macro", "--prefix", "none", "--format", "{p}", cwd=root / library.workspace)
        for line in tree.splitlines():
            crate = re.match(r"(\S+) v(\S+)(?: \((.*?)\))?", line)
            if crate and not (crate.group(3) or "").startswith("/"):
                crates.add(crate.groups()[:2])
    return crates


def rust_libraries(root, folder, allowed):
    (folder / "about.toml").write_text(about_config(allowed))
    about = cargo_about(folder)
    wanted, found = set(), {}
    for library in LIBRARIES:
        crates = crates_in(root, library)
        run(about, "generate", "--locked", "--fail", "--config", folder / "about.toml", *library.features, "--format", "json",
            "--manifest-path", root / library.folder / "Cargo.toml", "--output-file", folder / "about.json")
        metadata = json.loads(run("cargo", "metadata", "--locked", "--format-version", "1", *library.features,
                                  "--manifest-path", root / library.folder / "Cargo.toml", cwd=root / library.workspace))
        packages = {(crate["name"], crate["version"]): crate for crate in metadata["packages"]}
        for license in json.loads((folder / "about.json").read_text())["licenses"]:
            for user in license["used_by"]:
                crate = user["crate"]["name"], user["crate"]["version"]
                if crate not in crates:
                    continue
                entry = found.setdefault(crate, {"licenses": set(), "texts": set()})
                entry["licenses"].add(license["id"])
                entry["texts"].add(with_names(root, packages[crate], license["id"], license["text"]))
        for crate in sorted(crates - set(found)):
            found[crate] = unpublished(root / library.workspace, *crate, allowed)
        wanted |= crates
    libraries = []
    for name, version in sorted(wanted):
        entry = found[name, version]
        library = {"name": name, "version": version, "license": " AND ".join(sorted(entry["licenses"])), "texts": sorted(entry["texts"])}
        if NAMES_ITS_SOURCE & entry["licenses"]:
            library["source"] = entry.get("source") or f"https://crates.io/crates/{name}/{version}"
        libraries.append(library)
    return [*libraries, rust_itself(root)]


def with_names(root, crate, license, text):
    """cargo-about gives the bare template of a license when it doesn't recognize the file of a crate. Then the file itself counts."""
    name, version = crate["name"], crate["version"]
    if not TEMPLATE.search(text) or OWN_CRATES.match(name):
        return text
    missing = MISSING_TEXTS.get((name, license))
    for candidate in [*crate_texts(crate, license), *([(root / missing).read_text()] if missing else [])]:
        if not TEMPLATE.search(candidate):
            return candidate
    raise LicensesError(f"{name} {version} is under {license}, and no text of it names the copyright holder")


def crate_texts(crate, license):
    """The files with this license in the folder of a crate, and in those above it in the same repository."""
    folder = Path(crate["manifest_path"]).parent
    checkout = next((above for above in (folder, *folder.parents) if (above / ".git").exists()), folder)
    for place in (folder, *(above for above in folder.parents if checkout == above or checkout in above.parents)):
        for file in sorted(place.glob("LICENSE*")):
            text = file.read_text()
            if license in WORDS and WORDS[license] in " ".join(text.split()):
                yield text


def unpublished(workspace, name, version, allowed):
    """The license of a crate that comes from a git repository and is marked "publish = false". cargo-about leaves such a crate
    out, because it takes it for one of ours."""
    metadata = json.loads(run("cargo", "metadata", "--locked", "--format-version", "1", cwd=workspace))
    crate = next(package for package in metadata["packages"] if (package["name"], package["version"]) == (name, version))
    if not (crate["source"] or "").startswith("git+"):
        raise LicensesError(f"cargo-about says nothing about {name} {version}")
    # Of two licenses to choose from, the one that stands first on our list.
    said = set(re.split(r" OR |/", crate["license"] or ""))
    license = next((license for license in map(with_spaces, allowed[0]) if license in said), None)
    if license is None:
        raise LicensesError(f"{name} {version} says {crate['license']} for its license, and nothing of that is on the list {ALLOWED}")
    for text in crate_texts(crate, license):
        entry = {"licenses": {license}, "texts": {text}}
        return link_words_with_its_list(entry, Path(crate["manifest_path"]).parent, crate) if name == "link-words" else entry
    raise LicensesError(f"{name} {version} is under {license} and brings no text of it along")


def link_words_with_its_list(entry, folder, crate):
    """link-words says `MIT` in its Cargo.toml, but the Public Suffix List in it, and the table made from it, are under MPL 2.0.

    So its page entry has to carry the MPL text and the list's own notice beside MIT's, and point at the source of the commit it
    was built from rather than a crates.io page it doesn't have (the crate is not published).
    """
    mpl_file = folder / "LICENSE-MPL-2.0"
    list_file = folder / "public_suffix_list.dat"
    if not mpl_file.is_file() or not list_file.is_file():
        raise LicensesError(f"link-words in {folder} is missing its MPL-2.0 text or its Public Suffix List file")
    mpl = mpl_file.read_text()
    if "Mozilla Public License" not in mpl:
        raise LicensesError(f"{mpl_file} is not the Mozilla Public License text")
    raw_header = []
    for line in list_file.read_text().splitlines():
        if line.strip() and not line.startswith("//"):
            break
        raw_header.append(line[2:].strip() if line.startswith("//") else "")
    while raw_header and not raw_header[-1]:
        raw_header.pop()
    notice = "\n".join(raw_header)
    if "https://mozilla.org/MPL/2.0/" not in notice or "https://publicsuffix.org/list/public_suffix_list.dat" not in notice:
        raise LicensesError(f"{list_file} has lost its MPL notice header")
    source = crate.get("source") or ""
    repo, _, commit = source.removeprefix("git+").partition("#")
    repo = repo.split("?")[0]
    if repo.endswith(".git"):
        repo = repo[:-4]
    if not commit or not repo.startswith("https://"):
        raise LicensesError(f"link-words has an unexpected git source {source}")
    entry["licenses"].add("MPL-2.0")
    entry["texts"].update({mpl, notice})
    entry["source"] = f"{repo}/tree/{commit}"
    return entry


class Notices(HTMLParser):
    """The document with the notices of Rust's standard library: what it says, and each license text in it."""

    def __init__(self):
        super().__init__()
        self.said, self.texts = [], []
        self.tag = None

    def handle_starttag(self, tag, attributes):
        if tag in ("style", "script", "title", "pre"):
            self.tag = tag
        if tag == "pre":
            self.texts.append("")

    def handle_endtag(self, tag):
        if tag == self.tag:
            self.tag = None

    def handle_data(self, data):
        if self.tag == "pre":
            self.texts[-1] += data
        elif self.tag is None:
            self.said.append(data)


def rust_itself(root):
    """The standard library is in every Rust program, and no lock file names it."""
    version = run("rustc", "--version", cwd=root / "rust").split()[1]
    documents = Path(run("rustc", "--print", "sysroot", cwd=root / "rust").strip()) / "share/doc/rust"
    return {"name": "Rust's standard library", "version": version, "license": "Apache-2.0 AND MIT", "texts": texts_of_rust((documents / "COPYRIGHT-library.html").read_text())}


def texts_of_rust(document):
    """What the document says, and then each license text once. The document itself repeats the same few hundreds of times."""
    notices = Notices()
    notices.feed(document)
    lines = [" ".join(line.split()) for line in "".join(notices.said).splitlines()]
    said = "\n".join(line for line in lines if line)
    if "Out-of-tree dependencies" not in said or not notices.texts:
        raise LicensesError("the notices of Rust's standard library have another form than this script knows")
    return [said, *sorted(set(notices.texts))]


# ---- Android's libraries ----


def checksums(root):
    """The files of each library with their checksums, as Gradle compares them in each build."""
    space = "{https://schema.gradle.org/dependency-verification}"
    known = {}
    for component in ElementTree.parse(root / CHECKSUMS).getroot().iter(f"{space}component"):
        files = known.setdefault((component.get("group"), component.get("name"), component.get("version")), {})
        for artifact in component.iter(f"{space}artifact"):
            files[artifact.get("name")] = {sum.get("value") for sum in artifact.iter(f"{space}sha256")}
    return known


def from_repository(library, file, sums):
    group, name, version = library
    # Gradle knows some files by another name than the repository: lifecycle-runtime.aar is lifecycle-runtime-android-2.11.1.aar.
    for place in dict.fromkeys((file, f"{name}-{version}.{file.rpartition('.')[2]}")):
        for repository in REPOSITORIES:
            content = fetch(f"{repository}/{group.replace('.', '/')}/{name}/{version}/{place}")
            if content is not None:
                if sums is not None and digest(content) not in sums:
                    raise LicensesError(f"{file} isn't the one that {CHECKSUMS} names")
                return content
    raise LicensesError(f"no repository has {file}")


def licenses_of_pom(library, known, depth=0):
    """What the makers say. A library without a word of its own has what its parent says."""
    group, name, version = library
    file = f"{name}-{version}.pom"
    pom = ElementTree.fromstring(from_repository(library, file, known.get(library, {}).get(file)))
    space = pom.tag.rpartition("project")[0]
    called = [license.findtext(f"{space}name", "").strip() for license in pom.findall(f"{space}licenses/{space}license")]
    parent = pom.find(f"{space}parent")
    if not called and parent is not None and depth < 5:
        return licenses_of_pom(tuple(parent.findtext(f"{space}{part}").strip() for part in ("groupId", "artifactId", "version")), known, depth + 1)
    if not called:
        raise LicensesError(f"{':'.join(library)} doesn't say its license")
    unknown = [word for word in called if word not in CALLED]
    if unknown:
        raise LicensesError(f"{':'.join(library)} calls its license {unknown}. Read it, then add the name to CALLED")
    return {CALLED[word] for word in called}


def texts_in(archive):
    """The licenses and notices that a library brings along, also from the code inside of an Android library."""
    licenses, notices = set(), set()
    with zipfile.ZipFile(BytesIO(archive)) as packed:
        for name in packed.namelist():
            word = name.rpartition("/")[2].upper()
            if re.fullmatch(r"LICENSE(\.(TXT|MD))?", word):
                licenses.add(packed.read(name).decode("utf-8").strip())
            elif re.fullmatch(r"NOTICE(\.(TXT|MD))?", word):
                notices.add(packed.read(name).decode("utf-8").strip())
            elif name == "classes.jar":
                inside = texts_in(packed.read(name))
                licenses |= inside[0]
                notices |= inside[1]
            elif name == "third_party_licenses.json":
                notices |= of_google(json.loads(packed.read(name)), packed.read("third_party_licenses.txt"))
    return licenses, notices


def of_google(places, texts):
    """What Google's own libraries say of the open code inside of them: one long text, and where in it the license of each part stands.
    Each becomes a text of its own, because four libraries repeat nearly all of them."""
    parts = {}
    for name, place in places.items():
        parts.setdefault((place["start"], place["length"]), []).append(name)
    return {f"{', '.join(sorted(names))}:\n\n{texts[start:start + length].decode('utf-8').strip()}" for (start, length), names in parts.items()}


def android_library(root, library, known):
    names = licenses_of_pom(library, known)
    licenses, notices = set(), set()
    for file, sums in sorted(known.get(library, {}).items()):
        if file.endswith((".aar", ".jar")):
            found = texts_in(from_repository(library, file, sums))
            licenses |= found[0]
            notices |= found[1]
    name = ":".join(library[:2])
    for license in sorted(names):
        if any(WORDS[license] in " ".join(text.split()) for text in licenses):
            continue
        file = MISSING_TEXTS.get((name, license)) or TEXTS.get(license)
        if file is None:
            raise LicensesError(f"{':'.join(library)} is under {license} and brings no text of it along")
        licenses.add((root / file).read_text().strip())
    return {"name": name, "version": library[2], "license": " AND ".join(sorted(names)), "texts": [*sorted(licenses), *sorted(notices)]}


def android_libraries(root):
    known = checksums(root)
    libraries, problems = [], []
    for library in android_libraries_of((root / GRADLE_LOCK).read_text()):
        try:
            libraries += with_its_parts(root, library, known) if library[:2] in PARTS else [android_library(root, library, known)]
        except LicensesError as error:
            problems.append(str(error))
    if problems:
        raise LicensesError("\n  ".join(["these libraries need a look:", *problems]))
    return libraries


def parts_of(root, library):
    """The checksum of the package that was looked at, and an entry for the library and for each part of it."""
    file = PARTS[library[:2]]
    listed = json.loads((root / file).read_text())
    if (listed["library"], listed["version"]) != (":".join(library[:2]), library[2]):
        raise LicensesError(f"{file} says what is in {listed['library']} {listed['version']}, and the app has {library[2]}. Look at the parts again: {file.parent}/README.md")
    entries = [{"name": listed["library"], **listed}, *listed["parts"]]
    return listed["sha256"], [
        {"name": entry["name"], "version": entry["version"], "license": entry["license"], "texts": [(root / file.parent / text).read_text().strip() for text in entry["texts"]]}
        for entry in entries
    ]


def with_its_parts(root, library, known):
    sum, entries = parts_of(root, library)
    sums = set().union(*(sums for file, sums in known.get(library, {}).items() if file.endswith(".aar")))
    if sums != {sum}:
        raise LicensesError(f"{PARTS[library[:2]]} was made for another file than the one that {CHECKSUMS} names")
    return entries


# ---- Typefaces ----


def version_of_typeface(data):
    """The version that a typeface says of itself, in its table of names."""
    tables = struct.unpack_from(">H", data, 4)[0]
    for at in range(12, 12 + 16 * tables, 16):
        tag, _, offset, _ = struct.unpack_from(">4sIII", data, at)
        if tag != b"name":
            continue
        _, count, texts = struct.unpack_from(">HHH", data, offset)
        for number in range(count):
            platform_id, _, _, kind, length, start = struct.unpack_from(">HHHHHH", data, offset + 6 + 12 * number)
            if kind == 5:
                raw = data[offset + texts + start:offset + texts + start + length]
                said = re.search(r"\d+\.\d+", raw.decode("utf-16-be" if platform_id in (0, 3) else "latin-1"))
                if said:
                    return said.group()
    raise LicensesError("a typeface doesn't say its version")


def typefaces(root):
    libraries = []
    for name, file, license in TYPEFACES:
        text = (root / license).read_text().strip()
        if "SIL OPEN FONT LICENSE Version 1.1" not in text:
            raise LicensesError(f"{license} isn't the Open Font License 1.1")
        libraries.append({"name": name, "version": version_of_typeface((root / file).read_bytes()), "license": "OFL-1.1", "texts": [text]})
    name, _, license = SIGNS
    libraries.append({"name": name, "version": SIGNS_VERSION, "license": "ISC", "texts": [(root / license).read_text().strip()]})
    name, license = MARKS
    libraries.append({"name": name, "version": MARKS_VERSION, "license": "MIT", "texts": [(root / license).read_text().strip()]})
    return libraries


# ---- The page ----


def make_page(libraries):
    """Equal texts stand in it once. Many libraries share one, and each phone keeps this file."""
    libraries = [{**library, "texts": ["\n".join(text.replace("\r\n", "\n").splitlines()).strip() for text in library["texts"]]} for library in libraries]
    texts = sorted({text for library in libraries for text in library["texts"]})
    place = {text: number for number, text in enumerate(texts)}
    libraries = [{**library, "texts": sorted({place[text] for text in library["texts"]})} for library in libraries]
    libraries.sort(key=lambda library: (library["name"].lower(), library["version"]))
    return as_bytes({"libraries": libraries, "texts": texts})


def generate(root):
    allowed = allowed_licenses(root)
    (root / "target").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="licenses-", dir=root / "target") as folder:
        page = make_page([*rust_libraries(root, Path(folder).resolve(), allowed), *android_libraries(root), *typefaces(root)])
    check_page(root, page)
    return page


def tell(libraries):
    counts = {}
    for library in libraries:
        counts[library["license"]] = counts.get(library["license"], 0) + 1
    print(f"{len(libraries)} libraries and typefaces, all with a license that is allowed")
    for license, count in sorted(counts.items(), key=lambda pair: (-pair[1], pair[0])):
        print(f"  {count:>4}  {license}")


def main():
    if len(sys.argv) != 2 or sys.argv[1] not in ("pins", "check", "write"):
        print(__doc__, file=sys.stderr)
        return 2
    try:
        if sys.argv[1] == "pins":
            print(f"the page with the licenses fits the lock files: {len(check_pins(ROOT))} entries, all allowed")
            return 0
        page = generate(ROOT)
        if sys.argv[1] == "write":
            (ROOT / PAGE).parent.mkdir(parents=True, exist_ok=True)
            (ROOT / PAGE).write_bytes(page)
            (ROOT / RECORD).write_bytes(as_bytes(record_of(ROOT, page)))
        elif not (ROOT / PAGE).is_file() or (ROOT / PAGE).read_bytes() != page:
            raise LicensesError(f"{PAGE} isn't what scripts/licenses.py write makes now")
        else:
            check_pins(ROOT)
        tell(json.loads(page)["libraries"])
        return 0
    except (LicensesError, OSError, KeyError, ValueError, struct.error, zipfile.BadZipFile) as error:
        print(f"licenses: {error if isinstance(error, LicensesError) else repr(error)}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    os.environ.setdefault("RUSTUP_AUTO_INSTALL", "0")
    sys.exit(main())
