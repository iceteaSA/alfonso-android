//! Makes the facts that pages already have available to the shared cause words.

pub use phone_causes::{
    APP_LANGUAGE, Command, Language, Leads, Names, Of, Quoted, Reasons, Trouble, View, known_name,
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
    let names = KnownNames::new(facts, computer);
    let mut view = names.view(module);
    view.changes = wanted == Wanted::Change;
    reasons.show(&view, None)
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

impl Names for KnownNames<'_> {
    fn name(&self, of: Of, id: &str) -> Option<String> {
        match of {
            Of::Fonso => self
                .facts
                .fonsos
                .iter()
                .find(|it| it.id.as_str() == id)?
                .name
                .as_deref(),
            Of::Project => self.facts.projects.get(id).map(AsRef::as_ref),
            Of::Computer => self
                .facts
                .computers
                .iter()
                .find(|it| {
                    it.key.as_str() == id
                        || it.machine.as_deref() == Some(id)
                        || it.vault.as_deref() == Some(id)
                })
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

/// The application resource language is shared by causes, approvals and the start of sign-in.
pub fn app_language(code: &str) -> Option<&'static str> {
    (Language::from_tag(code) == Some(APP_LANGUAGE)).then_some(APP_LANGUAGE.tag())
}
