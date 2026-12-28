# Recorded hires, proposals and places

Unchanged copies. All people, ids, folders and texts in them are invented. Don't edit a file to make a test pass: copy a newer
one, and change the commit here.

| Folder | Files here | Repository | Folder there |
|---|---|---|---|
| `agent-persona-v1` | 7 | `prefrontal` 0.1.1, commit `e4355ad1bd`, not under a tag yet: the lists of personas | `test-vectors/` |
| `hire-app-v1` | 1 | `prefrontal` after 0.1.2, before its tag: refusals say their `causes`, in the result beside the code | `test-vectors/` |
| `hire-persona-v1` | 2 | `prefrontal`, taken before the commit with the titles was on its main branch, on 24 December 2026 | `test-vectors/` |
| `project-computers-v1` | 7 | `entorhinal`; the commit wasn't written down with the copy | `test-vectors/` |

Each folder has the README of its service, which is a part of the contract, and the service's own list of checksums. To check
them, run in a folder:

    shasum -a 256 -c SHA256SUMS

`hire-persona-v1/private-dependency.json` isn't on the service's list. Its checksum, taken when it was copied:

    a04dfb00c3fc6780a8fb44c46f5ac2940424cb0b1b10ac9f3ebf80711855dc2d  private-dependency.json
