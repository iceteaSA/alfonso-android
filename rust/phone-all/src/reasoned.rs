//! Why the last reading of a computer brought nothing, for a page that shows several computers and has only a general sentence for it.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_feature::causes::{self, CauseOn, Reasons, Trouble, Wanted};
use phone_feature::{ComputerKey, ComputerName, Facts, Failure};

/// The reasons of the last reading of each computer. One that has worked, or that ended without a word, leaves none.
#[derive(Debug, Default)]
pub(crate) struct Reasoned(BTreeMap<ComputerKey, Reasons>);

impl Reasoned {
    /// A reading has ended. Returns whether what is known here is something else now.
    pub fn heard(&mut self, computer: &ComputerKey, result: &Result<Vec<u8>, Failure>) -> bool {
        self.knows(computer, result.as_ref().err().and_then(Failure::reasons))
    }

    /// The reasons that count for this computer from now on. Returns as [`heard`](Self::heard).
    pub fn knows(&mut self, computer: &ComputerKey, new: Option<Reasons>) -> bool {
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
        let missing = (facts.computers.iter()).filter(|its| is_missing(&its.name));
        let shown = missing.filter_map(|its| {
            Some(CauseOn {
                computer: its.name.clone(),
                trouble: self.show_one(facts, service, &its.key)?,
            })
        });
        shown.collect()
    }

    /// The same for one computer.
    pub fn show_one(
        &self,
        facts: &Facts,
        service: &str,
        computer: &ComputerKey,
    ) -> Option<Trouble> {
        facts.computer_with_key(computer)?.session?;
        let reasons = self.0.get(computer)?;
        causes::say(facts, computer, service, Wanted::Reading, reasons)
    }
}
