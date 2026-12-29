//! Structured service causes, kept as facts and put into words only when a page is drawn.

#[cfg(feature = "fakes")]
pub mod fakes;
pub mod filed;

/// The application resource language, shared by pages and by notifications from a background process.
pub fn app_language(code: &str) -> Language {
    Language::choose([code])
}
mod pieces;
#[cfg(test)]
mod tests;

pub use cause_words::Cause;
use cause_words::{Asked, Causes, Reader, Started, Step, on_computer, tell};
use serde_json::{Value, json};

pub use cause_words::{Names, known_name};
pub use sentences::{Language, Of, Piece, Sentence};

/// A service's causes, in order and without any rendered words.
#[derive(Clone, Debug, PartialEq)]
pub struct Reasons(Causes);

// Causes contain only JSON values, whose numbers are finite.
impl Eq for Reasons {}

/// The part whose words the federation library uses for its own causes.
const LIBRARY: &str = "callosum";

impl Reasons {
    /// A cause that the federation library has made itself, on this phone.
    pub fn of_the_library(cause: Cause) -> Self {
        Self(cause.with_module(LIBRARY).into())
    }

    /// Puts them into the JSON detail of a refusal, beside what stands there already.
    pub fn add_to(&self, detail: Option<Value>) -> Value {
        self.0.add_to_detail(detail)
    }

    /// Reads the optional causes in a refusal's JSON detail.
    pub fn of(detail: &[u8]) -> Option<Self> {
        Self::in_value(&serde_json::from_slice(detail).ok()?)
    }

    /// Reads the optional causes in an answer entry or refusal detail.
    pub fn in_value(entry: &Value) -> Option<Self> {
        let count = entry.get("causes")?.as_array()?.len();
        let causes = Causes::from_object(entry)?;
        // The shared reader can recover individual entries; a page doesn't guess at a partial list.
        (count != 0 && causes.len() == count).then_some(Self(causes))
    }

    /// Reads a list saved on its own rather than in the service's answer.
    pub fn in_list(causes: &Value) -> Option<Self> {
        Self::in_value(&json!({"causes": causes}))
    }

    /// Reads the optional causes of a refusal that stands inside of an answer: in its detail, or beside its code if it has none.
    pub fn in_refusal(refusal: &Value) -> Option<Self> {
        (refusal.get("detail").and_then(Self::in_value)).or_else(|| Self::in_value(refusal))
    }

    /// Whether the service says that something was changed all the same, or that it doesn't know. Then no page may say that nothing was.
    pub fn may_have_changed(&self) -> bool {
        let started = self.0.first().started.as_ref();
        started.is_some_and(|started| started.as_str() != Started::NO)
    }

    /// Uses an older service's own refusal code, but only where the shared table has words for it.
    pub fn for_code(module: &str, code: &str) -> Option<Self> {
        cause_words::table().find(&format!("{module}/{code}"))?;
        Self::in_value(&json!({"causes": [{"code": code, "group": "other"}]}))
    }

    /// Puts the causes into words using the app's current names and language.
    pub fn show(&self, view: &View<'_>, message: Option<&str>) -> Option<Trouble> {
        let cause = self.0.first();
        let asked = view.asked();
        let reader = view.reader();
        let pieces = |sentence| pieces::of(sentence, view.clock_ahead);
        // No part of a third cause belongs to this page.
        let told = tell(self.0.get(..2).unwrap_or(&self.0), &asked, &reader);
        let mut told = told.into_iter();
        let first = told.next()?;
        let reason = told
            .next()
            .filter(|second| second.is_known)
            .map(|second| pieces(second.says));
        let details = (!first.is_known).then(|| {
            let words = cause_words::details(&first, cause, message);
            let name = sentences::outside(view.computer).unwrap_or_default();
            let version = sentences::outside(view.app_version).unwrap_or_default();
            format!("{words}\nComputer: {name}\nApp version: {version}")
        });
        let command = first.command.map(|text| Command {
            title: pieces(cause_words::command_title(view.language, &first.command_on)),
            text: text.to_owned(),
        });
        let step = match (first.step, first.page) {
            (Some(Step::OpenProvider), Some(page)) => view.provider(cause, page),
            (step, _) => step.and_then(|step| view.leads(step, cause)),
        };
        Some(Trouble {
            says: pieces(first.says),
            short: first.short.map(pieces),
            help: first.help.map(pieces),
            doubt: first.doubt.map(pieces),
            reason,
            command,
            link: first
                .link
                .filter(|link| link.starts_with("https://"))
                .map(|address| Link {
                    title: pieces(cause_words::link_title(view.language)),
                    address: address.to_owned(),
                }),
            quotes: first
                .quotes
                .into_iter()
                .map(|quote| Quoted {
                    text: quote.text,
                    from: quote.from,
                })
                .collect(),
            step,
            can_try_again: first.can_try_again,
            code: (!first.is_known).then_some(first.code),
            details,
            computer: view.computer_id.map(str::to_owned),
        })
    }

    /// For a page that already has a fallback sentence and decides itself whether to offer another try.
    pub fn show_known(&self, view: &View<'_>) -> Option<Trouble> {
        let mut trouble = self.show(view, None)?;
        if trouble.code.is_some() {
            return None;
        }
        trouble.doubt = None;
        trouble.can_try_again = false;
        Some(trouble)
    }

