# Recorded requests and answers

Every folder here is an unchanged copy, with its own README and, where it came with one, its list of checksums.

| Folder | Repository | Commit | Folder there |
|---|---|---|---|
| `agent-dnd-v1` | `prefrontal` | `d6735e8abb234815c97058490159ba0a51fb3b1e` | `test-vectors/` |
| `ask-attachments-v1` | `prefrontal` | the same | `test-vectors/` |
| `ask-dismiss-checked-v1` | `prefrontal` | the same | `test-vectors/` |
| `ask-form-v1` | `prefrontal` | the same | `test-vectors/` |
| `ask-keep-for-later-v1` | `prefrontal` | `33d0b7c77afe5455d72416996e06467e50ae1a9d` | `test-vectors/` |
| `desktop-operator-v1` | `prefrontal` | `d6735e8abb234815c97058490159ba0a51fb3b1e` | `test-vectors/` |
| `fed-app-reads-v1` | `prefrontal` | the same | `test-vectors/` |
| `notice-app-v1` | `prefrontal` | the same | `test-vectors/` |
| `push-auth-v1` | `prefrontal` | `33d0b7c77afe5455d72416996e06467e50ae1a9d` | `test-vectors/` |
| `rooms-operator-v1` | `prefrontal` | the same | `test-vectors/` |
| `runner-head-flush-v1` | `prefrontal` | `14ade0ec1313e0e1ea1044bdd6f34563c0ecef2a` | `test-vectors/` |
| `plan-change-view-v1` | `prefrontal` | the same | `test-vectors/` |
| `harness-switch-app-v1` | `prefrontal` | the same | `test-vectors/` |
| `harness-switch-app-v2` | `prefrontal` | `d6735e8abb234815c97058490159ba0a51fb3b1e` | `test-vectors/` |
| `phone-commands-v4` | `occipital` | taken **before its tag**, with the sums that its own list names | `crates/occipital-app-reader/test-vectors/` |
| `stop-answers` | none | made here after answers of Chat Views, see its README | |
| `cingulate-presence-v1` | `cingulate` | none told, Cingulate 0.15.0 | `crates/cingulate-vectors/presence-v2` |

`agent-dnd-v1`, `desktop-operator-v1` and `fed-app-reads-v1` hold only a part of the original folder.

The refusals with `causes` in `ask-keep-for-later-v1`, `rooms-operator-v1` and `harness-switch-app-v1` come
from the version of `prefrontal` after 0.1.2, before its tag. In them only the causes are new, and a few facts beside them.

`tests/behaviour/samples.rs` finds every recorded answer of an operation that this crate calls, and
`tests/behaviour/answers.rs` has one line for each. When a service records new answers, copy its folder anew and change
the commit here. The tests then name each new answer that has no line yet.

`vault-wire-contract-v1` has two blocks marked `golden:` of the vault's contract, taken out like those in
`phone-wire/fixtures`. Its README names the contract and its checksum.
