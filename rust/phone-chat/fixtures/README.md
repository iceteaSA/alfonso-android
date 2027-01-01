# Recorded chats

A copy, byte for byte, of samples that the service itself has made. All names and texts in them are invented. Don't edit
a file to make a test pass: copy a newer set.

| Folder | Repository | Commit | Path there |
|---|---|---|---|
| `chat-list-draft-1`, `chat-list-draft-3` | `occipital` | `09780fab473f4e31d1a152cd31715614a74115a9`, before the tag `chat-list-draft-4` | names can still change |
| `chat-list-switched-v2` | `occipital` | the tag of the same name | with `unanswered` separated from `failed` |
| `chat-list-stopped-call-v2` | `occipital` | the tag of the same name | a call that was stopped, as Model Runner gives it |
| `chat-list-voice-call-v2` | `occipital` | the tag of the same name | the finished voice call |
| `chat-list-played-draft-7` | `occipital` | `468628ae`, tagged by that name | `anthropic.json`: a turn with one call, after which the model goes on |
| `chat-list-stopped-v2` | `occipital` | `e053467a`, tagged by that name | the words that the person stopped: the model's own, and those that a Fonso says |
| `chat-list-vault-wait-v1` | `occipital` | `47508b73`, the tag of this name | `crates/occipital-app-reader/test-vectors/chat-list-vault-wait-v1` |
| `chat-list-runner-away-v1` | `occipital` | `43f3670e`, the tag of this name | `crates/occipital-app-reader/test-vectors/chat-list-runner-away-v1`: the program that runs a chat is off, while the chat is open and when it's opened |
| `chat-list-asleep-v1`, `chat-list-holds-v1`, only what is about a chat | `occipital` | `723cb597` | `crates/occipital-app-reader/test-vectors/<folder>`: why a chat doesn't go on at the moment. The rest of them is with the crate `chat-outbox` |
| `chat-list-kept-ends-v1`, only what is about a chat | `occipital` | `23d5c4c2` | `crates/occipital-app-reader/test-vectors/<folder>`: why a chat doesn't go on at the moment. The rest of them is with the crate `chat-outbox` |
| `chat-list-account-wait-v1` | `alfonso-rules` | `a3d6fd724c659b7d84ad6253384613e64de0e9f0` | `crates/alfonso-chat/fixtures/<folder>`: a queued message at an account limit, one that needs a sign-in, and delivery |
| `chat-list-restoring-v1`, only what is about a chat | `occipital` | `147eb3d8` | `crates/occipital-app-reader/test-vectors/<folder>`: why a chat doesn't go on at the moment. The rest of them is with the crate `chat-outbox` |
| `chat-list-spending-placement-v1`, only what is about a chat | `occipital` | `2cbb56f6` | `crates/occipital-app-reader/test-vectors/<folder>`: why a chat doesn't go on at the moment. The rest of them is with the crate `chat-outbox` |
| `agent-sessions-v1` | `entorhinal` | `553fdba6`, on its `main` | two of its recordings: by whom a session is run. Its `SHA256SUMS` names all of them |
| `phone-reader-exact-reads-v1` | `occipital` | `07d356e154af41a3c9af5b4113be477fa5aa0492` | `crates/occipital-app-reader/test-vectors/phone-reader-exact-reads-v1` |
| `phone-reader-tool-output-v1` | `occipital` | `02f8d80269759be1bee6713610640701146581be` | `crates/occipital-app-reader/test-vectors/phone-reader-tool-output-v1` |
| `phone-reader-tool-result-cut-v2` | `occipital` | `42a33e0c6f64e4a56bae00006ce58aff7e6ed305` | `crates/occipital-app-reader/test-vectors/phone-reader-tool-result-cut-v2` |
| `phone-chat-take-back-v1` | `occipital` | `b2745111`, the tag of this name | `crates/occipital-app-reader/test-vectors/phone-chat-take-back-v1` |
| `mc-app-read-samples-v42`, only what is about the search | `magic-context` | `b66b4a96d10b24596f679050d92b7353d813d6cb` | `crates/mc-module/testdata/mc-app-read-samples-v42` |

The recorded commands (`shells-v1`) are in `phone-shells`, and the recorded cards of the tools in `phone-display`. The tests here play them, too.

Each whole folder has the `SHA256SUMS` that its maker has written, and the copies agree with them. In `mc-app-read-samples-v42` only the
lines of the files that are here.
