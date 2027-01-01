//! The questions about models that several pages ask: which ones a program can run on a computer, and what they are called there.
//!
//! **Each page asks for itself and keeps its own answers.** What stands here is only how the two calls are written and read, and when the
//! names are asked for again.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use phone_feature::causes::{self, Reasons, Trouble, Wanted};
use phone_feature::{Call, Facts, Failure, Millis, Offer, Session};
use phone_hiring::{Ask, read_model_names};
use phone_programs::{CatalogOfPrograms, Line, ModelsWhy, Program, ProgramStatus};
use phone_views::ComputerKey;
use phone_wire::WhyEmpty;
use phone_wire::services::STRIATUM;
use serde_json::{Value, json};

/// What a model is called.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameOfModel {
    /// Who offers it and its word there, as `provider/model`.
    pub id: Arc<str>,
    /// Its name.
    pub name: Arc<str>,
}

/// The computer refuses a question about more names than this.
const NAMES_AT_ONCE: usize = 64;

/// The pause before names are asked for once more. Each further one is twice as long, as often as `DOUBLED` says.
const PAUSE: Millis = 5_000;
const DOUBLED: u32 = 5;

/// How the computers write a model in one word.
pub(crate) fn id(provider: &str, model: &str) -> Arc<str> {
    format!("{provider}/{model}").into()
}

/// A question of the rules of hiring, as a call.
pub(crate) fn call(ask: Ask) -> Call {
    Call {
        service: ask.service,
        operation: ask.operation,
        params: ask.params,
    }
}

/// The question which models this harness can run there. `module` is the service that runs it.
pub(crate) fn choices(module: &str, harness: &str) -> Call {
    choices_of(module, Some(harness))
}

/// The same for a service that hasn't said which harness it is, because it has no choice.
pub(crate) fn choices_of(module: &str, harness: Option<&str>) -> Call {
    let module = if Program::named(harness_name(module, harness)) == Program::Pi {
        "thalamus-pi"
    } else {
        module
    };
    let mut params = json!({ "runner_module": module });
    // Model Runner needs no word beside its service, because the service runs nothing else.
    if let Some(harness) = harness.filter(|its| Program::named(its) != Program::ModelRunner) {
        params["harness"] = harness.into();
    }
    Call {
        service: STRIATUM,
        operation: "route.head_choices",
        params: params.to_string(),
    }
}

/// A runner on `thalamus-pi` need not name its harness. An `agent.switch_targets` reply may still put Pi under `thalamus-harness`.
pub(crate) fn harness_name<'a>(module: &'a str, harness: Option<&'a str>) -> &'a str {
    harness.unwrap_or(if module == "thalamus-pi" {
        "pi"
    } else {
        module
    })
}

/// A model that can be chosen, and how the list of them is read. The page on which it's chosen needs the most of it, so its rules
/// have them.
pub(crate) use phone_panel::{Listed as Choice, read_models as read_choices};

/// Why an answer to [`choices`] has no models. `None` when it has some, when it doesn't say why, and for a reason that this version
/// doesn't know.
pub(crate) fn read_empty(bytes: &[u8]) -> Option<WhyEmpty> {
    let body = body(bytes)?;
    if !body.get("models")?.as_array()?.is_empty() {
        return None;
    }
    WhyEmpty::of(body.get("empty")?.get("reason")?.as_str()?)
}

/// A successful but empty list can explain itself just as a refused read can.
pub(crate) fn empty_reasons(bytes: &[u8]) -> Option<Reasons> {
    let body = body(bytes)?;
    body.get("models")?.as_array()?.is_empty().then_some(())?;
    Reasons::in_value(&body)
}

pub(crate) fn trouble(
    facts: &Facts,
    computer: &ComputerKey,
    reasons: &Reasons,
) -> Option<Box<Trouble>> {
    causes::say(facts, computer, STRIATUM, Wanted::Reading, reasons).map(Box::new)
}

/// A runner may not find newly usable credentials as soon as the program becomes ready.
const LOGIN_GRACE: Millis = 330_000;

pub(crate) fn status_call() -> Call {
    let its = phone_programs::Call::status();
    Call {
        service: its.service,
        operation: its.operation,
        params: its.params,
    }
}

