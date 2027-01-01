# Recorded exchanges about calls

Unchanged copies, except for `made-up`, which nobody has recorded: see the README there. Each other folder has the name that it has at its source. For `spend-limit-v1.3`, only the call exchanges and their checksums are copied. The files
were made by the real programs with invented callers, Fonsos, models and keys; the network addresses in them are reserved for
documentation.

| Folder | From | What it's about |
|---|---|---|
| `phone-gpt-live-v1` | `colliculus`, `samples/phone-gpt-live-v1` at `b5170ccb3d91e64da75074b087526941b276c376` | the token, the watch and the end of a call of the kind `openai_live` |
| `phone-gemini-live-v1` | `colliculus`, `samples/phone-gemini-live-v1` at `541d0723914d85c5f87e4204a63236096c9e3bce` | the token, the beginning, the voice's questions, the reports, the watch and the end of a call of the kind `gemini_live`, with both of Google's models |
| `call-language-v1` | Voice and Media 0.2.18 at `edf94d86`, media contract 0.3.14; original checksums in `call-language-v1/SHA256SUMS` | the catalog word and token requests with one language for both kinds of voices |
| `head-reader-v3` | `prefrontal`, `test-vectors/head-reader-v3` | the permission for a call, its renewal and its end |
| `spend-limit-v1.3` | `colliculus`, `samples/spend-limit-v1.3` at `789282f9556193a21fd7d59aebbf9016740990a3` | paid calls when a spending limit is reached or can't be checked |
| `causes-v1-failures-pretag` | `colliculus`, `causes-v1-failures-pretag` | a call with each provider ends before and after the service adds causes |

`SHA256SUMS` in each of these folders has the checksums as they stand at the source, and a test compares them. When the owners record new
ones, copy the whole folder anew.
