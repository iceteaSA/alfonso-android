//! A hire on its way to its computer. It's the one change here that goes again by itself after a lost answer, also at the next start
//! of the app: always with the same bytes, so that the computer recognizes it and hires only one Fonso.
//!
//! After each answer, `phone-hiring` says what is known about the key ([`Standing`]): nobody was hired under it, somebody may have
//! been, somebody surely was, or the computer has said its last word. That rule stands only there. This part has the line on the
//! storage, the sends, and the pauses between them.
//!
//! | After | |
//! |---|---|
//! | the press | the line is written, and only then the first byte leaves |
//! | no answer | the same bytes again after 5, 15 and 45 seconds, while the app is in front. Then the person decides |
//! | a send that surely didn't run | the same, and it costs none of the three |
//! | any other answer | nothing goes by itself |
//! | the person has seen an end, and nobody can have been hired without the phone knowing it | the line is deleted |
//! | the app has ended before that | the line is found at the next start, and the same bytes go out once more |
//!
//! The last one needs nobody's yes, because the person has said it already to exactly this. If the hire was made, the computer only
//! repeats its answer.

use std::fmt;
use std::sync::Arc;

use phone_hiring::{Heard, HireFacts, HireNow, HireRequest, Stage, Standing};
use serde::{Deserialize, Serialize};

use crate::ends::{Done, End, Refused, Reply, Why};
use crate::events::{
    Action, Answer, Call, ChangeId, CommandId, ComputerId, Millis, Outcome, StorageTrouble,
};
use crate::lanes::Order;
use crate::limits::{
    FINDING, HIRE_LIFE, HIRE_PAUSES, HIRE_SEND, LONGEST_HIRE_PAUSE, REPORT, STORING, growing,
};
use crate::turn::Turn;

/// A hire that the person has pressed for, made by the page of the form.
#[derive(Clone, PartialEq, Eq)]
pub struct Hire {
    /// The key, which stands in the parameters, too.
    pub key: String,
    /// The computer that hires.
    pub computer: ComputerId,
    /// The parameters: a JSON object. The same bytes go each time.
    pub params: String,
    /// What the form knows about earlier sends with this key.
    pub standing: Standing,
    /// The hire that this one takes the place of.
    pub instead_of: Option<String>,
}

/// The line of a hire. **It's to be sealed:** it holds the person's own words.
#[derive(Clone, PartialEq, Eq)]
pub struct HireLine {
    /// The key. There's one line for each.
    pub key: String,
    /// The computer that hires.
    pub computer: ComputerId,
    /// The rest.
    pub content: String,
}

/// Without the parameters, which hold the person's own words.
impl fmt::Debug for Hire {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Hire({} at {:?}, {} bytes, {:?}, instead of {:?})",
            self.key,
            self.computer,
            self.params.len(),
            self.standing,
            self.instead_of
        )
    }
}

/// Without the content.
impl fmt::Debug for HireLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let length = self.content.len();
        write!(
            f,
            "HireLine({} at {:?}, {length} bytes)",
            self.key, self.computer
        )
    }
}

/// What stands in the line.
#[derive(Serialize, Deserialize)]
struct Kept {
    params: String,
    /// The Fonso, once the computer has named it.
    fonso: Option<String>,
    /// When the person has pressed, in Unix milliseconds.
    since: Millis,
}

/// All hires that aren't over.
#[derive(Debug, Default)]
pub(crate) struct Hires {
    list: Vec<Open>,
    /// The hires that came before the lines from before the start. `None` once they are known.
    early: Early,
    in_front: bool,
    /// The computers that were unpaired before the lines were known. Those lines can still name them.
    gone_early: Vec<ComputerId>,
}

#[derive(Debug)]
enum Early {
    /// Each with its command, whether it was given before, and the moment until which it waits.
    Wait(Vec<(CommandId, bool, Hire, Millis)>),
    Over,
}

impl Default for Early {
    fn default() -> Self {
        Self::Wait(Vec::new())
    }
}