pub(crate) fn status_on(facts: &Facts, computer: &ComputerKey) -> Option<(Session, Call)> {
    let computer = facts.computer_with_key(computer)?;
    let call = status_call();
    (computer.offers.of(call.service, call.operation) == Offer::Yes)
        .then_some((computer.session?, call))
}

/// The last observed installation for each computer and program. A failed status reading is not a transition.
#[derive(Debug, Default)]
pub(crate) struct Installations(BTreeMap<(ComputerKey, Program), Installation>);

#[derive(Debug)]
enum Installation {
    NeedsProgram(Option<Box<CatalogOfPrograms>>),
    ReadyUntil(Millis),
}

impl Installations {
    pub(crate) fn reason(
        &mut self,
        computer: ComputerKey,
        harness: &str,
        why: Option<WhyEmpty>,
        status: Option<&[u8]>,
        facts: &Facts,
        now: Millis,
    ) -> Option<ModelsWhy> {
        let program = Program::named(harness);
        let catalog = status.and_then(|body| {
            let offers = facts
                .computer_with_key(&computer)
                .and_then(crate::programs::offers_on);
            CatalogOfPrograms::read(computer.clone(), body, offers)
        });
        let key = (computer, program);
        match catalog.as_ref().and_then(|catalog| catalog.status(&key.1)) {
            Some(ProgramStatus::Needs(line)) => {
                let cause = catalog.and_then(|catalog| catalog.keep_cause_for(&key.1));
                self.0
                    .insert(key, Installation::NeedsProgram(cause.map(Box::new)));
                return Some(ModelsWhy::Program(line));
            }
            Some(ProgramStatus::Ready)
                if matches!(self.0.get(&key), Some(Installation::NeedsProgram(_))) =>
            {
                self.0.insert(
                    key.clone(),
                    Installation::ReadyUntil(now.saturating_add(LOGIN_GRACE)),
                );
            }
            _ => {}
        }
        if why == Some(WhyEmpty::NoLoginFits)
            && matches!(self.0.get(&key), Some(Installation::ReadyUntil(until)) if now < *until)
        {
            Some(ModelsWhy::Pending)
        } else {
            why.and_then(ModelsWhy::from_reason)
        }
    }

    /// A kept model page uses the current language, not the language of its status answer.
    pub(crate) fn explains(
        &self,
        line: &Line,
        facts: &Facts,
    ) -> Option<phone_programs::Explanation> {
        let Installation::NeedsProgram(Some(catalog)) =
            self.0.get(&(line.computer.clone(), line.program.clone()))?
        else {
            return None;
        };
        let names = phone_feature::causes::KnownNames::new(facts, &line.computer);
        let view = names.view(phone_wire::services::THALAMUS);
        let mut line = line.clone();
        catalog.explain_line(&mut line, &view);
        line.explanation
    }
}

/// The body of an answer, out of its `{"result": ...}` if it stands in one.
pub(crate) fn body(bytes: &[u8]) -> Option<Value> {
    let mut whole: Value = serde_json::from_slice(bytes).ok()?;
    match whole.get_mut("result") {
        Some(result) => Some(result.take()),
        None => Some(whole),
    }
}

/// What the models on one page are called, as far as somebody has said it. A name is the same on every computer, so one computer is
/// enough for all of them.
#[derive(Debug, Default)]
pub(crate) struct Names {
    pub known: BTreeMap<Arc<str>, Arc<str>>,
    /// The rest of what was said about them.
    beside: BTreeMap<Arc<str>, Beside>,
    /// The computer was asked for these and has no name for them.
    nameless: BTreeSet<Arc<str>>,
    /// Those of the question that is out.
    out: Option<Vec<Arc<str>>>,
    rests_until: Option<Millis>,
    in_vain: u32,
}

/// What comes with the name of a model.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Beside {
    /// What the one who offers it is called.
    pub provider: Option<Arc<str>>,
    /// The effort that the id names, if it names one.
    pub variant: Option<Arc<str>>,
}

impl Names {
    /// What was said about this model beside its name.
    pub fn beside(&self, id: &str) -> Beside {
        self.beside.get(id).cloned().unwrap_or_default()
    }

