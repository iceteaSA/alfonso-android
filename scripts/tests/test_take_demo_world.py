#!/usr/bin/env python3
"""Whether scripts/take-demo-world.sh takes a world from a tag, a commit and a folder, and from all three only a whole one."""
import hashlib
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent.parent / "take-demo-world.sh"


class TakeDemoWorld(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name) / "android"
        self.theirs = Path(folder.name) / "ios"
        self.write(self.root / "rust/phone-demo", {"FORMAT.md": "The format.", "check/index.json": "{}", "alfonso/old.json": "{}"})
        (self.root / "scripts").mkdir()
        shutil.copy(SCRIPT, self.root / "scripts")
        self.write(self.theirs / "demo-world", {
            "README.md": "The format.", "check/index.json": "{}", "make-world.py": "print()", "alfonso/README.md": "The world.", "alfonso/index.json": "{}", "alfonso/room/01.json": "[]",
        })
        self.sums()
        self.git("init", "--quiet")
        self.commits()
        self.git("tag", "v1")

    def write(self, folder, files):
        for name, words in files.items():
            (folder / name).parent.mkdir(parents=True, exist_ok=True)
            (folder / name).write_text(words)

    def sums(self):
        world = self.theirs / "demo-world/alfonso"
        names = ["../make-world.py", "index.json", "room/01.json"]
        (world / "SHA256SUMS").write_text("".join(f"{hashlib.sha256((world / name).read_bytes()).hexdigest()}  {name}\n" for name in names))

    def git(self, *words):
        them = ["-c", "user.name=Somebody", "-c", "user.email=somebody@example.com", "-c", "commit.gpgsign=false"]
        return subprocess.run(["git", "-C", self.theirs, *them, *words], check=True, capture_output=True, text=True).stdout.strip()

    def commits(self):
        self.git("add", ".")
        self.git("commit", "--quiet", "-m", "A world")
        return self.git("rev-parse", "HEAD")

    def takes(self, what):
        run = subprocess.run([self.root / "scripts/take-demo-world.sh", what], capture_output=True, text=True, env={"PATH": "/usr/bin:/bin:/usr/local/bin", "ALFONSO_IOS_REPO": str(self.theirs)})
        return run.returncode == 0

    def ours(self):
        world = self.root / "rust/phone-demo/alfonso"
        return {str(file.relative_to(world)): file.read_text() for file in world.rglob("*") if file.is_file()}

    def is_whole(self):
        world = self.theirs / "demo-world/alfonso"
        return self.ours() == {str(file.relative_to(world)): file.read_text() for file in world.rglob("*") if file.is_file()}

    def test_a_tag_a_commit_and_a_folder_give_the_same_world(self):
        for what in ("v1", self.git("rev-parse", "HEAD"), self.git("rev-parse", "--short=10", "HEAD"), str(self.theirs)):
            shutil.rmtree(self.root / "rust/phone-demo/alfonso", ignore_errors=True)
            self.assertTrue(self.takes(what), what)
            self.assertTrue(self.is_whole(), what)

    def test_a_branch_is_no_world(self):
        self.git("branch", "next")
        self.assertFalse(self.takes("next"))
        self.assertIn("old.json", self.ours())

    def test_what_is_not_whole_is_not_taken(self):
        world = self.theirs / "demo-world"
        wrong = {
            "a file that was changed by hand": lambda: (world / "alfonso/index.json").write_text("[]"),
            "a file that nobody has listed": lambda: (world / "alfonso/more.json").write_text("{}"),
            "a file that is missing": lambda: (world / "alfonso/room/01.json").unlink(),
            "a script that wasn't run": lambda: (world / "make-world.py").write_text("print(1)"),
            "another format": lambda: (world / "README.md").write_text("The next format."),
            "another world for the check": lambda: (world / "check/index.json").write_text("[]"),
            "a link": lambda: ((world / "alfonso/index.json").unlink(), (world / "alfonso/index.json").symlink_to("../../../secret")),
        }
        (self.theirs.parent / "secret").write_text("{}")
        for what, breaks in wrong.items():
            with self.subTest(what):
                breaks()
                self.assertFalse(self.takes(str(self.theirs)), "from a folder")
                self.assertFalse(self.takes(self.commits()), "from a commit")
                self.assertIn("old.json", self.ours())
                self.git("reset", "--quiet", "--hard", "v1")


if __name__ == "__main__":
    unittest.main()