#[derive(Debug)]
struct Open {
    hire: Hire,
    facts: Arc<HireFacts>,
    since: Millis,
    step: Step,
    /// So many repeats have gone out by themselves since the person has last pressed something.
    repeats: usize,
    /// So many sends in a row surely didn't run.
    vain: u32,
    /// The first send after a press goes at once, wherever the app is by then.
    is_pressed: bool,
    /// What the pages have heard last.
    told: Option<HireNow>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Step {
    /// Its line is being written for this command. The storage has to say so before this moment.
    Storing(CommandId, Millis),
    /// It goes at this moment, or as soon as it can.
    Waits(Millis),
    /// It's out. After this moment it counts as lost, whatever is reported.
    Out(ChangeId, Millis),
    /// The person decides.
    Rests(Heard),
}

impl Hires {
    // What the person does.

    pub fn hire(&mut self, id: CommandId, again: bool, hire: Hire, turn: &mut Turn) {
        if let Early::Wait(early) = &mut self.early {
            let until = turn.after(FINDING);
            return early.push((id, again, hire, until));
        }
        if let Some(open) = self.find(&hire.key) {
            match &open.step {
                Step::Storing(..) => {}
                // It's the same press, or one more with the same words.
                Step::Waits(_) | Step::Out(..) => {}
                Step::Rests(_) if !again => open.is_pressed(turn),
                Step::Rests(_) => {}
            }
            if !matches!(&open.step, Step::Storing(own, _) if *own == id) {
                turn.act(Action::Reply(Reply {
                    id,
                    end: End::Done(Done::Kept),
                }));
            }
            // Its line is on the storage, and the pages may not know yet how it stands.
            open.told = None;
            return;
        }
        if again {
            // Without a line surely nothing of it has gone out, and the person decides again.
            let end = End::NotSent;
            return turn.act(Action::Reply(Reply { id, end }));
        }
        let mut open = Open::new(hire, turn.now.lasting);
        open.step = Step::Storing(id, turn.after(STORING));
        let instead_of = open.hire.instead_of.clone();
        if let Some(old) = &instead_of {
            // Its bytes never go out again. If one of them is still out, nobody waits for its end.
            self.list.retain(|open| open.hire.key != *old);
        }
        turn.act(Action::StoreHire {
            id,
            line: open.line(),
            instead_of,
        });
        self.list.push(open);
    }

    pub fn try_again(&mut self, key: &str, turn: &Turn) {
        if let Some(open) = self.find(key)
            && matches!(open.step, Step::Rests(_))
            && !open.hire.standing.needs_another_key()
        {
            open.is_pressed(turn);
        }
    }

    /// The person has seen how it stands. The line goes when nobody needs its key any more. As long as somebody may have been hired
    /// under it, only this key can find that out, so it stays and asks once more at the next start.
    pub fn seen(&mut self, key: &str, turn: &mut Turn) {
        let is_over = |open: &Open| {
            open.hire.key == key
                && matches!(open.step, Step::Rests(_))
                && matches!(open.hire.standing, Standing::Free | Standing::Settled)
        };
        if self.list.iter().any(is_over) {
            self.list.retain(|open| !is_over(open));
            turn.act(Action::DeleteHire(key.to_owned()));
        }
    }

    pub fn in_front(&mut self, in_front: bool) {
        self.in_front = in_front;
    }

    // What the storage and the computers say.

    /// The lines from before the start are known.
    pub fn found(&mut self, lines: Vec<HireLine>, turn: &mut Turn) {
        let Early::Wait(early) = std::mem::replace(&mut self.early, Early::Over) else {
            return;
        };
        for line in lines {
            let kept: Option<Kept> = serde_json::from_str(&line.content).ok();
            // Somebody may have set the clock back meanwhile. Then it counts as new.
            let kept = kept.filter(|kept| {
                turn.now.lasting.saturating_sub(kept.since) < HIRE_LIFE
                    && !self.gone_early.contains(&line.computer)
            });
            let Some(kept) = kept else {
                // The person has pressed so long ago that a new Fonso would be a surprise. Or nobody can read what it was.
                turn.act(Action::DeleteHire(line.key));
                continue;
            };
            let hire = Hire {
                key: line.key,
                computer: line.computer,
                params: kept.params,
                // It may have gone out just before the app ended.
                standing: kept.fonso.map_or(Standing::MayHaveHired, Standing::Exists),
                instead_of: None,
            };
            let mut open = Open::new(hire, kept.since);
            open.is_pressed = false;
            open.step = Step::Waits(turn.now.steady);
            self.list.push(open);
        }
        for (id, again, hire, _) in early {
            self.hire(id, again, hire, turn);
        }
    }

