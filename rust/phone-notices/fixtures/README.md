# Recorded notices

What Agent Coordination, the service `prefrontal`, answers to a phone about its notices. The service has made these files with its real
handlers, and all names and texts in them are invented there. Don't edit a file to make a test pass: copy a newer set.

| Folder | Repository | Commit | Path there |
|---|---|---|---|
| `notice-app-v1` | `prefrontal` | `47485f534cf817437a47a3aecf244e520b714914` | `test-vectors/notice-app-v1` |
| `notice-app-v1-read-through` | `prefrontal` | `d6735e8abb234815c97058490159ba0a51fb3b1e`, unchanged since 0.1.15 | `test-vectors/notice-app-v1` |
| `say-notice-app-v1` | `prefrontal` | `d6735e8abb234815c97058490159ba0a51fb3b1e` | `test-vectors/say-notice-app-v1` |
| `notice-words-v1` | Agent Coordination (`prefrontal`) | `d6735e8abb234815c97058490159ba0a51fb3b1e` | `test-vectors/notice-words-v1` |

The owner's `README.md` files describe the recordings. The copies agree with the `SHA256SUMS` beside them: `shasum -a 256 -c SHA256SUMS`
in each folder. Of `notice-words-v1`, this crate takes `app.json`; `phone-alerts` takes `push.json` from the same commit.

Two versions of `notice-app-v1` are here, because computers of both are about: `notice-app-v1` is what an older one says.
`notice-app-v1-read-through` has the answers to `{"throughMs": …}` as well. `phone-changes` reads those, too.

`tests/behaviour/pages.txt` has what the page makes of each recorded answer. `notice-fleet-watch.json` is about the list of Fonsos, which
says how many notices are unread, and has no page here.
