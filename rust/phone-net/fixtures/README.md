# Samples of the account's service

Recorded from the real service, and copied unchanged. `tests/net/routes.rs` sends the requests to the fake service of this crate and
compares each answer, so that the fake can't drift away from the real one.

| Folder | What |
|---|---|
| `add-computer-v1` | `whole-way.json`: a whole addition, from the code to its end. `notices.json`: the signed frames and the alerts of an addition on another device. `adding::tests` and `phone-alerts` read them. |
| `computer-approval-v1` | from the connection service of a computer: whether it takes this phone’s approval of a new computer, and what it answers to one. `adding::driver` reads each answer. |
| `device-report-v1` | Recorded replies to selected text from a chat. `content_reporting::tests` replays the replies over loopback, not the invalid requests. |
| `host-refusal-hint-v1.1` | from the connection service, not from the account's: why a service of a computer can't be reached, and what of that a phone is told. The last line is a computer that is being brought back from a backup |
| `push-fcm-v1` | `routes.json`: giving and taking off Google's address of an app |
| `push-route-key-mismatch-v1` | `steps.json`: a phone that has named a wrong key for alerts once, and how that is repaired |
