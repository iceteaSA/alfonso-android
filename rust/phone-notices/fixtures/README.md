# Recorded notices

What Agent Coordination, the service `prefrontal`, answers to a phone about its notices. The service has made these files with its real
handlers, and all names and texts in them are invented there. Don't edit a file to make a test pass: copy a newer set.

| Folder | Repository | Commit | Path there |
|---|---|---|---|
| `notice-app-v1` | `prefrontal` | `47485f534cf817437a47a3aecf244e520b714914` | `test-vectors/notice-app-v1` |
| `say-notice-app-v1` | `prefrontal` | `47485f534cf817437a47a3aecf244e520b714914` | `test-vectors/say-notice-app-v1` |
| `notice-words-v1` | Agent Coordination (`prefrontal`) | After 0.1.2, before the next tag | `test-vectors/notice-words-v1` |

The commit is the one that has changed both folders last, so whoever wants to know what is new there compares with it. Their `README.md` files are the contract, and the copies agree with the
`SHA256SUMS` beside them: `shasum -a 256 -c SHA256SUMS` in each folder.

`tests/behaviour/pages.txt` has what the page makes of each recorded answer. `notice-fleet-watch.json` is about the list of Fonsos, which
says how many notices are unread, and has no page here.
