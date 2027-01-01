# Recorded samples

Calls and answers, recorded by the services that own them. The people, projects and ids in them are invented there. The folders are
byte for byte those of Voice and Media (`colliculus`) and of Routing (`striatum`),
with their own README and checksums, which are part of the contract. Don't edit a file to make a test pass; copy a newer one.

| Folder | Owner | Set | What is in it |
|---|---|---|---|
| `phone-voice-message` | Voice and Media | `789282f9556193a21fd7d59aebbf9016740990a3` | the word list, the upload, the job and its text |
| `spend-limit-v1` | Voice and Media | `spend-limit-v1.3` | what happens when limits are reached or can't be checked for a voice message, call or dictation |
| `catalog-trust-v1` | Voice and Media | `541d0723914d85c5f87e4204a63236096c9e3bce` | the same for a list of models that was withdrawn or can't be checked |
| `cause-refusals-v1` | Voice and Media | `causes-v1-pretag` | phone submit refusals before and after the addition of causes |
| `causes-v1-failures-pretag` | Voice and Media | `causes-v1-failures-pretag` | a failed voice job before and after it carries causes |
| `route-select-media-v1` | Routing | the set of that name, from the commit `1e3c0c07` | the choice of an engine |
| `route-select-media-v1.5` | Routing | the set of that name, from the same commit | the same for a message with words that the engine should know |
| `route-select-media-preferred-v1` | Routing | the set of that name | the local and online choices, with and without exclusions |
| `route-open-causes-v1-preview` | Routing | the set of that name, **made by hand there and before its tag** | pair 09: a choice of an engine that isn't ready yet, with and without `causes` |
| `local-speech-v1` | Voice and Media | `789282f9556193a21fd7d59aebbf9016740990a3` | the word list's order, failed local jobs and their results |

`SHA256SUMS` in this folder names every file.

**The language of a recording is in some of Routing's requests, and never in ours.** Those are the ones with an engine on the phone, and
this app has none.

`tests/behaviour/samples.rs` reads every file and says what comes of it, also of those that are about calls and dictation: their
failures have the same form as those of a voice message.
