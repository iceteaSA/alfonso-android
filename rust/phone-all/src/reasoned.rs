//! Why the last reading of a computer brought nothing, for a page that shows several computers and has only a general sentence for it.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_feature::causes::{self, CauseOn, Reasons, Wanted};
use phone_feature::{ComputerKey, ComputerName, Facts, Failure};

/// The reasons of the last reading of each computer. One that has worked, or that ended without a word, leaves none.
#[derive(Debug, Default)]
pub(crate) struct Reasoned(BTreeMap<ComputerKey, Reasons>);

impl Reasoned {
    /// A reading has ended. Returns whether what is known here is something else now.
    pub fn heard(&mut self, computer: &ComputerKey, result: &Result<Vec<u8>, Failure>) -> bool {
        let new = result.as_ref().err().and_then(Failure::reasons);
        if self.0.get(computer) == new.as_ref() {
            return false;
        }
        match new {
            Some(reasons) => self.0.insert(computer.clone(), reasons),
            None => self.0.remove(computer),
        };
        true
    }

    /// Puts them into words, for the computers about which the page says that something is missing. **A computer that isn't there says
    /// nothing new:** the page has a sentence of its own for that.
    pub fn show(
        &self,
        facts: &Facts,
        service: &str,
        is_missing: impl Fn(&ComputerName) -> bool,
    ) -> Arc<[CauseOn]> {
        let there =
            (facts.computers.iter()).filter(|its| its.session.is_some() && is_missing(&its.name));
        let shown = there.filter_map(|its| {
            let reasons = self.0.get(&its.key)?;
            Some(CauseOn {
                computer: its.name.clone(),
                trouble: causes::say(facts, &its.key, service, Wanted::Reading, reasons)?,
            })
        });
        shown.collect()
    }
}
