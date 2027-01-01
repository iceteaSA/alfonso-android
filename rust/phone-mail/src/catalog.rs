use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use mail_page::{Computer as ForRules, Part};
use phone_feature::{Computer as FromCore, ComputerId, ComputerKey, Offer, Reach, Session};
use phone_wire::operations::OPERATIONS;
use phone_wire::parts::SIGN_INS;
use phone_wire::services::{
    BASAL, GMAIL_ADDRESSES, MAIL_DELIVERY, MAIL_NOTICES, PLEXUS, PREFRONTAL,
};

/// A computer named unambiguously by its machine id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// The catalog facts that the shared rules need.
    pub facts: ForRules,
    /// The current local pairing.
    pub id: ComputerId,
    /// The pairing's stable key, for standing and navigation.
    pub key: ComputerKey,
    /// Set only after the current session's catalog has been read.
    pub session: Option<Session>,
}

/// Current routes, and the last catalog read in this life of the core.
#[derive(Debug, Default)]
pub struct Catalog {
    from: Arc<[FromCore]>,
    computers: Vec<Computer>,
    last: BTreeMap<ComputerId, Vec<Part>>,
}

impl Catalog {
    /// Replace the projection when the core's computer facts differ.
    pub fn update(&mut self, computers: &Arc<[FromCore]>) {
        if Arc::ptr_eq(&self.from, computers) {
            return;
        }
        self.from = computers.clone();
        self.last
            .retain(|id, _| computers.iter().any(|c| c.id == *id));
        let mut unique = BTreeSet::new();
        let mut duplicates = BTreeSet::new();
        let identified: Vec<_> = computers
            .iter()
            .filter_map(|c| {
                let key = machine(c.machine.as_deref()?)?;
                if !unique.insert(key.clone()) {
                    duplicates.insert(key.clone());
                }
                Some((key, c))
            })
            .collect();
        self.computers = identified
            .into_iter()
            .filter(|(key, _)| !duplicates.contains(key))
            .map(|(key, c)| {
                let session = c
                    .session
                    .filter(|_| c.reach == Reach::Answering && c.offers.is_settled());
                if session.is_some() {
                    self.last.insert(c.id, parts(c));
                }
                Computer {
                    facts: ForRules {
                        key,
                        name: c.name.name.as_ref().into(),
                        answers: session.is_some(),
                        signs_in: session.is_some()
                            && SIGN_INS.is_met_by(|(part, op)| c.offers.of(part, op) == Offer::Yes),
                        parts: self.last.get(&c.id).cloned().unwrap_or_default(),
                    },
                    id: c.id,
                    key: c.key.clone(),
                    session,
                }
            })
            .collect();
    }

    /// All computers the rules can name, in the order of pairing.
    pub fn computers(&self) -> &[Computer] {
        &self.computers
    }

    /// Translate the service's machine id into a current route.
    pub fn get(&self, machine: &str) -> Option<&Computer> {
        self.computers.iter().find(|c| c.facts.key == machine)
    }

    /// Translate a paired computer into the service's machine id.
    pub fn name(&self, id: ComputerId) -> Option<&str> {
        self.computers
            .iter()
            .find(|c| c.id == id)
            .map(|c| c.facts.key.as_str())
    }
}

fn machine(key: &str) -> Option<String> {
    (key.len() == 32 && key.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| key.to_ascii_lowercase())
}

fn parts(c: &FromCore) -> Vec<Part> {
    let mut parts = BTreeMap::new();
    for &(part, op, _) in OPERATIONS {
        if c.offers.of(part, op) == Offer::Yes {
            in_part(&mut parts, part).operations.push(op.into());
        }
    }
    for (has, part, word) in [
        (c.extras.mail_delivery, BASAL, MAIL_DELIVERY),
        (c.extras.mail_notices, PREFRONTAL, MAIL_NOTICES),
        (c.extras.gmail_addresses, PLEXUS, GMAIL_ADDRESSES),
    ] {
        if has {
            in_part(&mut parts, part).features.push(word.into());
        }
    }
    parts.into_values().collect()
}

fn in_part<'a>(parts: &'a mut BTreeMap<&'static str, Part>, id: &'static str) -> &'a mut Part {
    parts.entry(id).or_insert_with(|| Part {
        id: id.into(),
        ..Part::default()
    })
}
