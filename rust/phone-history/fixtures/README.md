# Recorded answers of the history

`answer-history-v1` is an unchanged copy of the folder `test-vectors/answer-history-v1` of the
service Approvals (repository `cingulate`), recorded before its version 0.90.0, the first one that says what was ended (`was`). The service has made the files with its real handlers.
All names, addresses and ids in them are invented there. Its README says what each step is about.

`answer-history-v1/SHA256SUMS` has the checksums, as they stand in the source: `shasum -a 256 -c SHA256SUMS` in that folder. The sum of
that file is `e716fbbf5d2b039ccd3bcc70adca828c5097b69f1cebc8a8bbf23f265541a93e`. When the service records new ones, copy the
folder anew and change the version and this sum here. Don't edit a file to make a test pass.

`tests/behaviour/pages.txt` has what the page makes of each step. Not recorded are a paired computer (`deviceKind: "computer"`), a
lasting yes for somebody who didn't ask, a device that is gone without a name, and a kind that nobody knows. The tests make those up
themselves.

`approvals-history-removals-v1` has five of the service's recordings of what a press in a module took away, from before the release that has
them. Only the part `history` of each file is for an app; `reports` is what the module told the service. New about them is only that
one entry can be about several permissions and several Fonsos.
