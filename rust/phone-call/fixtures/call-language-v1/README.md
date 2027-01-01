# The language of a call

Voice and Media 0.2.18, commit edf94d86, media contract 0.3.14 (group `realtime_languages`).

- `gemini_live-token_languages_ok.json` and `openai_live-token_languages_ok.json`: `realtime.token` with `languages`, and the answer. The answer has no new member.
- `catalog-provides.json`: what the daemon's catalog lists under `capabilities.provides` for the module `colliculus` from 0.2.18 on. The new entry is `realtime-languages/v1`.

Send `languages` only when `realtime-languages/v1` is listed. Voice and Media 0.2.17 and older refuse a request with the member. Send one tag without a region: the language chosen for Alfonso, otherwise the phone's first language.

The two exchanges are also in `samples/phone-gemini-live-v1` and `samples/phone-gpt-live-v1` of cortexkit/colliculus.
