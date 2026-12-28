# Recorded requests and answers

Unchanged copies from the repository `prefrontal`, commit `33d0b7c77afe5455d72416996e06467e50ae1a9d`, folder `test-vectors/`,
under the same paths. There they are made by the real handlers of the service. All people, rooms, ids and texts in them are
invented, and what differs in each run is a placeholder such as `<shared-room-id>`. One is made by hand, and its README in
`prefrontal` says so: `rooms-operator-hub-v1/unknown-state-fixture.json` has a word that no service sends yet.

| Folder | What is here |
|---|---|
| `rooms-operator-v1` | readings of a channel, a meeting, an ended room and one with refused changes; making a room, leaving and ending one |
| `rooms-operator-v1/invite`, `remove` | inviting and removing a Fonso, with the readings that follow |
| `rooms-operator-hub-v1` | readings while the hub can't be reached |
| `room-repair-v1` | readings of rooms that don't come together with their copies, and what a repair is answered with |

The refusals with `causes` come from the version of `prefrontal` after 0.1.2, before its tag. New in them are the causes, and in the two about
the hub the last sentence of the message.

Only the files that the tests read are here. The readings are also in `phone-rooms/fixtures`, whose crate reads them. The lists, the
watches, the posts and the dismissals are there, in `chat-outbox` and in `phone-changes`. The READMEs of the contracts stand in
`phone-changes/fixtures`.

`SHA256SUMS` has the checksums: `shasum -a 256 -c SHA256SUMS` in this folder. `tests/behaviour/pages.txt` has the page that each of
them leads to. When the service records new ones, copy the files anew, make `SHA256SUMS` anew and change the commit here. Don't edit
a file to make a test pass.
