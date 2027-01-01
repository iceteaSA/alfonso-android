-- The first remote pairing id seen for a local pairing. A conflict makes that id unusable without replacing it.
CREATE TABLE pairing_bindings (
    pairing INTEGER PRIMARY KEY NOT NULL,
    remote_id TEXT NOT NULL,
    conflicted INTEGER NOT NULL DEFAULT 0 CHECK (conflicted IN (0, 1))
) STRICT;

-- Departures retain only what a leave attempt needs, outside the ordinary list of paired computers.
CREATE TABLE departures (
    computer TEXT PRIMARY KEY NOT NULL CHECK (length(computer) = 64 AND computer NOT GLOB '*[^0-9a-f]*'),
    pairing INTEGER NOT NULL,
    remote_id TEXT NOT NULL,
    machine_id BLOB CHECK (length(machine_id) = 16),
    account TEXT NOT NULL,
    proof_key INTEGER NOT NULL,
    expires_at INTEGER NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('ready', 'in_flight', 'dormant', 'unknown')),
    attempt INTEGER NOT NULL DEFAULT 0 CHECK (attempt >= 0)
) STRICT, WITHOUT ROWID;

CREATE TABLE departure_addresses (
    computer TEXT NOT NULL,
    position INTEGER NOT NULL CHECK (position BETWEEN 0 AND 7),
    address TEXT NOT NULL,
    PRIMARY KEY (computer, position)
) STRICT, WITHOUT ROWID;
