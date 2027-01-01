-- A crashed run still counts. Only a verified result takes it out of the time windows.
CREATE TABLE add_runs (
    digest BLOB PRIMARY KEY NOT NULL CHECK (length(digest) = 32),
    started_at INTEGER NOT NULL,
    outcome INTEGER NOT NULL CHECK (outcome IN (0, 1, 2))
) STRICT;

CREATE INDEX add_runs_without_success ON add_runs (started_at DESC) WHERE outcome <> 1;

-- Keep allocating new revisions even when the previous addition has been deleted.
CREATE TABLE last_add_revision (
    id INTEGER PRIMARY KEY NOT NULL CHECK (id = 1),
    revision INTEGER NOT NULL CHECK (revision >= 0)
) STRICT;

INSERT INTO last_add_revision (id, revision) VALUES (1, 0);

CREATE TABLE current_add (
    id INTEGER PRIMARY KEY NOT NULL CHECK (id = 1),
    account TEXT NOT NULL CHECK (account <> ''),
    phase INTEGER NOT NULL CHECK (phase BETWEEN 0 AND 4294967295),
    revision INTEGER NOT NULL CHECK (revision > 0),
    content BLOB NOT NULL CHECK (length(content) > 0)
) STRICT;

-- The pairings that came from adding a computer, and whether it has connected since.
CREATE TABLE added_pairings (
    request TEXT PRIMARY KEY NOT NULL,
    account TEXT NOT NULL,
    pairing INTEGER UNIQUE NOT NULL REFERENCES computers(number) ON DELETE CASCADE,
    connected INTEGER NOT NULL DEFAULT 0 CHECK (connected IN (0, 1)),
    taken_in_at INTEGER
) STRICT;

CREATE TABLE add_readiness (
    pairing INTEGER PRIMARY KEY NOT NULL REFERENCES computers(number) ON DELETE CASCADE,
    remote TEXT NOT NULL,
    account TEXT NOT NULL,
    approval_key TEXT NOT NULL,
    ready INTEGER NOT NULL CHECK (ready IN (0, 1))
) STRICT;

CREATE TABLE add_proof_offers (
    proof INTEGER PRIMARY KEY NOT NULL REFERENCES release_keys(number) ON DELETE CASCADE,
    account TEXT NOT NULL
) STRICT;

-- What the person has decided about an addition that the account's list has, by its request. Without an id of the computer: that is sealed.
CREATE TABLE noticed_additions (
    request TEXT PRIMARY KEY NOT NULL CHECK (request <> ''),
    account TEXT NOT NULL CHECK (account <> ''),
    content BLOB NOT NULL CHECK (length(content) > 0)
) STRICT;

-- How far the account's list of additions was read. `since` is a time of the service, `joined_at` one of this phone.
CREATE TABLE additions_read (
    id INTEGER PRIMARY KEY NOT NULL CHECK (id = 1),
    account TEXT NOT NULL CHECK (account <> ''),
    joined_at INTEGER,
    since INTEGER,
    marks INTEGER NOT NULL DEFAULT 0 CHECK (marks >= 0),
    answered INTEGER NOT NULL DEFAULT 0 CHECK (answered >= 0)
) STRICT;