    pub fn stored(&mut self, id: CommandId, turn: &mut Turn) {
        if let Some(open) = self.storing(id) {
            open.step = Step::Waits(turn.now.steady);
            turn.act(Action::Reply(Reply {
                id,
                end: End::Done(Done::Kept),
            }));
        }
    }

    pub fn not_stored(&mut self, id: CommandId, trouble: StorageTrouble, turn: &mut Turn) {
        let Some(open) = self.storing(id) else {
            return;
        };
        let full = trouble == StorageTrouble::Full;
        open.step = Step::Rests(Heard::DidNotRun);
        open.tells(Stage::NotStored { full }, turn);
        let key = open.hire.key.clone();
        self.list.retain(|open| open.hire.key != key);
        let why = match full {
            true => Why::StorageFull,
            false => Why::Storage,
        };
        turn.act(Action::Reply(Reply {
            id,
            end: End::Refused(Refused::from(why)),
        }));
    }

    pub fn session_up(&mut self, computer: ComputerId, turn: &Turn) {
        for open in self.of(computer) {
            if open.vain > 0
                && let Step::Waits(at) = &mut open.step
            {
                open.vain = 0;
                *at = turn.now.steady;
            }
        }
    }

    /// Nobody can ask this computer any more.
    pub fn unpaired(&mut self, computer: ComputerId, turn: &mut Turn) {
        for open in self.of(computer) {
            if let Step::Storing(id, _) = open.step {
                let end = End::NotSent;
                turn.act(Action::Reply(Reply { id, end }));
            }
            turn.act(Action::DeleteHire(open.hire.key.clone()));
        }
        self.list.retain(|open| open.hire.computer != computer);
        if let Early::Wait(early) = &mut self.early {
            self.gone_early.push(computer);
            early.retain(|(id, _, hire, _)| {
                let is_its = hire.computer == computer;
                if is_its {
                    let end = End::NotSent;
                    turn.act(Action::Reply(Reply { id: *id, end }));
                }
                !is_its
            });
        }
    }

    /// A send has ended. Nothing happens if it wasn't one of these.
    pub fn ended(&mut self, change: ChangeId, outcome: &Outcome, turn: &mut Turn) {
        let is_it = |open: &&mut Open| matches!(open.step, Step::Out(own, _) if own == change);
        if let Some(open) = self.list.iter_mut().find(is_it) {
            open.ended(outcome, turn);
        }
    }

    /// Does everything that can be done now. A second call at the same moment finds nothing.
    pub fn go_on(&mut self, is_here: impl Fn(ComputerId) -> bool, turn: &mut Turn) {
        if let Early::Wait(early) = &mut self.early {
            early.retain(|(id, again, _, until)| {
                let is_late = turn.is_overdue(*until);
                if is_late {
                    // Nobody says any more whether there's a line of it.
                    let end = match again {
                        true => End::MaybeArrived {
                            looked: false,
                            word: None,
                        },
                        false => End::NotSent,
                    };
                    turn.act(Action::Reply(Reply { id: *id, end }));
                }
                !is_late
            });
        }
        let mut given_up = Vec::new();
        for open in &mut self.list {
            if let Step::Storing(id, until) = open.step
                && turn.is_overdue(until)
            {
                given_up.push(open.hire.key.clone());
                // It may still be written, so it's deleted after that.
                turn.act(Action::DeleteHire(open.hire.key.clone()));
                open.tells(Stage::NotStored { full: false }, turn);
                let end = End::Refused(Why::Storage.into());
                turn.act(Action::Reply(Reply { id, end }));
                continue;
            }
            open.go_on(is_here(open.hire.computer), self.in_front, turn);
        }
        self.list.retain(|open| !given_up.contains(&open.hire.key));
    }

    fn find(&mut self, key: &str) -> Option<&mut Open> {
        self.list.iter_mut().find(|open| open.hire.key == key)
    }

    fn storing(&mut self, id: CommandId) -> Option<&mut Open> {
        let mut list = self.list.iter_mut();
        list.find(|open| matches!(open.step, Step::Storing(own, _) if own == id))
    }

    fn of(&mut self, computer: ComputerId) -> impl Iterator<Item = &mut Open> {
        (self.list.iter_mut()).filter(move |open| open.hire.computer == computer)
    }
}

impl Open {
    fn new(hire: Hire, since: Millis) -> Self {
        Self {
            facts: Arc::new(HireFacts::read(&hire.params)),
            hire,
            since,
            step: Step::Waits(Millis::MIN),
            repeats: 0,
            vain: 0,
            is_pressed: true,
            told: None,
        }
    }

