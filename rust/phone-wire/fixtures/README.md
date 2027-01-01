# Recorded answers

Each file is an answer, or a few, recorded from the service that owns the call. The people, projects and ids in them are
invented by those services. The original copies came from the desktop app's folder `fixtures/`, at the desktop's
commit `142cca42be7f36299269e3da8910e7633564d8a2`, under the same paths. The desktop has
them from the repositories below. The files of the watches of questions, rooms and approvals came later, from the
desktop's commit `4a98278fdafc5e5b1cc3a62617449e3a6f2c7095`. Don't edit a file to make a test pass; copy a newer one and
change its line here. The table also gives the commits for recordings refreshed directly from their owners.

Only the files that the tests of this crate read are here.

`not-confirmed-here-0111/samples.json` contains five pairs of `fleet.status` and `agent.details` replies from the restore tests in `prefrontal` (SHA-256 `874019d115481366c64992f69af0ab5cbd97cee24c1ecffec75cc9e181efad24`). In `fleet-chat-missing`, the computer holds the Fonso but lacks its chat. There is no active session, and an earlier deletion is still listed.

| Folder | Owner | Tag | Commit | Calls |
|---|---|---|---|---|
| `agent-identity-reads-v1`, `fleet-identity.json` | entorhinal | `agent-sessions-v1.3` | `7013a92e1b5ffbd1dd4a9df50e5e114b5953a848` | `agent.fleet_identity` |
| `agent-identity-reads-v1`, `fleet-identity-hub.json` | entorhinal | `hub-samples-v1` | `63cf03302af2985810cbc10e822ddf3cc6bcae20` | `agent.fleet_identity` |
| `agent-sessions-v1` | entorhinal | `agent-sessions-v1.18` | `d81923a090525c80c98721bfb69e578ce7866221` | `agent.where_many`, `agent.where` |
| `agent-archive-v1` | entorhinal | `agent-archive-v1.3` | `bb6cab3f115844ef749189e0690635e2549e897f` | `agent.where` of an archived Fonso |
| `fleet-status-v1` | prefrontal | `fleet-status-vectors-v1.5` | `8c1e9ca1d2b945c5e558780f4ab25d6f25a1f479` | `fleet.status` |
| `fleet-status-v1`, those that have no tag | prefrontal 0.1.1 | none yet | `e4355ad1bd` | `fleet.status` with a failed turn, a waiting service, a failed start |
| `held-for-module-v1` | prefrontal | — | `5a55b13dffb674b53f4dadcf9ed8ae15ce71356c` | `fleet.status` and `agent.details` of a Fonso that waits for a permission |
| `fleet-two-call-v3` | prefrontal | `fleet-two-call-v3.2` | `f1504c96627c7226105fdb49f261cfdf26d00394` | `fleet.status` |
| `agent-dnd-v1` | prefrontal | `agent-dnd-v1.5` | `a1bce574356ccc1f3f4e1708be38a43142536784` | `fleet.status` with holds |
| `session-ended-v1` | prefrontal | `session-ended-v1.1` | `b06f517bbb9340806e00460b3b23b8586eaffac6` | one row of `fleet.status` |
| `harness-switch-app-v1` | prefrontal | `harness-switch-app-v1.4` | `2a3620846feb54fe67528ccef1f75a2c33e1d4a0` | `fleet.status`, `fleet.status_watch` |
| `fleet-status-watch` | prefrontal, `phone-watch-v1` | `fleet-status-vectors-v1.3` | `fb2ec9e522e65f26e60eb7c0a1f9fc73e9a7bd35` | `fleet.status_watch` |
| `desktop-operator-v1` | prefrontal | `desktop-operator-vectors-v1.15` | `b7865e146bfaf6a67c5c6e5bc635d5a0c71e949b` | `ask.list_pending_for_user`, `rooms.list_for_user` |
| `fed-app-reads-v1` | prefrontal | `fed-app-reads-v1.1` | `b06f517bbb9340806e00460b3b23b8586eaffac6` | `ask.list_pending_for_user`, `ask.watch_pending_for_user` |
| `ask-head-agent-v1` | prefrontal | none, the commit | `3777a6ef9ca790325fbdbd4730b58c26606a54d7` | `ask.list_pending_for_user` |
| `ask-keep-for-later-v1` | prefrontal | `ask-keep-for-later-v1` | `cf4c7f838f92cb9d81ecf4c570e6de4049e489f7` | `ask.list_pending_for_user` |
| `ask-form-v1.1` | prefrontal | `ask-form-v1.4` | `914bbce6d6072fc76e9f46957fcb2b6979377097` | `ask.list_pending_for_user`, `ask.get` |
| `ask-thread-delivered-v1` | prefrontal | `ask-thread-delivered-vectors-v1` | `38dfcdb235d3db276771fb43873567ad1823f9e1` | `ask.watch_pending_for_user` |
| `phone-watch-v1.3` | prefrontal, `phone-watch-v1` | `phone-watch-v1.11` | `021e2fc34204e3fc318dd6f15985e861ebf0e8cb` | `ask.watch_pending_for_user`, `rooms.watch_for_user` |
| `phone-watch-vectors-v1` | prefrontal, `phone-watch-v1` | — | `d6735e8abb234815c97058490159ba0a51fb3b1e` | `ask.watch_pending_for_user` |
| `rooms-operator-hub-v1` | prefrontal | — | `ed4373fd1def74a2b53b48b72f4e5d9e80fcc490` | `rooms.list_for_user`, `rooms.watch_for_user` |
| `rooms-operator-read-v1` | prefrontal | `rooms-operator-read-v1` | `564e106845b96759be63e003ab0cb3aa046a415d` | one row of `rooms.list_for_user` |
| `shared-rooms-replies-v1/rooms-operator-v1` | prefrontal | — | `53d8cf361025d63fd1a8a595a3722f27b631189b` | `rooms.list_for_user`, `rooms.watch_for_user` |
| `shared-rooms-replies-v1/room-repair-v1` | prefrontal | none | `4f897d7620ac434483b5cd7c8858ec9f2dda92f3` | `rooms.list_for_user` |
| `consent-phone-v1` | cingulate | — | `0826b5338e42d8f4ce5be159817acaa5f5208a0e` | `consent.list_pending` |
| `basal-flow-install-cards-v1.10` | basal | `basal-flow-install-cards-v1.10` | `b6bad26b098c72537fa9af06d2e9c49e598b66ab` | what Automations files, with the author of an automation |
| `basal-flow-install-cards-v1.13` | basal | `basal-flow-install-cards-v1.13` | `85a8c02321b4c69cfe156a81c9b6002022bcd1a1` | what Automations files for one that came with its Fonso from another computer: the author without a scope |
| `consent-watch-pending-v1` | cingulate | `consent-plain-names-v1` | `4647a01bad585dbe5b04955dd2308223466bc2c5` | `consent.watch_pending` |
| `flow-decision-phone-v1` | cingulate | `consent-plain-names-v1` | `4647a01bad585dbe5b04955dd2308223466bc2c5` | `consent.list_pending` |
| `session-cards-v1` | cingulate | — | `a19a6f359b6bf63bcc56ba73c93c93ac775e7fa6` | `consent.list_pending`, `consent.watch_pending` |
| `cingulate-presence-v1` | cingulate, `presence-v2` | none told, Cingulate 0.15.0 | see its `SHA256SUMS` | `presence.report` |
| `android-approval-key-v1` | callosum | the folder's name | see its `SHA256SUMS` | `callosum.consent_key_status`, `callosum.consent_key_register` |
| `android-proof-v1.1` | callosum | `android-proof-vectors-v1.1` | `7c9d10f716717bffd964b4e40bd498e4d44b3dd6` | `callosum.own_proof_read` |
| `android-proof-v1.2` | callosum | none yet, recorded as `android-proof-v1.2-pretag` | see its `SHA256SUMS` | `callosum.own_proof_read` with `vault_held` |
| `restore-status-v1` | Connected Devices | none | see its `SHA256SUMS` | paired-phone restore reads, ticks and catalog |
| `restore-run-v1` | CortexKit service (`subconscious`) | none | `1873219f3e96731a524d5b4258d8f1ee584891e0` | undoing status and a watch's snapshots |
| `restore-run-v1-before-0.25.56` | CortexKit service (`subconscious`) | none | earlier Android copy | undoing status that still carries a cause on the run |
| `push-auth-v1` | prefrontal | none yet | `33d0b7c77afe5455d72416996e06467e50ae1a9d` | `push.sender_keys`, `push.sender_key_ack` |
| `push-sender-keys-v2` | prefrontal | none yet, recorded as `push-sender-keys-v2-pretag` | see its `SHA256SUMS` | `push.sender_keys` with `ack_members`, `push.sender_key_ack` with the phone's own key |
| `push-sender-keys-v3` | prefrontal | `push-sender-keys-v3-pretag` of 25 December 2026, tagged under that name without `-pretag` | see its `SHA256SUMS` | `push.sender_keys` and `push.sender_key_ack` of a computer whose vault has secrets for this phone |
| `push-secret-v1` | claustrum | `push-secret-v1` | see its `SHA256SUMS` | `push.secrets_read`, and what each secret is |
| `vault-wire-contract-v1` | claustrum | none | see below | `secret.phone_keys_register`, the answers of `secret.approve`, refusals of both |
| `phone-attachments-v3` | occipital | the folder's name | `520e8488a7c58da13e4c6d9104d732695cc9e0df` | `attachments` in `session.details` |
| `page-bundle-v1` | prefrontal | none | `d6735e8abb234815c97058490159ba0a51fb3b1e` | `page.bundle` for a file of a chat, and the manifests |
| `page-bundle-ask-v1.1` | prefrontal | none | `d6735e8abb234815c97058490159ba0a51fb3b1e` | `page.bundle` for a document of a question |

`push-auth-v1` has the `SHA256SUMS` of its owner, which also names files that no test here reads. The whole folder is in
`phone-alerts`.

`cingulate-presence-v1` has the `SHA256SUMS` of its owner, too. The whole folder is in `phone-changes`.

`vault-wire-contract-v1` has the blocks marked `golden:` of the vault's own contract, `docs/wire-contract-v1.md`, each under
the name that stands in its mark. The contract had the SHA-256
`5fa8357ab947be18c3d6a8cdcf7bc9008a014f0f4f064afbf509e9cbd0a57d8c` when they were taken out. The vault's own tests hold these
blocks, so they count as recorded.

The six folders about uploads are whole, and a test reads every file in them. Their owner also has older versions of four of
them, which differ in two fields: `placement_checks_folder` and the `expires_at` of a finished upload.

The two folders about pages are whole, with the `SHA256SUMS` of their owner, and a test reads every file in them. What
differs between two recordings stands in them as a mark, for example `<bundle>`. The tests put an id in its place.
