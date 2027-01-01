# Recorded questions, answers and refusals

Unchanged copies from the repository `prefrontal`, commit `33d0b7c77afe5455d72416996e06467e50ae1a9d`, folder
`test-vectors/`. There they are made by the real handlers of the service. All people, ids and texts in them are invented,
and what differs in each run is a placeholder such as `<ask>`.

`ask-form-v1`, `ask-attachments-v1`, `ask-closed-v1`, `ask-dismiss-checked-v1` and `phone-watch-v1` are from
`prefrontal` commit `d6735e8abb234815c97058490159ba0a51fb3b1e`.

`ask-attachments-v1` includes pictures with a width and a height. `phone-watch-v1` has the recorded question whose
document was replaced twice. `ask-recipient-v1` are questions of a
hired Fonso that went to its head (`ask-recipient-v1-pretag`, 26 December 2026, not under a tag yet).

The two `ask-keep-for-later-v1` refusals with `causes`, `refused-not-open.json` and `refused-not-user.json`, come from the
version after 0.1.2, before its tag. Only the causes are new in them.

The service that answers `ask.get` and `ask.reopen` publishes these exchanges in the Agent Coordination
tag `ask-open-again-v1.1`. The copy here includes its original README and checksums.

| Folder | Files here |
|---|---|
| `ask-attachments-v1` | 17 |
| `ask-closed-v1` | 8 |
| `ask-dismiss-checked-v1` | 10 |
| `ask-form-v1` | 7 |
| `ask-head-agent-v1` | 2 |
| `ask-keep-for-later-v1` | 7 |
| `ask-open-again-v1.1` | 23 |
| `ask-recipient-v1` | 5 |
| `ask-thread-delivered-v1` | 3 |
| `phone-watch-v1` | 1 |

`SHA256SUMS` in each folder is the service's own list. It also names three files that aren't here, because no phone ever
gets them in this form: `ask-form-v1/push.json`, and `runner-notice-text.json` and `runner-send-content.json` of
`ask-attachments-v1`. That of `phone-watch-v1` names everything that the service has recorded of its watches, and other crates
have what they need of it. To check the others, run in a folder:

    shasum -a 256 --ignore-missing -c SHA256SUMS

Each folder has a README of its own in `prefrontal` that says how its files were made. Don't edit a file to make a test
pass: copy a newer one, and change the commit here.