    fn line(&self) -> HireLine {
        let kept = Kept {
            params: self.hire.params.clone(),
            fonso: match &self.hire.standing {
                Standing::Exists(fonso) => Some(fonso.clone()),
                Standing::Free | Standing::MayHaveHired | Standing::Settled => None,
            },
            since: self.since,
        };
        HireLine {
            key: self.hire.key.clone(),
            computer: self.hire.computer,
            // It has only texts and a number, so it can always be written.
            content: serde_json::to_string(&kept).unwrap_or_default(),
        }
    }

    fn is_pressed(&mut self, turn: &Turn) {
        self.is_pressed = true;
        self.repeats = 0;
        self.vain = 0;
        self.step = Step::Waits(turn.now.steady);
    }

    fn ended(&mut self, outcome: &Outcome, turn: &mut Turn) {
        let heard = match outcome {
            Outcome::Ran(Answer::Body(body)) => Heard::read(body),
            Outcome::Ran(Answer::Refused { code, detail, .. }) => {
                Heard::refused(code, detail.as_deref())
            }
            Outcome::DidNotRun(_) => Heard::DidNotRun,
            Outcome::Unknown => Heard::NoAnswer,
            // The computer would send the same long answer once more.
            Outcome::LeftOut => Heard::Unreadable { fonso: None },
        };
        let before = std::mem::take(&mut self.hire.standing);
        let had_a_fonso = matches!(before, Standing::Exists(_));
        self.hire.standing = before.after(&heard);
        if !had_a_fonso && matches!(self.hire.standing, Standing::Exists(_)) {
            // The next start has to know it: no refusal can unsay that somebody is there.
            turn.act(Action::KeepHire(self.line()));
        }
        self.is_pressed = false;
        self.step = match heard {
            Heard::DidNotRun => {
                self.vain += 1;
                Step::Waits(turn.after(growing(HIRE_PAUSES[0], LONGEST_HIRE_PAUSE, self.vain)))
            }
            Heard::NoAnswer if self.repeats < HIRE_PAUSES.len() => {
                let pause = HIRE_PAUSES[self.repeats];
                self.repeats += 1;
                Step::Waits(turn.after(pause))
            }
            heard => Step::Rests(heard),
        };
    }

    fn go_on(&mut self, is_here: bool, in_front: bool, turn: &mut Turn) {
        if let Step::Out(_, until) = self.step
            && turn.is_overdue(until)
        {
            self.ended(&Outcome::Unknown, turn);
        }
        if let Step::Waits(at) = self.step
            && is_here
            && (in_front || self.is_pressed)
            && turn.has_come(at)
        {
            self.sends(turn);
        }
        let stage = match &self.step {
            // The person hears of it when the line is there.
            Step::Storing(..) => return,
            Step::Waits(_) | Step::Out(..) => Stage::Hiring {
                waits_for_computer: !is_here && matches!(self.step, Step::Waits(_)),
            },
            Step::Rests(heard) => Stage::Rests(heard.clone()),
        };
        self.tells(stage, turn);
    }

    fn tells(&mut self, stage: Stage, turn: &mut Turn) {
        let now = HireNow {
            standing: self.hire.standing.clone(),
            stage,
        };
        if self.told.as_ref() != Some(&now) {
            self.told = Some(now.clone());
            turn.act(Action::Hire {
                key: self.hire.key.clone(),
                computer: self.hire.computer,
                facts: Arc::clone(&self.facts),
                now,
            });
        }
    }

    /// Gives it to the library, always with the same bytes.
    fn sends(&mut self, turn: &mut Turn) {
        let change = turn.change_number();
        let until = turn.after(HIRE_SEND + REPORT);
        self.step = Step::Out(change, until);
        // It hasn't come, but the machine has to be woken for it.
        turn.has_come(until);
        turn.act(Action::Send {
            change,
            command: None,
            computer: self.hire.computer,
            order: Order::hire(&self.hire.key),
            call: Call {
                service: HireRequest::SERVICE,
                operation: HireRequest::OPERATION,
                params: self.hire.params.clone(),
            },
            time: HIRE_SEND,
        });
    }
}
