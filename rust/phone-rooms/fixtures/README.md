# Recorded rooms

Unchanged copies from the repository `prefrontal`, commit `33d0b7c77afe5455d72416996e06467e50ae1a9d`, folder `test-vectors/`,
under the same paths. There they are made by the real handlers of the service. All people, rooms, ids and texts in them are
invented, and what differs in each run is a placeholder such as `<shared-room-id>`. One is made by hand, and its README in
`prefrontal` says so: `rooms-operator-hub-v1/unknown-state-fixture.json` has a word that no service sends yet.

| Folder | What is here |
|---|---|
| `desktop-operator-v1` | readings of a shared room from two computers, one number of which nobody gets; notices; lists |
| `phone-watch-v1/rooms.posts_watch` | a notice with a post, and one about an event that is too large |
| `room-repair-v1` | rooms that don't come together with their copies |
| `room-verified-words-v1`, `-v2` | posts that quote the person: an answer, a part of a message, a clarification, a form |
| `rooms-operator-hub-v1` | lists, readings and notices while the hub can't be reached, from `prefrontal` commit `ed4373fd1def74a2b53b48b72f4e5d9e80fcc490` |
| `rooms-operator-read-v1` | the marks of what was read, the lists before and after, and a post that names the person |
| `rooms-operator-v1` | readings of a channel, a meeting and an ended room; members who come; an agreement; rooms being made |

`rooms-read-shared-committed-a.json` and `-b.json` in `desktop-operator-v1` are newer than that commit: they came on 25 December 2026 from
the owner of the rooms, before their change was in `prefrontal`. New in them is `author.computer`, the computer on which a post was written.

Only the files that the tests read are here. `SHA256SUMS` has their checksums: `shasum -a 256 -c SHA256SUMS` in this folder.
The folders there also have receipts and refusals, which belong to `chat-outbox` and `phone-changes`.

`tests/behaviour/pages.txt` has what each of them shows. When the service records new ones, copy the files anew, make
`SHA256SUMS` anew and change the commit here. Don't edit a file to make a test pass.
