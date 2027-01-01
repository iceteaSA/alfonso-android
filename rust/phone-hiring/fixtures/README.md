# Recorded hires, proposals and places

Unchanged copies. All people, ids, folders and texts in them are invented. Don't edit a file to make a test pass: copy a newer
one, and change the commit here.

| Folder | Files here | Repository | Folder there |
|---|---|---|---|
| `agent-persona-v1` | 7 | `prefrontal` commit `d6735e8abb234815c97058490159ba0a51fb3b1e`: the unchanged lists of personas | `test-vectors/` |
| `hire-app-v1` | 1 | same commit: refusals say their `causes`, in the result beside the code | `test-vectors/` |
| `hire-persona-v1` | 2 | same commit: the answers to hiring questions and the private dependency example | `test-vectors/` |
| `project-computers-v1` | 7 | `entorhinal`; the commit wasn't written down with the copy | `test-vectors/` |
| `projects-place-v1` | 1 | `entorhinal`, phone project and workspace creation | `test-vectors/` |

Each folder has the README of its service, which is a part of the contract, and the service's own list of checksums. To check
them, run in a folder:

    shasum -a 256 -c SHA256SUMS

`agent-persona-v1` keeps only the choices that the hiring tests read and their checksums.

`hire-persona-v1/private-dependency.json` isn't on the service's list. Its checksum, taken when it was copied:

    a04dfb00c3fc6780a8fb44c46f5ac2940424cb0b1b10ac9f3ebf80711855dc2d  private-dependency.json
