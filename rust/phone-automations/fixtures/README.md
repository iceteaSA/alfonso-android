# Recorded automations

What Automations, the service `basal`, answers to a phone. On the wire an automation is a flow.

| Folder | Where it's from | What is in it |
|---|---|---|
| `flows-phone-v1` | recorded: `test-vectors/flows-phone-v1` of the repository `basal` | lists, details, templates, refusals, an uninstall, and the watch as it was before it could send changes |
| `flows-phone-v1.13` | recorded: the same folder there at commit `7747ddf7ad17917db6052df8b5cbdd1b50f32425` | the same with `allowed_actions` in each row, and answers to pausing and resuming |
| `flows-phone-v1-key-wait-pretag` | recorded: the folder of the same name there, at the tag `flows-phone-v1.13` | installs and updates that wait for access to a key, and what becomes of them |
| `flows-phone-v1-connect-needed-pretag` | recorded: the folder of the same name there, at the tag `flows-phone-v1.13` | the keys that somebody has to add for them |
| `flows-phone-v1-moved` | recorded: the folder of the same name there, at the tag `flows-phone-v1.14` | automations that came with their Fonso from another computer, and one whose time is up |
| `flows-phone-v1-instance-titles-pretag` | recorded: given out by the service on 26 December 2026, before its tag | a reminder is called by the first words of its note, and a watch by what it watches |
| `flows-overview-watch-v2` | recorded: the folder of the same name there, at the tag of the same name | three frames of one watch with `changes`, a page of `only_removed`, and refusals |
| `flows-causes-v1-pretag4` | recorded by Automations before release | service explanations and their earlier replies, including pauses after a computer replacement or a Fonso move and one-time automations ended by undoing a restore |
| `flows-phone-v1.15-pretag` | `templates.json` from the Automations preview (manifest SHA-256 prefix `326700e8`) | three templates with a choice, an integer, a timestamp and a duration |
| `restore-resume-v1-pretag` | recorded by Automations before release (manifest SHA-256 prefix `558379e3`) | ten paused automations with their details, a repeated approval request and an ordinary Resume |
| `restore-rows-v1-pretag` | recorded by Automations before release (manifest SHA-256 prefix `04634e29`) | the list and the details of an automation that waits for the review after a restore |
| `made-up` | **made up here** after the description in the README of `flows-overview-watch-v2` | a `hint`, with the list that is read after it |

The recorded ones are unchanged copies. The service has made them with its real handlers, and all names and ids in them are
invented there. When the service records a `hint`, copy it here and delete `made-up`.

`flows-phone-v1` stays beside the newer one: its rows have no `allowed_actions`, as those of a computer that wasn't updated.

`SHA256SUMS` in each folder has the checksums: `shasum -a 256 -c SHA256SUMS`. The recorded sums are those of the source. Don't
edit a file to make a test pass. `tests/behaviour/pages.txt` has what the pages make of each of them.
