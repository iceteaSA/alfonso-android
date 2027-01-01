# A small world to play

Three computers with twenty Fonsos, for apps that are to be looked at or tested without a computer. All of it is invented. It's data and not code, so that the apps for Android, for the iPhone and for the desktop can show the same: each has a small player of its own.

`index.json` names everything else. Every other file is the body of one reply or one notice, exactly as it comes over the wire, as JSON. So a player hands the bytes to the app's own reader, and the reader is tried as well.

`../FORMAT.md` describes the format, which is number 3. Two things are special here:

- **The mark** is `alfonso-demo-world: never in a release`. No app for people may have it, and `scripts/check-app.py` looks for it. The world of the demo that people see has another one.
- **The clock** is its own, so nothing in the files is moved. The app gets this time instead of the phone's, and "3 minutes ago" is the same on every phone and in every year.

## What is in it

- **The pictures of the Fonsos** are replies, too. `agent.fleet_identity` names the type, the version and the fingerprint of each, and `agent.avatar_read` has what they are drawn from, for all Fonsos that live at that computer. The fingerprints are real, so an app can check them. All seven types that a person can pick are there.
- **The harbour light** can be asked back, and all questions but the one about the flood can be kept for later. For the others the service isn't ready, and neither is it for the post in the room, which so never arrives. An app has to be able to show that, too.
- **When a computer is back,** `opens` has what its watches say then. That's why a step that happens while it's silent has no `notices`.

## Removing a lost computer

It isn't in this folder either, because the answers belong to the moment. Android's player has it, and only in an app with the test world. **Set up the approvals first,** as a real account wants it, too. Then each of the three computers can be removed, and two more entries of the account show the rest:

- **The attic** goes with its Fonsos, and the vault of a computer that stays names four keys to change.
- **A second "Attic"** is the entry of an app on that computer. It stays, and stands below "Other connections".
- **"Old laptop"** isn't paired. The first answer about it gets lost, and "Try again" brings it.

## Four ways to run it

| Way | What happens |
|---|---|
| still | Everything up to `still_at` has happened, the clock stands still, and nothing follows. For pictures. |
| story | Each step at its moment. For tests, and for looking at. |
| by chance, with a number | The steps of each computer keep their order, but their pauses are between a quarter and twice as long, and now and then a computer can't be reached for up to 40 seconds. The same number gives the same run in one player; two players needn't agree. |
| empty | The story, for a phone without an account and without a computer. How somebody signs in and pairs isn't in this folder, because the answers of the account's service belong to the moment. A player may let in any address with any code, and pair the next computer with each text that is scanned. |

## The story

| Second | What happens |
|---|---|
| 0 | Six Fonsos work, three questions wait: one for free words, one with options, and a form with a field of each kind. A post in the room "Kitchen table" hasn't arrived. |
| 4, 8 | Quill begins to work. Moss gets on. |
| 12 | Ember asks something and stands still. A step on its board waits for the answer. |
| 18 | Rook has finished. |
| 22 | The attic falls silent. |
| 28 | An approval arrives at the studio, for Clover. A yes needs a check that it's really the person. |
| 36 | The attic is back, and has gone on meanwhile. |
| 45 | The moment of a still picture. |
| 55 | Somebody has answered Ember at the computer. |
| 65 | The approval is gone. |
| 72 to 84 | The attic restarts. |
| 90 | Quill has finished. From here on, nothing happens. |

## Changing it

`make-world.py` beside this folder writes all files but this one. It holds each fact once, where the replies hold it several times. A test in `phone-demo` makes sure that the files agree with each other: at each moment, an app that has listened from the start shows the same as one that opens just then.
