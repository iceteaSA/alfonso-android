# Recorded answers

Answers, questions and notices that the services themselves have made in their own tests. All names, times and counts in them are
invented. The files are byte for byte those of the services, under the same folder names.

| Folder | Service | Its call |
|---|---|---|
| `mc-app-read-samples-v42`, only what is about the context | Magic Context, repository `magic-context`, `crates/mc-module/testdata/mc-app-read-samples-v42` at the commit `b66b4a96d10b24596f679050d92b7353d813d6cb` | `session_data.read` with `token_breakdown` and `summarizer`, `context.cache_why`, `context.watch` |
| `mc-app-read-waiting-v1` | Magic Context, tag `mc-app-read-waiting-v1` (`ea9c73cd45`) | `session_data.read` with `token_breakdown` and `meta`, and `context.cache_why`, of a chat that waits for its next message |
| `mc-app-read-summarizer-cause-v3` | Magic Context | `session_data.read` with `summarizer`: no available model, a changed approval, structured causes and the notice about a change |
| `mc-app-read-summarizer-spend-limit-v2` | Magic Context | `session_data.read` with `summarizer`: a spending limit was reached or couldn't be checked, and when the computer will try again |
| `usage-steps-0.2.1`, `usage-steps-cache-chain-v2`, `usage-steps-estimated-v1`, `usage-steps-service-tier-v1`, `usage-steps-turn-v1` | the Spending Tracker, `astrocyte` | `usage.steps.read` and `usage.steps.subscribe` |
| `usage-cache-steps-v1`, `usage-cache-steps-estimated-v1`, `usage-cache-steps-antigravity-v1` | the Spending Tracker | `usage.cache.steps`, and for Antigravity the feed, too |
| `usage-cache-steps-history-v1` | the Spending Tracker, the tag of the same name | `usage.cache.steps` with `before_cursor`, back to the first step |
| `usage-cache-causes-v1.1` | the Spending Tracker | `usage.cache.steps` and `usage.steps.read` |
| `usage-steps-context-v1` | the Spending Tracker, not yet tagged | `usage.steps.context` and `usage.steps.read` |

The repositories have one folder for each set of samples, with a README and a `SHA256SUMS` of its own, and all copies agree with
those. The folders of the Spending Tracker were handed over without the number of a commit.

`SHA256SUMS` here has the checksums of all files: `shasum -a 256 -c SHA256SUMS` in this folder. Don't edit a file to make a test
pass; copy a newer set. `tests/behaviour/recorded.rs` looks at every file, and `tests/behaviour/pages.txt` has the page that comes
out of each.

Not here: `usage-cache-steps-antigravity-v1/reply-cache-sessions.json`, the answer to a call that the app doesn't make, and what
each folder has beside its samples.
