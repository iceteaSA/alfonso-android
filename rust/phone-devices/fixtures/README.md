# Recorded answers of the account service about devices

Unchanged copies from the repository `callosum`, commit `7633fe72348f6151be479c1ab94a40daf26a31ba`, folder `test-vectors/`.
Each folder here has the name that it has there, where a README says what each file is about. The files were made by the real
routes of the account service, or by its published generator. All names, accounts, keys and tokens in them are invented and
published for tests; they protect nothing.

| File | What the tests take from it |
|---|---|
| `device-approval-phone/reads.json` | both lists, with a computer that replaces another one, a phone, a token and a removal |
| `device-approval-phone/routes.json` | the cards that a phone answers, and the service's answers |
| `device-approval-server/enroll-flow.json` | phones that join, from the first request to the end |
| `device-approval-pair/pair-flow.json` | a computer that joins with both of its parts |

`device-approval-server` is from `callosum` commit `34955e0be402466ffa68674ba47219492aa2766c`.

Only the files that the tests read are here. `SHA256SUMS` has their checksums, as they stand in the source:
`shasum -a 256 -c SHA256SUMS` in this folder. When the service records new ones, copy the files and their sums anew.
