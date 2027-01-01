# Recorded answers

Each file has a request and what the service that owns the call has answered, recorded by its own tests. The Fonsos, texts and
ids in them are invented there. The files are byte for byte those of the repository `prefrontal`, folder `test-vectors/`, under the
same paths, at the commit `14ade0ec1313e0e1ea1044bdd6f34563c0ecef2a`. `agent-details-v1` is from the commit
`33d0b7c77afe5455d72416996e06467e50ae1a9d` and those four files have not changed. `agent-details-v2`, `agent-dnd-v1`
and `harness-switch-app-v2` are from commit `d6735e8abb234815c97058490159ba0a51fb3b1e`.

The refusals with `causes` in `harness-switch-app-v1` come from the version of `prefrontal` after 0.1.2, before its tag. Only the
causes are new in them, and a few facts beside them.

| Folder | What it's for here |
|---|---|
| `agent-details-v1` | with whom a Fonso works: four files of that folder |
| `agent-details-v2`, `agent-details-runner-harness-v1` | the harness and the model in the details |
| `agent-dnd-v1` | "Do not disturb" and "Sleep" in the list of Fonsos, and the taps |
| `plan-change-view-v1`, `runner-head-flush-v1` | the plan that waits, and applying it |
| `harness-switch-targets-v1`, `-v2` | where a Fonso can move to |
| `harness-switch-app-v1`, `-v2` | a move, its start, its stop and its watch; `-v2` includes a move stopped by a spending limit |

`SHA256SUMS` has the checksums of all of them: `shasum -a 256 -c SHA256SUMS` in this folder. The lists that came with the folders
were compared before they were put together here.

Not here: `catalog-entry-roles.json` of the folder `agent-details-runner-harness-v1`, which is no answer to a call of this page.

Don't edit a file to make a test pass; copy a newer one, and change the commit here and `SHA256SUMS`.
`tests/behaviour/recorded.rs` reads every file, and `tests/behaviour/pages.txt` has what the page makes of each.
