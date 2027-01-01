//! The account of a demo: a phone without one that shows invented computers.

use cortexkit_fed_client::enrollment::PushSealProvider as _;
use rusqlite::params;

use super::LibraryStore;
use super::account::Account;
use super::computers::{Membership, end_pairing, machine_of, pair, public_key};
use crate::error::Error;

impl LibraryStore {
    /// Makes the phone one that belongs to an invented account and is paired with exactly these computers, in this order. The
    /// key must be open.
    ///
    /// **Only the store of a demo takes it,** see [`of_a_demo`](Self::of_a_demo). In every other one, invented computers would stand
    /// beside the person's own, or in their place.
    pub fn belongs_to_an_invented_account(&self, membership: &Membership) -> Result<(), Error> {
        if !self.is_of_a_demo {
            return Err(Error::System("this store isn't one of a demo".into()));
        }
        self.write_invented(membership)
    }

    /// A computer that was paired already keeps the number of its pairing, unless the order is another one. The numbers in
    /// `membership` aren't looked at.
    pub(super) fn write_invented(&self, membership: &Membership) -> Result<(), Error> {
        self.device_keys_or_new()?;
        let account = Account {
            token: "a token".into(),
            // The id of a real one has no space either, and whoever checks it would refuse this one.
            account: "an-account".into(),
            key_id: "a key".into(),
            public_key: "22".repeat(32),
        };
        let sealed = self.sent.with_key(|key| account.seal(key))?;
        if membership.signed_in && self.alert_key_names()?.is_empty() {
            let failed = |_| Error::System("no key for alerts could be made".into());
            let key = self.stage().map_err(failed)?;
            self.activate(&key.to_hex()).map_err(failed)?;
        }
        let before = self.computers()?;
        let wanted: Vec<_> = (membership.computers.iter())
            .map(|its| public_key(&its.key))
            .collect::<Result<_, _>>()?;
        let stay: Vec<_> = (before.iter().map(|its| its.key))
            .filter(|key| wanted.contains(key))
            .collect();
        let are_first = wanted.starts_with(&stay);
        self.sent.write(|transaction| {
            transaction.execute("DELETE FROM account", [])?;
            transaction.execute("DELETE FROM checklists", [])?;
            if membership.signed_in {
                let query = "INSERT INTO account (id, content) VALUES (1, ?1)";
                transaction.execute(query, [&sealed])?;
            }
            for computer in &before {
                if membership
                    .computers
                    .iter()
                    .all(|its| public_key(&its.key) != Ok(computer.key))
                {
                    end_pairing(transaction, computer.key)?;
                }
            }
            for (place, its) in (1_i64..).zip(&membership.computers) {
                let key = public_key(&its.key)?;
                let machine = its.box_id.as_ref().and_then(|id| machine_of(id.as_str()));
                // Each becomes the last one, so in the end they stand in the order that is wanted.
                if !are_first || !stay.contains(&key) {
                    pair(transaction, key, machine.as_ref(), place)?;
                }
                transaction.execute(
                    "UPDATE computers SET name = ?2 WHERE key = ?1",
                    params![key.to_hex(), its.name],
                )?;
            }
            Ok(())
        })
    }
}
