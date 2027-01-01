# Recorded answers

Each Entorhinal recording has a request and what the service (Fonsos and Projects) has answered, recorded by its own tests. The
computers, Fonsos and projects in each recording are fictional. Those files are byte for byte those of the repository `entorhinal`, folder
`test-vectors/`, at the commit `37064a1fc4caf68e05a6f5dc4494b0d84ab403a5` where the table names no other. The README of each folder is a part
of the contract, with `docs/agent-move-contract.md` and `docs/module-surface.md` there.

| Folder | What it's for here |
|---|---|
| `agent-move-v1` | a move from the first step to each of its ends: the refusals, the steps, the losses, what gets stuck, a stop, and the ends because the other computer has messages of its own or lacks something. Also a phone's own calls, the list of the computers, and a project or workspace without a folder. It's the whole folder at the tag `agent-move-v1.6` (commit `88b3651f`), plus the cause-bearing and truncated participant stops recorded for `agent-move-v1.7` |
| `paired-app-actions-v1` | the same calls of a paired app. Its other files are about calls that this crate doesn't make |
| `participant-causes-v1` | the Agent Coordination reply whose cause appears in the recorded `import-participant-failed-causes.json` move |

`SHA256SUMS` has the checksums of all of them: `shasum -a 256 -c SHA256SUMS` in this folder. The lists that came with the folders were
compared before they were put together here.

Don't edit a file to make a test pass; copy a newer one, and change the commit here and `SHA256SUMS`. `tests/behaviour/recorded.rs`
reads every file, and `tests/behaviour/pages.txt` has what the page makes of each.
