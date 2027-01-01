//! Makes the facts that pages already have available to the shared cause words.

pub use phone_causes::{
    Command, Language, Leads, Names, Of, Quoted, Reasons, Trouble, View, app_language, known_name,
    on_computer, outbox,
};

use std::sync::Arc;

use phone_views::ComputerName;

use crate::{ComputerKey, Facts, Offer};

/// What is wrong with one of the computers of a page that shows several.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CauseOn {
    /// The computer, by the same name and mark as in the page's own note about it.
    pub computer: Arc<ComputerName>,
    /// What is wrong.
    pub trouble: Trouble,
}

/// What a page asked for when it was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wanted {
    /// To read something.
    Reading,
    /// To change something.
    Change,
}

/// Puts the reasons of a refusal into words, about the computer that was asked. For a place on a page that has only a general sentence for
/// it.
pub fn say(
    facts: &Facts,
    computer: &ComputerKey,
    module: &str,
    wanted: Wanted,
    reasons: &Reasons,
) -> Option<Trouble> {
    say_instead_of(facts, computer, module, wanted, reasons, None)
}

/// As [`say`], for a place where the service's own sentence stands. A reason with words of ours takes its place, and that sentence is then
/// in the details to copy. **Without such words the page keeps it.**
pub fn say_instead_of(
    facts: &Facts,
    computer: &ComputerKey,
    module: &str,
    wanted: Wanted,
    reasons: &Reasons,
    sentence: Option<&str>,
) -> Option<Trouble> {
    let names = KnownNames::new(facts, computer);
    let mut view = names.view(module);
    view.changes = wanted == Wanted::Change;
    let in_its_place = sentence.and_then(|its| reasons.show_explanation(&view, Some(its)));
    in_its_place.or_else(|| reasons.show(&view, None))
}

/// A name is looked up in the app's existing lists, never by reading for the cause.
pub struct KnownNames<'a> {
    facts: &'a Facts,
    computer: &'a ComputerKey,
}

impl<'a> KnownNames<'a> {
    /// Names on the computer that answered, including only that vault's saved keys.
    pub fn new(facts: &'a Facts, computer: &'a ComputerKey) -> Self {
        Self { facts, computer }
    }

    /// The facts for rendering a cause on a page that already knows which computer answered.
    pub fn view(&self, module: &'a str) -> View<'_> {
        let computer = self.facts.computer_with_key(self.computer);
        View {
            module,
            computer: computer.map_or("", |it| &it.name.name),
            computer_id: Some(self.computer.as_str()),
            clock_ahead: computer.and_then(|it| it.clock_ahead),
            app_version: &self.facts.app_version,
            language: self.facts.language,
            names: self,
            fonso: None,
            // The phone doesn't have the vault's password prompt.
            may_unlock: false,
            may_install: computer.is_some_and(|it| {
                it.offers
                    .of(phone_wire::services::THALAMUS, "harness.install")
                    == Offer::Yes
            }),
            changes: false,
            same_again: false,
        }
    }
}

/// A snapshot for the pages that can show pending messages without a fresh outbox event.
pub fn outbox_words(
    facts: &Facts,
    models: Arc<outbox::ModelNames>,
    is_offline: bool,
) -> outbox::Words {
    let mut computers = std::collections::BTreeMap::new();
    for it in facts.computers.iter() {
        for id in KnownNames::computer_ids(it) {
            computers
                .entry(outbox::ComputerId::new(id))
                .or_insert_with(|| it.name.name.clone());
        }
    }
    let fonsos = facts
        .fonsos
        .iter()
        .map(|it| {
            let id = it.id.as_str();
            (
                outbox::FonsoId::new(id),
                outbox::FonsoName {
                    name: KnownNames::fonso_name(it).cloned(),
                    on: it
                        .on
                        .and_then(|id| facts.computer(id))
                        .map(|on| outbox::ComputerId::new(on.key.as_str())),
                },
            )
        })
        .collect();
    outbox::Words {
        language: facts.language,
        is_offline,
        computers: Arc::new(computers),
        fonsos: Arc::new(fonsos),
        models,
    }
}

impl Names for KnownNames<'_> {
    fn name(&self, of: Of, id: &str) -> Option<String> {
        match of {
            Of::Fonso => {
                Self::fonso_name(self.facts.fonsos.iter().find(|it| it.id.as_str() == id)?)
                    .map(AsRef::as_ref)
            }
            Of::Project => self.facts.projects.get(id).map(AsRef::as_ref),
            Of::Computer => self
                .facts
                .computers
                .iter()
                .find(|it| Self::computer_ids(it).any(|key| key == id))
                .map(|it| it.name.name.as_ref()),
            Of::Other => self
                .facts
                .saved
                .get(self.computer)?
                .get(id)
                .map(AsRef::as_ref),
            _ => None,
        }
        .map(str::to_owned)
    }
}

impl KnownNames<'_> {
    fn computer_ids(computer: &crate::Computer) -> impl Iterator<Item = &str> {
        [
            Some(computer.key.as_str()),
            computer.machine.as_deref(),
            computer.vault.as_deref(),
        ]
        .into_iter()
        .flatten()
    }

    fn fonso_name(fonso: &crate::Fonso) -> Option<&Arc<str>> {
        fonso.name.as_ref()
    }
}
