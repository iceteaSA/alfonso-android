//! Joins [`phone_install`]: the review of a package, the yes, and what became of it.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

use phone_catalog::Computer as Told;
use phone_feature::{Call, Facts, Failure, Key, Millis, Now, Order, Sentence, Session, TapEnd};
use phone_install::phone_signed::{OwnFonso, OwnName, Place, ThisComputer};
use phone_install::{
    Action, Age, ApplyId, AskId, Asked, Call as TheirCall, ComputerName, Ended, Event as Its,
    Install as Rules, Now as TheirNow, Page, Reply, State, Text, UnderWay,
};

use super::{Ordered, Turn, session_of};

/// The question what became of a request. It's the only one that needs no open sheet.
const STATUS: &str = "catalog.review_status";

const SIGNED: &str = "signed-";

/// Where the requests without a last word are kept, all together: a new core can only ask for a key that it knows.
pub(super) fn kept() -> Key {
    Key::lasting("requests")
}

/// Where the signed permissions of a request are kept. They are as good as the permissions themselves, so they don't lie beside the record.
fn signed(request: &str) -> Key {
    Key::sealed(format!("{SIGNED}{request}"))
}

/// The name of the request whose signed permissions lie under this key.
pub(super) fn signed_in(key: &Key) -> Option<&str> {
    let request = key.name.strip_prefix(SIGNED)?;
    (*key == signed(request)).then_some(request)
}

/// The rules, and what they needn't know.
#[derive(Debug, Default)]
pub(super) struct Installing {
    /// `None` until it's known what was asked for before the app has ended.
    rules: Option<Rules>,
    /// What is written down of each request, by its key.
    records: BTreeMap<String, String>,
    /// Those that have signed permissions, by their keys.
    signed: BTreeSet<String>,
    questions: Vec<Question>,
    /// A sheet that is to be opened.
    waits: Option<Asked>,
    /// The program or the comparison that came last.
    text: Option<Arc<Text>>,
}

/// A question that is out.
#[derive(Debug)]
struct Question {
    id: AskId,
    session: Session,
    computer: String,
    asked: Millis,
    is_status: bool,
}

fn time(now: Now, facts: &Facts) -> TheirNow {
    let lasting = facts.lasting(now);
    let Now { steady, real } = now;
    TheirNow {
        steady,
        real,
        lasting,
    }
}

fn call(its: TheirCall) -> Call {
    Call {
        service: its.service,
        operation: its.operation,
        params: its.params,
    }
}

/// How old an answer is. The rules want to know by how much the computer's clock is ahead of the time of day here, and the facts have
/// it against the steady clock.
fn age(asked: Millis, computer: &str, facts: &Facts, now: Now) -> Age {
    let its = facts.computer_with_key(&computer.into());
    let ahead = its.and_then(|its| its.clock_ahead);
    Age {
        asked,
        clock_ahead: ahead.map(|ahead| ahead.saturating_sub(now.real - now.steady)),
    }
}

/// What became of a request.
pub(super) fn ended(id: ApplyId, end: TapEnd) -> Its {
    let end = match end {
        TapEnd::Done(body) => Ended::Answered(body),
        TapEnd::Refused { code, detail, .. } => Ended::Refused { code, detail },
        TapEnd::NotSent => Ended::NotSent,
        TapEnd::NotStored { .. } => Ended::NotStored,
        TapEnd::MayHaveRun => Ended::NotKnown,
    };
    Its::Ended(id, end)
}

/// What nobody knows the end of yet.
fn open(rules: &Rules) -> Vec<Asked> {
    let requests = rules.under_way().filter(|its| its.is_installing);
    requests.map(|its| its.asked).collect()
}

impl Installing {
    /// The names of the paired computers for the rules. Their ids are their keys.
    pub fn computers(told: &[Told]) -> Its {
        let names = told.iter().map(|its| ComputerName {
            id: its.key.as_str().to_owned(),
            name: its.name.to_string(),
        });
        Its::Computers(names.collect())
    }

