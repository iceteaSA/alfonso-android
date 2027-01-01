use std::sync::Arc;

use approval_words::{Device, standing};
use phone_feature::{ComputerKey, Facts};

/// How to allow this phone to use a paired computer's vault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VaultHold {
    /// Which computer to ask again after following the instructions.
    pub computer: ComputerKey,
    /// What to do on that computer.
    pub words: standing::VaultWords,
}

pub(crate) fn cards(facts: &Facts) -> Arc<[VaultHold]> {
    let Some(phone) = &facts.own_device else {
        return Arc::new([]);
    };
    let held = facts.computers.iter().filter(|its| its.vault_held);
    held.map(|its| VaultHold {
        computer: its.key.clone(),
        words: standing::vault(&its.name.name, phone, Device::AndroidPhone, facts.language),
    })
    .collect()
}

pub(crate) fn changed(before: &Facts, after: &Facts) -> bool {
    fn held(facts: &Facts) -> impl Iterator<Item = &phone_feature::Computer> {
        facts.computers.iter().filter(|its| its.vault_held)
    }
    let visible = |facts: &Facts| facts.own_device.is_some() && held(facts).next().is_some();
    if !visible(before) && !visible(after) {
        return false;
    }
    before.own_device != after.own_device
        || before.language != after.language
        || !held(before)
            .map(|its| (&its.key, &its.name.name))
            .eq(held(after).map(|its| (&its.key, &its.name.name)))
}
