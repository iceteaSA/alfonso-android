# Display storage added by file pages

Two representative calls per tool ran on the AFT checkout on Linux. The numbers are canonical JSON body bytes: the detail body, plus the size added to the existing record by the file-origin fields. They exclude transport, indexes, and database overhead. The ten calls used a 32-byte sample computer id; the origin fields added 164 bytes to each record with this checkout's root spelling.

| Tool | Call | Detail | Added record | Added total |
| --- | --- | ---: | ---: | ---: |
| grep | `fit_record` in rich UI | 2,725 | 164 | 2,889 |
| grep | `omittedItems` in rich UI | 4,744 | 164 | 4,908 |
| search | `canonical_body` in rich UI | 2,100 | 164 | 2,264 |
| search | `with_file_origin` in rich UI | 2,904 | 164 | 3,068 |
| glob | `**/*.rs` in rich UI | 3,388 | 164 | 3,552 |
| glob | `**/*.ui` in tool views | 1,934 | 164 | 2,098 |
| outline | `records.rs` | 5,851 | 164 | 6,015 |
| outline | `records/fields.rs` | 5,303 | 164 | 5,467 |
| zoom | `cut_detail` in `records.rs` | 495 | 164 | 659 |
| zoom | `set_file_origin` and `take_file_origin` in `records/fields.rs` | 620 | 164 | 784 |

Reproduce the measurement with `cargo test -p aft-subc --lib measure_file_open_pages -- --ignored --test-threads=1 --nocapture`. Results depend on the checkout and path length. Production list details are capped at 32 KiB.
