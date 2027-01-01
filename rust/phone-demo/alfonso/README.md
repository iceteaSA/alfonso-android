# The demo's computer

This folder is an invented computer. The apps for the iPhone and for Android play it when somebody wants to look around and has no computer of his own: "studio" with three Fonsos (Juniper, Cedar and Maple), one room, a question to answer and an email to allow. Nobody in it is real, and nothing that happens in it leaves the phone.

Each file is what a computer would answer, or tell on its own. `index.json` says when. `../README.md` describes the format.

## Changing something

**Don't change a file here by hand.** `../make-world.py` writes the whole folder, except for this page. All the words stand at its top.

1. Change the words in `demo-world/make-world.py`.
2. Run `demo-world/make-world.py`. It needs Python 3.9 and nothing else.
3. Commit the script and the folder together.

The same script always writes the same bytes. `SHA256SUMS` has the digest of each file and of the script, and `DemoWorldTests` compares them, so a script that was changed and not run is noticed.

What a text must not have: real people, brand names, addresses outside of `example.com`, file paths, commands, and dates in words, because the demo always happens today.

## What looks like a mistake and isn't

**`asOf` and `after` are 0 in every chat.** A chat is read by a rule that all apps share. It takes a notice only if the `after` of this notice is the `asOf` of the one before, and nothing in a world's file can name the number before. So both stay 0. The versions of the messages count instead: `"rev": "@count"` goes up with everything that happens, and the higher version wins.

**The list `0-numbers` belongs to no chat.** Each message that is added gets its place from the number of its id (`"place": "@id"`), and places are compared letter by letter. `demo-99` would stand behind `demo-100`. This list uses up the first hundred numbers, so all later ones have three digits. Lists are filled in the order of their names, and the zero makes it the first.

**A reply that is still growing stands at the place `z`,** which is below every message. When it's finished, it's added to the list and gets its place there. Its id stays the same, so nothing moves on the screen. A step that is still running stands at `y`, above the growing words.

**A chat begins with two notices.** The first has the list. The second has what changes and so can't stand in a list: whether the Fonso works, and the step that is running.

**Cedar's work begins with the first call of `agent.fleet_identity`** and not with a step of the index. Only what follows a call can add to a list, and every app needs the Fonsos' names when it opens. Their state is no good beginning: an app that only watches `fleet.status_watch` never calls `fleet.status`.

**The watch of the Fonsos begins with one notice for each Fonso.** Each of them can be in several states at the same time, such as working, quiet and waiting for an answer. One file for all three would need a file for each combination.
