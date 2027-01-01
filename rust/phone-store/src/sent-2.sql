-- Public key lists survive sign-out. Slot zero holds the current list. Conflicting lists of the same sequence
-- stay in the other slots until a newer list resolves the conflict.
CREATE TABLE signing_key_lists (
    root_id TEXT NOT NULL,
    root_key BLOB NOT NULL CHECK (length(root_key) = 32),
    slot INTEGER NOT NULL CHECK (slot BETWEEN 0 AND 4),
    sequence BLOB NOT NULL CHECK (length(sequence) = 8),
    digest BLOB NOT NULL CHECK (length(digest) = 32),
    envelope BLOB NOT NULL,
    PRIMARY KEY (root_id, root_key, slot)
) STRICT, WITHOUT ROWID;
