//! Structured service causes, kept as facts and put into words only when a page is drawn.

#[cfg(feature = "fakes")]
pub mod fakes;
pub mod outbox;

/// The application resource language, shared by pages and by notifications from a background process.
pub fn app_language(code: &str) -> Language {
    Language::choose([code])
}

/// The company behind the id of a provider, as a person knows it: "OpenAI" for `openai`. It's the same name for each id of one company, so
/// it also says whether two ids are the same company. An id that the shared rules don't know gets a capital letter.
pub fn company(provider: &str) -> String {
    let known = |id: &str| cause_words::provider_company(id).map(str::to_owned);
    // The keys that are paid by use have an id of their own in the catalog: that of the provider with this word behind it.
    let paid = provider.strip_suffix("-platform").and_then(known);
    paid.or_else(|| known(provider)).unwrap_or_else(|| {
        let mut letters = provider.chars();
        let first = letters.next().into_iter().flat_map(char::to_uppercase);
        first.chain(letters.clone()).collect()
    })
}

mod pieces;
#[cfg(test)]
mod tests;

pub use cause_words::Cause;
use cause_words::{Asked, Causes, Reader, Started, Step, Told, tell};
use serde_json::{Value, json};

pub use cause_words::{Names, github_ended, known_name, next_try, on_computer};
pub use sentences::{Language, Of, Piece, Sentence};

/// A service's causes, in order and without any rendered words.
#[derive(Clone, Debug, PartialEq)]
pub struct Reasons(Causes);

// Causes contain only JSON values, whose numbers are finite.
impl Eq for Reasons {}

/// The part whose words the federation library uses for its own causes.
const LIBRARY: &str = "callosum";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Show {
    Refusal,
    Explanation,
    FailedWork,
}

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

    /// The same from the text of that list. Shared rules carry it like this, without reading it.
    pub fn in_text(causes: &str) -> Option<Self> {
        Self::in_list(&serde_json::from_str(causes).ok()?)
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

    /// Whether the shared table has words for the first one. `module` is the part that answered.
    pub fn has_words(&self, module: &str) -> bool {
        let cause = self.0.first();
        let module = cause.module.as_deref().unwrap_or(module);
        (cause_words::table().find(&format!("{module}/{}", cause.code))).is_some()
    }

    /// Puts the causes into words using the app's current names and language.
    pub fn show(&self, view: &View<'_>, message: Option<&str>) -> Option<Trouble> {
        self.render(view, message, Show::Refusal)
    }

    /// Replaces an existing explanation only with a known cause. Keeps any replaced service prose in the copyable details.
    pub fn show_explanation(
        &self,
        view: &View<'_>,
        replaced_message: Option<&str>,
    ) -> Option<Trouble> {
        self.render(view, replaced_message, Show::Explanation)
    }

    /// Failed work already has a fallback sentence and cannot be retried from its card.
    pub fn show_failed_work(&self, view: &View<'_>, failure: Option<&str>) -> Option<Trouble> {
        self.render(view, failure, Show::FailedWork)
    }

    /// Just the first sentence, for a place that already has its own fallback and has no room for advice.
    pub fn known_sentence(&self, view: &View<'_>) -> Option<Sentence> {
        let told = tell(
            std::slice::from_ref(self.0.first()),
            &view.asked(),
            &view.reader(),
        )
        .pop()?;
        told.is_known
            .then(|| pieces::of(told.says, view.clock_ahead))
    }

    /// Just the launch wait and any known Routing explanation below it, with no advice or diagnostic codes.
    pub fn launch_wait_sentences(&self, view: &View<'_>) -> Vec<Sentence> {
        let first = self.0.first();
        if first.module.as_deref().unwrap_or(view.module) != "prefrontal"
            || first.code != "task_waits_for_model"
        {
            return Vec::new();
        }
        let mut words = self.known_sentence(view).into_iter().collect::<Vec<_>>();
        if !words.is_empty() {
            let asked = view.asked();
            let reader = view.reader();
            for cause in self
                .0
                .iter()
                .skip(1)
                .filter(|cause| cause.module.as_deref() == Some("striatum"))
            {
                words.extend(
                    tell(std::slice::from_ref(cause), &asked, &reader)
                        .into_iter()
                        .filter(|told| told.is_known)
                        .map(|told| pieces::of(told.says, view.clock_ahead)),
                );
            }
        }
        words
    }

    fn render(&self, view: &View<'_>, message: Option<&str>, show: Show) -> Option<Trouble> {
        let cause = self.0.first();
        let asked = view.asked();
        let reader = view.reader();
        let pieces = |sentence| pieces::of(sentence, view.clock_ahead);
        // No part of a third cause belongs to this page.
        let told = tell(self.0.get(..2).unwrap_or(&self.0), &asked, &reader);
        let mut told = told.into_iter();
        let mut first = told.next()?;
        let mut second = told.next();
        let failed_work = show == Show::FailedWork;
        if show != Show::Refusal && !first.is_known {
            return None;
        }
        let keep_original = show == Show::Explanation && message.is_some();
        let details = (failed_work || !first.is_known || keep_original).then(|| {
            let words = if failed_work || keep_original {
                let mut words = cause_words::details(&first, cause, None);
                if let Some((second, cause)) = second.as_ref().zip(self.0.get(1)) {
                    words.push('\n');
                    words.push_str(&cause_words::details(second, cause, None));
                }
                if let Some(message) = message {
                    words.push_str("\nMessage: ");
                    words.push_str(message);
                }
                words
            } else {
                cause_words::details(&first, cause, message)
            };
            let name = sentences::outside(view.computer).unwrap_or_default();
            let version = sentences::outside(view.app_version).unwrap_or_default();
            format!("{words}\nComputer: {name}\nApp version: {version}")
        });
        let command = first.command.take().map(|text| Command {
            title: pieces(cause_words::command_title(view.language, &first.command_on)),
            text: text.into_owned(),
        });
        // A failed task can name a different service's reason. That service knows what will fix it.
        let second_with_help = second
            .as_mut()
            .filter(|second| second.is_known && second.help.is_some());
        let (help, step) = match (failed_work, second_with_help.zip(self.0.get(1))) {
            (true, Some((second, cause))) => (second.help.take(), view.step(second, cause)),
            _ => (first.help.take(), view.step(&first, cause)),
        };
        Some(Trouble {
            says: pieces(first.says),
            short: first.short.map(pieces),
            help: help.map(pieces),
            doubt: first.doubt.filter(|_| !failed_work).map(pieces),
            reason: second
                .filter(|second| second.is_known)
                .map(|second| pieces(second.says)),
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
            can_try_again: first.can_try_again && show == Show::Refusal,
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

    fn step(&self, told: &Told, cause: &Cause) -> Option<Leads> {
        match (told.step, told.page) {
            (Some(Step::OpenProvider), Some(page)) => self.provider(cause, page),
            (step, _) => step.and_then(|step| self.leads(step, cause)),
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
            Step::OpenComputers => Some(Leads::Computers),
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
    /// The technical details to copy when there's no exact sentence or the cause replaces the computer's own failure text.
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
    /// The list, never the computer that sent the checklist.
    Computers,
}
