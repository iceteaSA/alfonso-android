# Recorded answers and seals of the vault

Unchanged copies from the repository `claustrum`, which owns the vault. There they are made by its real handlers in their own
tests, below `crates/credentials-core/tests/vectors/` and `crates/credentials-module/tests/`, where a README says what each one
is about. They were copied at its commit `b81d0ee59beb5a44ee2245bc1311f24a6b05bee2`. Those that are "not final" are newer: the
vault has recorded them and not yet released them, so they have to be compared once more with the released ones. All names, ids, keys and
values in them are invented there and public. **Never use one of the keys.**

| Folder or file | What is in it | How far it is |
|---|---|---|
| `secret-list-other-computers-v1` | `secret.list` with programs on other computers, before and after the switch to fleet permissions | recorded |
| `secret-sign-in-release-v1` | `fleet_grants` that cover signing in or only filling a login | recorded |
| `secret-approval-v1.json` | one deposit with fixed keys and fixed randomness, down to the last byte | recorded |
| `multi-host` | deposits for several addresses, lists with them, and which addresses are taken | recorded |
| `secret-basic-auth-vectors-v1` | a deposit for "Sign in with this token" | recorded |
| `secret-local-use-vectors-v1.2` | a deposit for `sudo`, and a list with programs and an SSH key | recorded |
| `key-deposit-v1` | the key of a service, with one field and with several | recorded |
| `connect-ref-bound-v1` | a connection that has a key and takes no other | recorded |
| `secret-home-v2.json` | where the secrets are | recorded |
| `secret-list-flow-v1.json` | lists with automations | recorded |
| `this-computer-only-desktop-v1.2` | lists with a secret that never leaves its computer | recorded |
| `secrets-page-fleet-v1.2` | lists of vaults that share their permissions, with `removing` | **not final** |
| `secret-key-unusable-v1` | a key that no Fonso could use, with each reason | **not final** |
| `secret-rules-port-address-v1` | ports and numbers as addresses, from the library `aft-secret-rules` | **not final** |
| `secret-rule-port-vault-v1` | keys for an address with a port and for a number: their deposits, down to the last byte, and the list | tag `secret-rule-port-vault-v1` in `claustrum`, folder `secret-rule-port-v1` |
| `connect-flow-v1.7` | what the vault says about a service, with `note` for one of them | **not final** |
| `login-provider-note-v1` | the list of all sign-ins with the same `note`. The app doesn't ask for it | **not final** |
| `sync-change-sets-v1.1-1224` | the statement before a delete on all computers (`v2_statement`) | **not final** |
| `manage-this-computer-only-v1` | keeping a secret on one computer and sharing it again, with every answer that there is. The other half of the file is the same for a key, and `phone-signins` has it | recorded, `manage-this-computer-only-v1.1` there, taken **before its tag** |
| `secret-delete-elsewhere-v1` | deleting a password that is saved on another computer, with every answer. The refusal of a computer that needs an update says its `causes` | recorded, final |
| `shown-grants-v1` | permissions that another computer reports, revocations waiting after a restart and a list whose pending revocations couldn't be read | tag `shown-grants-v1` in `claustrum`, unchanged at commit `4714b3b8bdaecd9c4ba6f935c019322f77232e48`; hashes in `SHA256SUMS` |
| `shown-grants-v1-before-0.9.0` | older phone lists that omit pending revocations when a computer goes offline or restarts | preview of `shown-grants-v1`, manifest SHA-256 prefix `f22bfa69` |
| `secret-edit-v1` | changing the websites of a saved key or the key itself, every refusal of that, the bytes that a new value is bound to, and lists while other computers wait for it. `desktop-login-value.json` is here for how a new password is laid out, which is the same for a phone | tag `secret-edit-v1` in `claustrum`, unchanged at the same commit |
| `phone-synced-change-v1.1` | whole ways of a delete with the lists before and after it, with one version, two and two different ones | recorded, commit `75fa06f2` |
| `vault-wire-contract-v1` | the `golden:` blocks of the same names in the vault's contract, `docs/wire-contract-v1.md` | recorded |
| `made-up` | **not recorded.** What the design and the owner of the vault say, for `waiting_computers` and `unusable_reason` | nowhere |

The file in `made-up` goes as soon as the vault has recorded lists with these two members.

Only the files that the tests read are here: what a phone hears, and not what the apps on the computers do. `SHA256SUMS` has
their checksums: `shasum -a 256 -c SHA256SUMS` in this folder. When the vault records new ones, copy the files anew, make the
sums anew, and change the commit here. Don't edit a file to make a test pass. `tests/behaviour/pages.txt` has what the page
makes of each list.
