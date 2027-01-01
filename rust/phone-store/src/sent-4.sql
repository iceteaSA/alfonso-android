-- The account's checklist collection is not tied to any one pairing.
CREATE TABLE checklists (
    id INTEGER PRIMARY KEY NOT NULL CHECK (id = 1),
    account TEXT NOT NULL CHECK (account <> ''),
    content BLOB NOT NULL CHECK (length(content) > 0)
) STRICT;
