# Samples of the account's service

Recorded from the real service, and copied unchanged. `tests/net/routes.rs` sends the requests to the fake service of this crate and
compares each answer, so that the fake can't drift away from the real one.

| Folder | What |
|---|---|
| `host-refusal-hint-v1.1` | from the connection service, not from the account's: why a service of a computer can't be reached, and what of that a phone is told. The last line is a computer that is being brought back from a backup |
| `push-fcm-v1` | `routes.json`: giving and taking off Google's address of an app |
| `push-route-key-mismatch-v1` | `steps.json`: a phone that has named a wrong key for alerts once, and how that is repaired |
