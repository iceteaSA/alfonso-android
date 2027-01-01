These recordings are kept here so the Android feature tests can run without locating Cargo's checkout of the shared rules. To find the shared originals, run `scripts/crate-folder.sh phone-folders` from the repository root and look in that crate's `fixtures/` directory. The history files come directly from Cingulate's `test-vectors/answer-history-v1` at commit `a19a6f359b6bf63bcc56ba73c93c93ac775e7fa6`.

| File in `fixtures/` | Source | SHA-256 |
| --- | --- | --- |
| `answer-history-v1/pages.json` | Cingulate | `7a8c70fed552df20325c968ae29950516e0798e5e41b44df1a8c0f5c397a7120` |
| `answer-history-v1/members.json` | Cingulate | `68c625aba0583fc9cd478810006be2eb5f1cb9f50d4f13c8ced35590822c9a05` |
| `answer-history-v1/deleted.json` | Cingulate | `c3c24ab387539a4ad9a2f322cf162651333c14cedbd9282faf7c78353ca07640` |
| `projects-place-v1.16/list.json` | `phone-folders` | `91cdd381a1053a6ef640cddd7fe4191149836ac8878dd82156e4c6a361e2ff3a` |
| `projects-place-v1.16/approve-confirmed.json` | `phone-folders` | `f932efb0bd99aabf7f2d29f98fefa10276025d8a989eb88df44ba84972d6467b` |
| `restore-receipts-v1-pretag/cases.json` | `automation-review` (`tests/fixtures/restore-receipts-v1-pretag.json`, synthetic databases) | `675abbde9bd27f7de5b2efe10f3ce41bd80d2465fb9499f55dc7b4cf968cf18d` |

`projects-place-v1/list.json` is the project list from `entorhinal`, `test-vectors/projects-place-v1` at commit
`0116a63edf67f2af25a53b59c5b0b572c0b16ef3`. The separate `projects-place-v1.16` pair comes from the `phone-folders`
fixtures at the shared rules revision in `rust/Cargo.toml`.
