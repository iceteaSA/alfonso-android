# Recorded boards

Each file is one answer to `board.state` or one notice of `board.versions_watch`, recorded by the tests of the service that owns the call. The Fonsos, threads and
ids in them are invented there. The files are byte for byte those of the repository `prefrontal`, folder `test-vectors/`,
at the commit `33d0b7c77afe5455d72416996e06467e50ae1a9d`, under the same paths. Don't edit a file to make a test pass;
copy a newer one and change the commit here.

Only the files that the tests of this crate read are here. The folders there also have the answers to other calls, and `read.json` of `board-wait-root-v1` has the same bytes as
its `state.json`.

| File | What is on the board |
|---|---|
| `board-agent-v1/state.json` | one lane with a finished item and one in work |
| `board-versions-v3.1/state.json` | nothing, and the Fonso has a session |
| `board-versions-v3.1/state-no-session.json` | nothing, and the Fonso has no session |
| `board-wait-root-v1/state.json` | one lane with five waits: two chains, one on an item that was removed, one on an item that can't be found, one on something outside |

| File | What the notice says |
|---|---|
| `board-versions-watch-v2/full.json` | the first one: a version, and a Fonso without a board |
| `board-versions-watch-v2/changes.json` | a later one: another version |
| `board-versions-watch-v2/error-entry.json` | the first one, only about a Fonso without a board |
| `board-versions-watch-v2/refused-entry.json` | the board isn't given to whoever asks |
| `board-versions-v3.1/watch.json` | two versions with their sessions, and a Fonso without a board |
| `board-wait-root-v1/versions-watch.json` | another version, because the board of another Fonso has changed |

`board-versions-watch-v2` and `board-wait-root-v1` are from `prefrontal` commit `ed4373fd1def74a2b53b48b72f4e5d9e80fcc490`.
