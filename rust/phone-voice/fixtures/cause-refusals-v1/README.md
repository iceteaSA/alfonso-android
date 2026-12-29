# Causes on a refused voice job

The recorded phone `media.submit` refusals are unchanged copies from
Colliculus's `causes-v1-pretag`. The checksums list only the copied exchanges.

There are no recordings yet for `key_refused`, `key_not_for_this`,
`keys_unreadable`, or forwarded storage causes such as `disk_full`. The voice
tests use the recorded refusal envelope and add synthetic cause entries using
the `colliculus` and `cortexkit-store` codes from `cause-words`.
