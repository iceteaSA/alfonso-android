# Recorded limits and saved resets

Unchanged copies from the repository `insula`, commit `ed071533c9c7e2582b16529aa8bd5c6c1258121a`, folder `test-vectors/`. Usage
Limits, the service that owns the calls, has made them with its real handlers. Each folder has the name that it has there, and its
README says what each file is about. All accounts, addresses and ids in them are invented there.

| Folder | What is in it |
|---|---|
| `quota-wire-v4` | two people in one ChatGPT workspace, the same workspace as one row, and using a saved reset for one of the two |
| `quota-wire-v5` | pools that nobody measures, also with a word for their price that no reader knows |
| `quota-wire-v6` | two stored keys of one provider that doesn't say whose they are, so that neither is read. From the tag of that name |
| `quota-wire-v6-each-key` | the same with a line for each key: two of them, one that is refused, the same key on another computer, and a sign-in without a name. Not from that commit: its folder there will be `quota-wire-v6`, too |
| `quota-wire-v7` | usage and reset replies from `insula` commit `fc5999845d998255b1e83c5444a99dbed1a20bce`; the health replies aren't read here |
| `quota-phone-v3.1` | the kinds of saved resets of Claude, using one, a repeat, and three refusals |
| `saved-reset-v1` | when a computer uses saved resets by itself |

Of `saved-reset-v1` only the three answers of `usage.get` are here. The others are about a call that no phone may make.

`SHA256SUMS` has the checksums of all of them, as they stand in the source, and a test compares them. When the service records new ones,
copy the folders anew, make the sums anew and change the commit here. Don't edit a file to make a test pass.