    /// What this phone knows for a signature at each computer, and its own names for everything that a permission can name.
    pub fn signing(facts: &Facts) -> Vec<Its> {
        let own_names = facts.computers.iter().filter_map(|its| {
            Some(OwnName {
                machine_id: its.machine.as_deref()?.to_owned(),
                name: its.name.name.to_string(),
            })
        });
        let own_names: Vec<OwnName> = own_names.collect();
        let own_fonsos = facts.fonsos.iter().filter_map(|its| {
            Some(OwnFonso {
                agent_id: its.id.as_str().to_owned(),
                name: its.name_at_home.as_deref()?.to_owned(),
            })
        });
        let own_fonsos: Vec<OwnFonso> = own_fonsos.collect();
        let computers = facts.computers.iter().map(|its| {
            let this = its.machine.as_deref().map(str::to_owned);
            Its::Signing {
                computer: its.key.as_str().to_owned(),
                place: Box::new(Place {
                    this_computer: this.map_or(ThisComputer::NotKnown, ThisComputer::Known),
                    // Nothing here is for a vault.
                    this_vault: None,
                    own_names: own_names.clone(),
                    own_fonsos: own_fonsos.clone(),
                }),
                signing: its.signing.clone(),
            }
        });
        computers.collect()
    }

    /// Begins with what was kept.
    pub fn begins(&mut self, records: Option<&[u8]>, turn: &mut Turn<'_>) {
        let records = records.and_then(|records| serde_json::from_slice(records).ok());
        self.records = records.unwrap_or_default();
        let all = self.records.clone().into_iter().collect();
        let (rules, actions) = Rules::start(all, time(turn.now, turn.facts));
        self.rules = Some(rules);
        for action in actions {
            // Those that are too old to ask about are forgotten, and nothing else happens here.
            self.does(action, turn);
        }
    }

    /// The sheet to open as soon as that's possible, or none.
    pub fn opens(&mut self, asked: Option<Asked>) {
        self.waits = asked;
    }

    pub fn waiting(&mut self) -> Option<Asked> {
        self.waits.take()
    }

    /// Gives an event to the rules, and puts what they want into orders of the core. Returns whether a request was open before and is
    /// done now. Now and then that's also said of one that was given up, and then the lists are read once more than needed.
    pub fn tells(&mut self, event: Its, turn: &mut Turn<'_>) -> bool {
        let Some(rules) = &self.rules else {
            return false;
        };
        let before = open(rules);
        if matches!(event, Its::Open(_) | Its::Close) {
            self.leaves_the_sheet(turn);
        }
        let mut events = VecDeque::from([event]);
        while let Some(event) = events.pop_front() {
            let Some(rules) = &mut self.rules else { break };
            for action in rules.handle(event, time(turn.now, turn.facts)) {
                events.extend(self.does(action, turn));
            }
        }
        let is_done = |asked: &Asked| {
            let mut requests = self.under_way();
            let its = requests.find(|its| its.asked == *asked);
            its.is_none_or(|its| matches!(its.state, State::Saved(_)))
        };
        before.iter().any(is_done)
    }

    /// The rules wait for no answer that belongs to a sheet which goes.
    fn leaves_the_sheet(&mut self, turn: &mut Turn<'_>) {
        let gone = self.questions.extract_if(.., |its| !its.is_status);
        for question in gone {
            turn.forgets(&Ordered::Question(question.id));
        }
    }