    /// The next question, if one of these ids has no name yet and nothing is out.
    pub fn asks(&mut self, ids: impl IntoIterator<Item = Arc<str>>) -> Option<Call> {
        if self.out.is_some() || self.rests_until.is_some() {
            return None;
        }
        let is_missing =
            |id: &Arc<str>| !self.known.contains_key(id) && !self.nameless.contains(id);
        let missing: BTreeSet<_> = ids.into_iter().filter(is_missing).collect();
        let missing: Vec<_> = missing.into_iter().take(NAMES_AT_ONCE).collect();
        if missing.is_empty() {
            return None;
        }
        let ask = Ask::model_names(&missing);
        self.out = Some(missing);
        Some(call(ask))
    }

    /// The names of these, as far as they are known, in the order of their ids.
    pub fn of(&self, ids: impl IntoIterator<Item = Arc<str>>) -> Vec<NameOfModel> {
        let ids: BTreeSet<_> = ids.into_iter().collect();
        let named = ids.into_iter().filter_map(|id| {
            let name = self.known.get(&id)?.clone();
            Some(NameOfModel { id, name })
        });
        named.collect()
    }

    /// The question that was out has ended.
    pub fn heard(&mut self, result: &Result<Vec<u8>, Failure>, now: Millis) {
        let Some(asked) = self.out.take() else {
            return;
        };
        let models = result.as_ref().ok();
        let Some(mut models) = models.and_then(|bytes| read_model_names(bytes)) else {
            self.rests_until = Some(now + (PAUSE << self.in_vain.min(DOUBLED)));
            self.in_vain += 1;
            return;
        };
        self.in_vain = 0;
        for id in asked {
            match models.remove(&id) {
                Some(its) => {
                    let beside = Beside {
                        provider: its.provider,
                        variant: its.variant,
                    };
                    self.beside.insert(id.clone(), beside);
                    self.known.insert(id, its.name);
                }
                None => {
                    self.nameless.insert(id);
                }
            }
        }
    }

    /// Nobody waits for the question any more. The next page asks at once.
    pub fn lets_go(&mut self) {
        (self.out, self.rests_until, self.in_vain) = (None, None, 0);
    }

    pub fn looks_at_the_time(&mut self, now: Millis) {
        self.rests_until.take_if(|until| *until <= now);
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.rests_until
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY: &str =
        include_str!("../../phone-panel/fixtures/route-head-choices-empty-v1/empty.json");

    #[test]
    fn an_empty_list_says_why_and_a_full_one_never_does() {
        let samples: Value = serde_json::from_str(EMPTY).expect("it's JSON");
        let samples = samples.as_object().expect("an object");
        assert_eq!(samples.len(), 4);
        for (name, sample) in samples {
            let why = match &**name {
                "list-pending" => Some(WhyEmpty::Pending),
                "no-login-fits" => Some(WhyEmpty::NoLoginFits),
                "switched-off" => Some(WhyEmpty::SwitchedOff),
                "unknown-runner" => None,
                name => panic!("nobody has said what {name} means"),
            };
            let answer = sample["reply"].to_string();
            assert_eq!(read_choices(answer.as_bytes()), Some(Vec::new()));
            assert_eq!(read_empty(answer.as_bytes()), why, "{name}");
        }
        // The same answers from a computer that also says its causes.
        for (name, why) in [
            ("05-picker-withheld", WhyEmpty::KeysWithheld),
            ("06-picker-pending", WhyEmpty::Pending),
            ("07-picker-login", WhyEmpty::NoLoginFits),
            ("08-picker-settings", WhyEmpty::SwitchedOff),
        ] {
            for age in ["old", "new"] {
                let folder = concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../phone-panel/fixtures/route-open-causes-v1-preview"
                );
                let answer = std::fs::read(format!("{folder}/{name}.{age}.json")).expect(name);
                assert_eq!(read_choices(&answer), Some(Vec::new()), "{name} {age}");
                assert_eq!(read_empty(&answer), Some(why), "{name} {age}");
            }
        }
        let pending = json!({"reason": "list_pending"});
        let model = json!({"provider": "openai", "model": "sol"});
        for other in [
            json!({"models": [model], "empty": pending}),
            json!({"models": [], "empty": {"reason": "something_new"}}),
            json!({"models": [], "empty": "list_pending"}),
            json!({"empty": pending}),
        ] {
            assert_eq!(read_empty(other.to_string().as_bytes()), None, "{other}");
        }
    }
}
