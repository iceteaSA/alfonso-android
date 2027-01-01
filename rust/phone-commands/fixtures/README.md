# Recorded commands

Unchanged copies, each with its own README and checksums. `tests/behaviour/recorded.rs` reads every answer in them, and
`tests/behaviour/recorded.txt` says what the phone makes of each. An answer without a line there fails the test.

| Folder | Repository | Folder there |
|---|---|---|
| `phone-commands-v4` | `occipital`, taken **before its tag** | `crates/occipital-app-reader/test-vectors/` |
| `mc-user-commands-samples-v13` | the repository of Magic Context (`ck-mc`), the tag of the same name | made by the test that its README names |
| `mc-app-read-samples-v42` | the same | made by the same kind of test |
| `chat-commands-v1` | the repository of Agent Coordination (`prefrontal`), taken **before its tag** | made by the test that its README names |

The first one also lies in `phone-changes/fixtures`, where it stands for the change alone. Here it's the way from the chat's details
to the end of a run.

`mc-user-commands-samples-v13` holds what the service itself says to Chat Views, for commands about chats, projects, computers and more. A
phone offers only those about a chat. The two `keeper-` files are what a Fonso's tool says and never come to a phone. The tests read the previews and the ends of the others, too, because the kinds of their values,
facts and tables are the same.

`chat-commands-v1` is one file with all exchanges between Chat Views and Agent Coordination, for "Stop everything" and "Do not disturb". A
phone hears these replies through Chat Views. The tests leave out the refusals of a wrong caller, which are the ones whose `route` names a
`caller`: `refused-agent-route`, `refused-direct-app` and `refused-other-module`. Chat Views is the right caller, so they never reach a
phone. The end of `run-stop-lost-answer` and of `run-stop-turn-not-ended` is what the phone says when the repeats have brought nothing
better, and `run-stop-recovered` and `run-stop-turn-not-ended-retry` are such repeats.

Of `mc-app-read-samples-v42` only the samples of the section `summarizer` are here, and the hint of its watch. So its `SHA256SUMS` has
fewer lines than the original. The lines themselves are unchanged. The original folder has no word about where the names come from; they
are single letters.

When a service records new ones, copy its folder anew. The test then names each answer that has no line yet.
