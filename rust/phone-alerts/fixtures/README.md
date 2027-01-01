# Sealed alerts

What the computers seal and what arrives on a phone, as the two services that own it have recorded it. The people,
projects, ids and keys in it are invented or made for tests. The files are byte for byte those of the services. Each
folder has a `SHA256SUMS`, and a test of this crate checks every file that it lists. Prefrontal's `generate.py` isn't
here. Don't edit a file to make a test pass; copy a newer set and change its line here.

| Folder | Owner | Tag | What the tests take from it |
|---|---|---|---|
| `push-plaintext-v1` | prefrontal | none yet | the sealed texts of questions, approvals, reviews and rooms |
| `user-notice-push-v1` | prefrontal | commit `4932b9ae166cfa287625c9f1906719f7a6fd8648` | notices and their hourly summary |
| `notice-words-v1` | Agent Coordination (`prefrontal`) | commit `d6735e8abb234815c97058490159ba0a51fb3b1e` | notices with and without phrases in the sealed text; `push.json` is unchanged at this commit and is the only file read here |
| `agent-message-push-v1` | prefrontal | commit `4932b9ae166cfa287625c9f1906719f7a6fd8648` | messages of a Fonso |
| `push-confirmation-waiting-v1` | prefrontal | none yet | "Verify it's you", and its end |
| `elicitation-push-scope-v1` | prefrontal | none yet | the id of an approval that is different for each computer |
| `push-auth-v1` | prefrontal | none yet | the envelopes, the test keys, and the answers of `push.sender_keys` |
| `push-seal-v3` | `commons`, `test-vectors/` | `push-seal-v3`, commit `260ca168caea30dab40578c5e002dce05ab8092c` | the envelopes with a secret, and those that mustn't open. Only the file for version 3 is here, so its `SHA256SUMS` was made here, too |
| `push-secret-v1` | claustrum | `push-secret-v1` | the secrets that a vault names, each with its id |
| `push-fcm-v1.1` | callosum | `push-fcm-vectors-v1.1`, expected | whole messages, and what is on the screen after each one |

The six folders of prefrontal came on 23 December 2026, together with its contract `docs/contracts/phone-notifications.md`.
`card-quiet-delivery` followed on 24 December.
A public tag for them is to follow. Until then these are the digests of their lists:

| List | SHA-256 |
|---|---|
| `agent-message-push-v1/SHA256SUMS` | `7299a78e93dfd25ecf9d8b822823662af8606d7ad83af0f7e54a31199cf77c30` |
| `elicitation-push-scope-v1/SHA256SUMS` | `0faf278660b33ae5c1fe5b455059590943c77c1963b8e059d89d027eaddce86e` |
| `notice-words-v1/SHA256SUMS` | `fac15fb4f8f935b8aeee0a90afbbbe7ca0a0330da37310b60c8a23ac6926c213` |
| `push-auth-v1/SHA256SUMS` | `02a820b00adbc2d0ec66f220eb5552f78e7bc2ba709acd423e52b9b93ea9c49c` |
| `push-confirmation-waiting-v1/SHA256SUMS` | `498fbb74ed528b320f32e376b98140762ceaf3f4ef2d1acf6bf19f5d311681b5` |
| `push-fcm-v1.1/SHA256SUMS` | `f0985872542dc7f4a7f9d6823dfa51468f56e08df8fafd0febda78799b15f425` |
| `push-plaintext-v1/SHA256SUMS` | `a078f07796181f1528ccafb2131763ec0a7fa0bedf930883989ab4cdcf853e39` |
| `push-seal-v3/SHA256SUMS` | `514c30a5961534daa9b7a8f2babb5a6b2ff14e695a0453ec0042d3727e52a74e` |
| `push-secret-v1/SHA256SUMS` | `33d06d9ac61bc61044394163b6ffa8efd732ede6bc402f2ff8c86648ef249305` |
| `user-notice-push-v1/SHA256SUMS` | `147af4f74d2309f8126ed97a783dbd554770c2437c5ba5db5c63ec7c6a2016cd` |
