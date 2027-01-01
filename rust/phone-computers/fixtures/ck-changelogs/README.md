# What the new versions bring

Two recordings with the notes of new versions, unchanged, as the service documents them in its `docs/ck-json.md`:

| File | What it is |
|---|---|
| `ck-changelogs.json` | The report of `ck upgrade --check` |
| `daemon-changelogs.json` | The service's answer to `updates.status`, with the same report in it |

Everything in them is invented. `SHA256SUMS` has the sum of each file.

The tests of the notes take a row of these reports, which has the same members as the answer to `computer.notes`. Recordings of that answer are in
`../computer-read-v1-pretag`.