    /// Does what the rules want. What is over at once comes back as an event.
    fn does(&mut self, action: Action, turn: &mut Turn<'_>) -> Option<Its> {
        match action {
            Action::Ask {
                id,
                call: its,
                time,
            } => {
                let asked = turn.now.steady;
                let Some(session) = session_of(turn.facts, &its.computer.as_str().into()) else {
                    let age = age(asked, &its.computer, turn.facts, turn.now);
                    return Some(Its::Answered(id, Reply::NoAnswer, age));
                };
                self.questions.push(Question {
                    id,
                    session,
                    computer: its.computer.clone(),
                    asked,
                    is_status: its.operation == STATUS,
                });
                let number = turn.numbers.give(Ordered::Question(id));
                turn.orders.push(Order::Ask {
                    number,
                    session,
                    call: call(its),
                    patience: time,
                });
                None
            }
            Action::Sign { id, bytes } => {
                let number = turn.numbers.give(Ordered::Sign(id));
                turn.orders.push(Order::Sign {
                    number,
                    bytes: bytes.0,
                    sentence: Sentence::InstallsWithPermissions,
                });
                None
            }
            Action::EndSign(id) => {
                turn.forgets(&Ordered::Sign(id));
                None
            }
            Action::Keep {
                key,
                record,
                signed: its,
            } => {
                self.records.insert(key.clone(), record.0);
                self.keeps(turn);
                // Behind the record, because an app that ends between the two leaves something that is found and deleted again. A lost
                // signature is one that nobody can open.
                if let Some(its) = its {
                    self.signed.insert(key.clone());
                    turn.orders.push(Order::Keep {
                        key: signed(&key),
                        about: None,
                        value: Some(its.0.into_bytes()),
                    });
                }
                // The request may leave at once: it stands behind this order, and the core sends it only when this was written. If it
                // wasn't, the end of the request says that it never left.
                Some(Its::Kept(key))
            }
            Action::Forget(key) => {
                if self.signed.remove(&key) {
                    turn.orders.push(Order::Keep {
                        key: signed(&key),
                        about: None,
                        value: None,
                    });
                }
                if self.records.remove(&key).is_some() {
                    self.keeps(turn);
                }
                None
            }
            Action::FindSigned(key) => {
                turn.orders.push(Order::Find(signed(&key)));
                self.signed.insert(key);
                None
            }
            Action::Apply {
                id,
                call: its,
                until,
            } => {
                let computer = turn.facts.computer_with_key(&its.computer.as_str().into());
                let Some(computer) = computer.map(|computer| computer.id) else {
                    return Some(Its::Ended(id, Ended::NotSent));
                };
                let number = turn.numbers.give(Ordered::Request(id));
                turn.taps(number, computer, call(its), Some(until));
                None
            }
            Action::ShowText(text) => {
                self.text = Some(Arc::new(*text));
                None
            }
        }
    }

    fn keeps(&self, turn: &mut Turn<'_>) {
        // There's nothing in it that JSON can't hold.
        let value = (!self.records.is_empty()).then(|| serde_json::to_vec(&self.records));
        turn.orders.push(Order::Keep {
            key: kept(),
            // Requests of several computers lie together. When one is unpaired, the rules forget its requests by themselves.
            about: None,
            value: value.and_then(Result::ok),
        });
    }

    /// A session is over. Its questions end before the rules hear of the next one, because after "no answer" they ask again only when a
    /// computer comes back.
    pub fn lost_with(&mut self, session: Session) -> Vec<Its> {
        let lost = self.questions.extract_if(.., |its| its.session == session);
        let lost = lost.map(|its| {
            let age = Age {
                asked: its.asked,
                clock_ahead: None,
            };
            Its::Answered(its.id, Reply::NoAnswer, age)
        });
        lost.collect()
    }

    /// `None` for a question that has ended already with its session.
    pub fn answered(
        &mut self,
        id: AskId,
        result: Result<Vec<u8>, Failure>,
        facts: &Facts,
        now: Now,
    ) -> Option<Its> {
        let at = self.questions.iter().position(|its| its.id == id)?;
        let its = self.questions.swap_remove(at);
        let reply = match result {
            Ok(body) => Reply::Answered(body),
            Err(Failure::Refused { code, detail, .. }) => Reply::Refused { code, detail },
            Err(Failure::TooSlow | Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {
                Reply::NoAnswer
            }
        };
        let age = age(its.asked, &its.computer, facts, now);
        Some(Its::Answered(id, reply, age))
    }

    pub fn page(&self) -> Option<Page> {
        self.rules.as_ref()?.page()
    }

    /// The text that this sheet shows, once it's there.
    pub fn text(&self, sheet: Option<&Page>) -> Option<Arc<Text>> {
        let shown = sheet?.text.as_ref()?;
        self.text.clone().filter(|text| text.id == shown.id)
    }

    pub fn under_way(&self) -> impl Iterator<Item = UnderWay> + '_ {
        self.rules.iter().flat_map(Rules::under_way)
    }

    /// Every package for which somebody has asked and hasn't seen the end.
    pub fn about(&self) -> Vec<Asked> {
        let mut all: Vec<Asked> = Vec::new();
        for its in self.under_way() {
            let is_same =
                |known: &Asked| (&known.kind, &known.name) == (&its.asked.kind, &its.asked.name);
            if !all.iter().any(is_same) {
                all.push(its.asked);
            }
        }
        all
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.rules.as_ref()?.wake_at()
    }
}