    /// A page that knows a change may have happened must not borrow a retry promise from a cause.
    pub fn mark_in_doubt(&self, view: &View<'_>, trouble: &mut Trouble) {
        trouble.can_try_again = false;
        let mut cause = self.0.first().clone();
        cause.started = Some(Started::new(Started::UNKNOWN));
        let asked = Asked {
            same_again: false,
            ..view.asked()
        };
        trouble.doubt = tell(&[cause], &asked, &view.reader())
            .pop()
            .and_then(|told| told.doubt)
            .map(|sentence| pieces::of(sentence, view.clock_ahead));
    }
}

/// The facts a page already has when it draws a cause. No callback reads anything from the service.
pub struct View<'a> {
    /// The part that answered.
    pub module: &'a str,
    /// What this phone calls the computer that answered.
    pub computer: &'a str,
    /// That computer's identity, when known.
    pub computer_id: Option<&'a str>,
    /// The difference between the answering computer's date and the phone's steady clock.
    pub clock_ahead: Option<i64>,
    /// The version of the app that is drawing the page.
    pub app_version: &'a str,
    /// The app's current language.
    pub language: Language,
    /// Already known names of things.
    pub names: &'a dyn Names,
    /// The Fonso on the page, if any.
    pub fonso: Option<&'a str>,
    /// Whether this phone can open the vault's unlock page for this computer.
    pub may_unlock: bool,
    /// Whether this page can start a program installation on this computer.
    pub may_install: bool,
    /// Whether the request could change something or cost money.
    pub changes: bool,
    /// Whether the identical request can still be sent without doing it twice.
    pub same_again: bool,
}

impl View<'_> {
    fn asked(&self) -> Asked<'_> {
        Asked {
            module: self.module,
            changes: self.changes,
            same_again: self.same_again,
            on: on_computer(self.computer, self.computer_id, self.language),
        }
    }

    fn reader(&self) -> Reader<'_> {
        Reader {
            language: self.language,
            names: self.names,
        }
    }

    fn provider(&self, cause: &Cause, page: &str) -> Option<Leads> {
        // The label uses the shared table's name of the provider, not a name from the refusal.
        let company = cause_words::provider_company(&thing(cause, "provider")?)?;
        Some(Leads::Provider {
            company: company.to_owned(),
            page: page.to_owned(),
        })
    }

    fn leads(&self, step: Step, cause: &Cause) -> Option<Leads> {
        let thing = |name| thing(cause, name);
        match step {
            Step::SignInAgain | Step::OpenSignIns | Step::ReplaceKey | Step::RemoveOneKey => {
                Some(Leads::SignIns {
                    provider: thing("provider"),
                })
            }
            Step::UnlockVault if self.may_unlock => Some(Leads::UnlockVault),
            Step::OpenPermissions => Some(Leads::Permissions),
            Step::InstallProgram if self.may_install => Some(Leads::InstallProgram {
                program: thing("program")?,
            }),
            Step::ChooseModel => Some(Leads::ChooseModel {
                fonso: thing("fonso").or_else(|| self.fonso.map(str::to_owned))?,
            }),
            Step::OpenAutomations => Some(Leads::Automations),
            // It needs the address from the shared rules. Whoever has only the cause has none.
            Step::OpenProvider => None,
            _ => None,
        }
    }
}

fn thing(cause: &Cause, name: &str) -> Option<String> {
    let value = cause.values.get(name)?.to_json();
    Some(value.get("id")?.as_str()?.to_owned())
}

/// A cause as it is shown now. A page keeps the reasons, not this rendered value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trouble {
    /// What went wrong.
    pub says: Sentence,
    /// The same for a small place, where there are shorter words.
    pub short: Option<Sentence>,
    /// What the person can do about it.
    pub help: Option<Sentence>,
    /// Whether it might have happened despite the refusal.
    pub doubt: Option<Sentence>,
    /// The second cause, when the shared words know it.
    pub reason: Option<Sentence>,
    /// A command to copy, never one for this app to run.
    pub command: Option<Command>,
    /// A trusted HTTPS help page from the shared words.
    pub link: Option<Link>,
    /// What somebody else said that isn't part of a sentence.
    pub quotes: Vec<Quoted>,
    /// A place the phone can open directly.
    pub step: Option<Leads>,
    /// Whether the same operation can be tried without harm.
    pub can_try_again: bool,
    /// The refusal code, only when there's no exact sentence for it.
    pub code: Option<String>,
    /// The technical details to copy, only when there's no exact sentence.
    pub details: Option<String>,
    /// The answering computer, even when its cause appears on a page about several computers.
    pub computer: Option<String>,
}

/// A command and the words above its copy box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    /// Where to enter the command.
    pub title: Sentence,
    /// The literal command to copy.
    pub text: String,
}

/// A help page from the shared words, and what to call it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// What stands on the link.
    pub title: Sentence,
    /// The HTTPS address from the shared words.
    pub address: String,
}

/// A quote that stands apart from the app's own words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quoted {
    /// The words.
    pub text: String,
    /// Who said them, if known.
    pub from: Option<String>,
}

/// What a cause can open on this phone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Leads {
    /// The sign-ins and saved keys.
    SignIns {
        /// Jump to this provider when the cause named one.
        provider: Option<String>,
    },
    /// The vault's unlock page for the computer that answered.
    UnlockVault,
    /// Permissions.
    Permissions,
    /// The person's automations.
    Automations,
    /// The provider's own page, on which the person sees their account and pays. It opens in the browser.
    Provider {
        /// The provider's name from the shared rules, for the button.
        company: String,
        /// Its address, with `https://`. It stands in the shared rules and never comes from the computer.
        page: String,
    },
    /// Start installing a program on the computer that answered.
    InstallProgram {
        /// Which program.
        program: String,
    },
    /// The model chooser for a Fonso.
    ChooseModel {
        /// Which Fonso.
        fonso: String,
    },
}
