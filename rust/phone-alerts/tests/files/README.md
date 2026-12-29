# The file of this version

`alerts-1.db` is an `alerts.db` of version 1, written by the app itself, with at least one line in each table. `alerts-2.db` is a copy
with the second migration applied, before the file kept computer names. The tests in `versions.rs` verify that later versions can
still use the existing contents. The keys, names and texts are those of the tests, so they belong to nobody.

The test that made the first file was run with the app at version 1:

    cargo test -p phone-alerts -- --ignored make_the_file_of_this_version

Keep the old files as they are: files like them may be on people's phones.
