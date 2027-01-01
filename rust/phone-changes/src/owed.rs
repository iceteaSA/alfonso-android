//! Small things that a computer only has to hear some time: a notice that was read, a room that was read up to a post.
//!
//! The page shows each of them as done at once. Twice changes nothing, so a doubt is no trouble.
//!
//! One of them is not the person’s: which keys for alerts the phone has. It's of no use to a later session, because each
//! session reads the keys anew and makes its own. And it could do harm there: the phone keeps the keys in `alerts.db`, which
//! can be damaged and begun anew at any time. An old acknowledgement would then name keys that the phone doesn't have any
//! more, and nobody could open an alert that is sealed with one of them. So it's never written down, and it ends with its
//! session.
//!
//! The last one is where the person is. It ends with its session, too, and it's true only now. So it waits for none of the others,
//! whatever becomes of them, and it isn't owed any more after one send: who decides where the person is says it again in time.

use std::fmt;

use phone_wire::services::{CINGULATE, PREFRONTAL};
use phone_wire::{
    PRESENCE_REPORT, PersonIs, SENDER_KEY_ACK, SenderKeyRefusal, acknowledged_keys, person_is,
    read_sender_key_ack,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::NotGranted;
use crate::all_read::{AllRead, HowRead, Met};
use crate::ends::Refused;
use crate::events::{Action, Answer, Call, ChangeId, ComputerId, Millis, Outcome};
use crate::lanes::Order;
use crate::limits::{
    DAY, FIRST_REST, HERE_SEND, LONGEST_REST, OWED_LIFE, OWED_SEND, REPORT, growing,
};
use crate::reading::{Read, body, refusal};
use crate::turn::Turn;

/// Something that is owed to a computer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Owed {
    /// The person has read a notice.
    NoticeRead {
        /// The notice.
        notice: i64,
    },
    /// The person has read every notice of this computer that they could see, with one tap.
    NoticesRead(AllRead),
    /// The person has put a notice away.
    NoticeDismissed {
        /// The notice.
        notice: i64,
    },
    /// The person doesn't want to see notices like this one for a while.
    NoticeMuted {
        /// The notice.
        notice: i64,
        /// Which ones are like it.
        scope: MuteScope,
        /// For how long.
        time: MuteTime,
    },
    /// The person has read a room.
    RoomRead {
        /// The room.
        room: String,
        /// The number of the last event that they have read.
        through: u64,
    },
    /// The person has seen that a room has refused their post, and has settled it. The room lists it until it hears this.
    PostSettled {
        /// The room.
        room: String,
        /// The id under which the post was sent.
        post: String,
    },
    /// A vault has granted what this card asks for, and the card has to hear the person's yes, so that the Fonso goes on.
    ///
    /// It comes from a [`VaultYes`](crate::VaultYes) and is never given with an [`Event::Owe`](crate::Event::Owe).
    /// [`Changes::owed`](crate::Changes::owed) leaves it out, because the page of the card has its [`VaultState`].
    // Keep this variant for Android's store and DeleteOwed. SignedAnswers owns all retries.
    CardAllowed {
        /// The card's id.
        card: String,
        /// Which filing of it was answered.
        round: u64,
        /// The number of the person's command. After a start it's told by it whether the same one is given again.
        command: u64,
        /// The parameters of the answer, as a finished text.
        answer: CardAnswer,
        /// When the request ends, in Unix milliseconds.
        until: Millis,
        /// The requests that the vault has refused.
        left_out: Vec<NotGranted>,
    },
    /// The phone has these keys of the computer and can open alerts that were signed with them.
    ///
    /// Name exactly what `phone-alerts` has read back from its file. With an empty list, or with a `seal_key` that isn't a key,
    /// or with the secret of a key that isn't named, nothing is sent, and what was owed before stays. No page shows it, so [`Changes::owed`](crate::Changes::owed) leaves it out, and its end is an
    /// [`Action::KeysHeard`].
    #[serde(skip)]
    SenderKeys {
        /// Their short ids. They take the place of all that were acknowledged before.
        ids: Vec<String>,
        /// The public half of the phone's own key, if this computer takes it from the phone. It seals with that one from then on.
        seal_key: Option<String>,
        /// The ids of the secrets that the phone can use, for a computer that seals with one: the id of a key, and that of its secret. An
        /// id says nothing about the secret.
        secret_ids: Vec<(String, String)>,
    },
    /// Where the person is now, so that the computer knows whether to alert the phone.
    ///
    /// Name it only to a computer that has a session; without one, nothing happens. The newest takes the place of one that hasn't gone yet,
    /// and there's never a second one under way to the same computer. **Each is sent once.** Its end is an [`Action::HereHeard`]. No page
    /// shows it, so [`Changes::owed`](crate::Changes::owed) leaves it out.
    #[serde(skip)]
    Here {
        /// Where they are.
        person: PersonIs,
    },
}

/// The parameters of the answer to a card, as a finished text. [`Debug`](fmt::Debug) only says how long it is, because it holds
/// what the person has signed.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CardAnswer(pub String);

impl fmt::Debug for CardAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CardAnswer({} bytes)", self.0.len())
    }
}

/// What a computer has made of an [`Owed::SenderKeys`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeysHeard {
    /// It knows now.
    Taken {
        /// The key that it seals this phone's alerts with. For the app's record: when it's ever one that the phone doesn't
        /// have, nothing else says so. `None` when the answer couldn't be read.
        seal_with: Option<String>,
        /// The key of the phone that this acknowledgement has named. **Only with `seal_with` is it certain that the computer has
        /// taken it.**
        seal_key: Option<String>,
        /// The secrets that it has named. Without `seal_with`, the computer may still seal with others.
        secret_ids: Vec<(String, String)>,
    },
    /// It has refused, and what it knew before stands. It isn't sent again in this session. After an
    /// [`UnknownKey`](SenderKeyRefusal::UnknownKey) the keys have to be read once more.
    Refused(SenderKeyRefusal),
}

/// What has become of an [`Owed::Here`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HereHeard {
    /// The computer knows now.
    Taken,
    /// It has refused, with this code, and would refuse the next one, too.
    Refused(String),
    /// Nobody knows whether it has heard it, or it surely hasn't. The next one can go well.
    Lost,
}

/// Which notices are muted with one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum MuteScope {
    /// All of its sender.
    Sender,
    /// All of its kind.
    Kind,
}

/// For how long notices are muted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MuteTime {
    /// A day.
    Day,
    /// Seven days.
    Week,
    /// Until the person takes it back.
    Forever,
}

/// What a line is about. A computer is owed only one line for each, and the newest replaces the older one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Thing {
    Notice(i64),
    Notices,
    Mute(i64, MuteScope),
    Room(String),
    Post(String, String),
    Card(String, u64),
    SenderKeys,
    Here,
}

/// The line of an owed thing in the store.
#[derive(Clone, PartialEq, Eq)]
pub struct OwedLine {
    /// What it's about. A computer has only one line with this key.
    pub key: String,
    /// What is owed, as JSON.
    pub content: String,
    /// When the person did it, in Unix milliseconds.
    pub since: Millis,
}

/// Without the content, which can hold what the person has signed.
impl fmt::Debug for OwedLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { key, since, .. } = self;
        write!(
            f,
            "OwedLine({key}, {} bytes, since {since})",
            self.content.len()
        )
    }
}

/// Why something isn't owed any more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gone {
    /// The computer has it. The page goes on showing it as done until the computer's next list says it, too.
    Done(Owed),
    /// The computer has refused, with this code. The page shows what the computer said last. With an [`Owed::CardAllowed`] the
    /// code belongs into the app's record: a vault has granted something that the card doesn't take, so one of the three is
    /// wrong.
    Refused(Owed, String),
    /// It couldn't be sent for a week, or for as long as it would have meant anything.
    TooOld(Owed),
    /// The computer isn't paired any more.
    Unpaired(Owed),
    /// The line was about a use of a saved reset, and nobody has to know of it any more. See [`UseSavedReset`](crate::UseSavedReset).
    ResetSettled,
    /// The line was written by another version of the app and can't be read.
    Unreadable,
}

impl Thing {
    pub(crate) fn key(&self) -> String {
        match self {
            Self::Notice(id) => format!("notice:{id}"),
            Self::Notices => "notices".to_owned(),
            Self::Mute(id, MuteScope::Sender) => format!("mute:{id}:sender"),
            Self::Mute(id, MuteScope::Kind) => format!("mute:{id}:kind"),
            Self::Room(id) => format!("room:{id}"),
            Self::Post(room, post) => format!("post:{room}:{post}"),
            // The round stands before the id, because only the id can have a colon in it.
            Self::Card(card, round) => format!("card:{round}:{card}"),
            Self::SenderKeys => "sender keys".to_owned(),
            Self::Here => "here".to_owned(),
        }
    }
}

impl Owed {
    pub(crate) fn thing(&self) -> Thing {
        match self {
            Self::NoticeRead { notice } | Self::NoticeDismissed { notice } => {
                Thing::Notice(*notice)
            }
            Self::NoticesRead(_) => Thing::Notices,
            Self::NoticeMuted { notice, scope, .. } => Thing::Mute(*notice, *scope),
            Self::RoomRead { room, .. } => Thing::Room(room.clone()),
            Self::PostSettled { room, post } => Thing::Post(room.clone(), post.clone()),
            Self::CardAllowed { card, round, .. } => Thing::Card(card.clone(), *round),
            Self::SenderKeys { .. } => Thing::SenderKeys,
            Self::Here { .. } => Thing::Here,
        }
    }

    fn goes(&self) -> Goes {
        match self {
            Self::Here { .. } => Goes::Alone,
            _ => Goes::InTurn,
        }
    }

    /// Whether it means nothing to a computer without a session.
    pub(crate) fn is_only_true_now(&self) -> bool {
        self.goes() == Goes::Alone
    }

    /// Whether it's only good for the session in which it was owed. Then it isn't written down either.
    fn ends_with_the_session(&self) -> bool {
        matches!(self, Self::SenderKeys { .. } | Self::Here { .. })
    }

    /// The operation, and its parameters.
    pub(crate) fn call(&self) -> Call {
        let (operation, params) = match self {
            Self::SenderKeys {
                ids,
                seal_key,
                secret_ids,
            } => {
                return Call {
                    service: PREFRONTAL,
                    operation: SENDER_KEY_ACK,
                    // What can't be acknowledged is never owed.
                    params: acknowledged_keys(ids, seal_key.as_deref(), secret_ids)
                        .unwrap_or_default(),
                };
            }
            Self::Here { person } => {
                return Call {
                    service: CINGULATE,
                    operation: PRESENCE_REPORT,
                    params: person_is(person),
                };
            }
            Self::CardAllowed { answer, .. } => {
                return Call {
                    service: CINGULATE,
                    operation: "consent.answer",
                    params: answer.0.clone(),
                };
            }
            Self::NoticeRead { notice } => ("notice.read", json!({ "noticeId": notice })),
            Self::NoticesRead(all) => ("notice.read", all.params()),
            Self::NoticeDismissed { notice } => ("notice.dismiss", json!({ "noticeId": notice })),
            Self::NoticeMuted {
                notice,
                scope,
                time,
            } => {
                let scope = match scope {
                    MuteScope::Sender => "sender",
                    MuteScope::Kind => "prefix",
                };
                let duration = match time {
                    MuteTime::Day => "1d",
                    MuteTime::Week => "7d",
                    MuteTime::Forever => "forever",
                };
                let params = json!({ "noticeId": notice, "scope": scope, "duration": duration });
                ("notice.mute", params)
            }
            Self::RoomRead { room, through } => (
                "rooms.mark_read",
                json!({ "roomId": room, "throughSeq": through }),
            ),
            Self::PostSettled { room, post } => (
                "rooms.dismiss_rejected",
                json!({ "roomId": room, "sendId": post }),
            ),
        };
        Call {
            service: PREFRONTAL,
            operation,
            params: params.to_string(),
        }
    }

    /// How long it's owed. The computer counts the time of a mute from the moment at which it hears of it, so a mute for
    /// one day would otherwise begin when that day is long over.
    fn life(&self) -> Millis {
        match self {
            Self::NoticeMuted {
                time: MuteTime::Day,
                ..
            } => DAY,
            _ => OWED_LIFE,
        }
    }

    /// Whether this says everything that the later one says. A notice that was put away was read, too, and somebody who
    /// has read a room up to a post has read what came before.
    fn covers(&self, later: &Self) -> bool {
        match (self, later) {
            (Self::NoticeRead { .. } | Self::NoticeDismissed { .. }, Self::NoticeRead { .. })
            | (Self::NoticeDismissed { .. }, Self::NoticeDismissed { .. }) => true,
            (Self::RoomRead { through, .. }, Self::RoomRead { through: later, .. }) => {
                through >= later
            }
            (Self::PostSettled { .. }, Self::PostSettled { .. }) => true,
            (Self::SenderKeys { .. }, Self::SenderKeys { .. })
            | (Self::Here { .. }, Self::Here { .. }) => self == later,
            // The time of a second mute begins anew.
            _ => false,
        }
    }

    /// Whether it can be sent as it is. Otherwise it waits for a page to say something about it.
    fn can_go(&self) -> bool {
        match self {
            Self::NoticesRead(all) => all.can_go(),
            _ => true,
        }
    }
}

/// What an owed thing waits for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Goes {
    /// For the one before it, whatever that was about.
    InTurn,
    /// Only for an earlier one about the same thing.
    Alone,
}

/// How an answer leaves an owed thing.
pub(crate) enum Heard {
    Done,
    Refused(String),
    /// It's still owed, but not before this wait is over.
    NotYet(Millis),
    /// It's still owed, and the computer may have trouble with everything.
    Lost,
}

impl Heard {
    fn of(outcome: &Outcome) -> Self {
        match outcome {
            Outcome::DidNotRun(_) | Outcome::Unknown => Self::Lost,
            // It has run. Should it have been refused, that stands in the computer's next list, as below.
            Outcome::LeftOut => Self::Done,
            // What the answer says stands in the computer's next list, too.
            Outcome::Ran(Answer::Body(bytes)) => {
                match body(bytes).and_then(Answer::refusal_in_the_body) {
                    Some(code) => Self::Refused(code),
                    None => Self::Done,
                }
            }
            Outcome::Ran(Answer::Refused { code, detail, .. }) => {
                match refusal(code, detail.as_deref(), &[]) {
                    Read::Refused {
                        wait: Some(wait), ..
                    } => Self::NotYet(wait),
                    Read::Refused { refused, .. } => Self::Refused(code_of(refused, code)),
                    _ => Self::Lost,
                }
            }
        }
    }
}

impl KeysHeard {
    /// The end of an acknowledgement. `None` when nobody has answered, so that it's still owed.
    ///
    /// **Every refusal ends it,** also one that names a wait: the next session sends an acknowledgement of its own, and some
    /// computers, such as those for tests, never accept any.
    fn of(outcome: &Outcome, owed: &Owed) -> Option<Self> {
        let (seal_key, secret_ids) = match owed {
            Owed::SenderKeys {
                seal_key,
                secret_ids,
                ..
            } => (seal_key.clone(), secret_ids.clone()),
            _ => (None, Vec::new()),
        };
        match outcome {
            Outcome::DidNotRun(_) | Outcome::Unknown => None,
            Outcome::LeftOut => Some(Self::Taken {
                seal_with: None,
                seal_key,
                secret_ids,
            }),
            Outcome::Ran(Answer::Refused { code, .. }) => Some(Self::Refused(code.clone().into())),
            Outcome::Ran(Answer::Body(bytes)) => {
                let refused = body(bytes).and_then(Answer::refusal_in_the_body);
                Some(match refused {
                    Some(code) => Self::Refused(code.into()),
                    None => Self::Taken {
                        seal_with: read_sender_key_ack(bytes).ok(),
                        seal_key,
                        secret_ids,
                    },
                })
            }
        }
    }
}

impl HereHeard {
    fn of(outcome: &Outcome) -> Self {
        let (code, detail) = match outcome {
            Outcome::DidNotRun(_) | Outcome::Unknown => return Self::Lost,
            Outcome::LeftOut => return Self::Taken,
            Outcome::Ran(Answer::Refused { code, detail, .. }) => (code.clone(), detail.as_deref()),
            Outcome::Ran(Answer::Body(bytes)) => {
                match body(bytes).and_then(Answer::refusal_in_the_body) {
                    Some(code) => (code, None),
                    // It has run, whatever its answer looks like.
                    None => return Self::Taken,
                }
            }
        };
        match refusal(&code, detail, &[]) {
            Read::Refused { wait: None, .. } => Self::Refused(code),
            // The service is busy or just starting.
            _ => Self::Lost,
        }
    }
}

fn code_of(refused: Refused, code: &str) -> String {
    refused.code().unwrap_or(code).to_owned()
}

/// Everything that one computer is owed.
#[derive(Debug)]
pub(crate) struct Debts {
    computer: ComputerId,
    /// The oldest first.
    list: Vec<Debt>,
    /// Nothing goes before this moment, because the last one was lost.
    rest: Option<Millis>,
    /// How many were lost in a row.
    lost: u32,
}

#[derive(Debug)]
struct Debt {
    owed: Owed,
    /// When the person did it, by the clock that also runs while the app doesn't.
    since: Millis,
    /// It isn't sent any more after this moment.
    until: Millis,
    /// Not before this moment, because the computer has named a wait.
    not_before: Option<Millis>,
    /// How often it was sent in vain. Those go last, so that one that never works doesn't hold up the others.
    vain: u32,
    step: Step,
    /// Its session has ended while it was out, and it was only good for that one. So its end means nothing any more.
    is_over: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Waits,
    Out {
        change: ChangeId,
        /// After this moment it counts as lost, whatever is reported.
        until: Millis,
        /// A newer one has taken its place on the way, so its end isn't the end of the newer one.
        replaced: bool,
        /// It went out in an earlier session, so its end says nothing about this one.
        is_of_before: bool,
    },
}

impl Debt {
    /// How it's written down.
    fn line(&self) -> OwedLine {
        OwedLine {
            key: self.owed.thing().key(),
            // It has only numbers, words and names of its own, so it can always be written.
            content: serde_json::to_string(&self.owed).unwrap_or_default(),
            since: self.since,
        }
    }

    /// It waits for its turn, and is of this sort.
    fn is_ready(&self, goes: Goes) -> bool {
        self.step == Step::Waits && self.owed.goes() == goes && self.owed.can_go()
    }

    /// Gives it to the library, which sends it when its turn has come.
    fn send(&mut self, computer: ComputerId, turn: &mut Turn) {
        let change = turn.change_number();
        let (order, time) = match self.owed.goes() {
            Goes::InTurn => (Order::SMALL_THINGS, OWED_SEND),
            Goes::Alone => (Order::WHERE_THE_PERSON_IS, HERE_SEND),
        };
        self.step = Step::Out {
            change,
            until: turn.after(time + REPORT),
            replaced: false,
            is_of_before: false,
        };
        turn.act(Action::Send {
            change,
            command: None,
            computer,
            order,
            call: self.owed.call(),
            time,
        });
    }
}

impl Debts {
    pub fn new(computer: ComputerId) -> Self {
        Self {
            computer,
            list: Vec::new(),
            rest: None,
            lost: 0,
        }
    }

    /// What the pages show as done.
    pub fn iter(&self) -> impl Iterator<Item = &Owed> {
        (self.list.iter().map(|debt| &debt.owed)).filter(|owed| !owed.ends_with_the_session())
    }

    /// Takes over a line from before the start.
    pub fn found(&mut self, line: OwedLine, owed: Option<Owed>, turn: &mut Turn) {
        let Some(owed) = owed else {
            return self.delete(line.key, Gone::Unreadable, turn);
        };
        // Somebody may have set the clock back meanwhile. So what is left is never more than there was at first.
        let life = owed.life();
        let age = turn.now.lasting.saturating_sub(line.since).max(0);
        self.list.push(Debt {
            until: turn.after(life.saturating_sub(age)),
            owed,
            since: line.since,
            not_before: None,
            vain: 0,
            step: Step::Waits,
            is_over: false,
        });
        self.numbers_are_old(turn);
    }

    /// Notices can have changed since a page has said which of them are still as the person saw them.
    fn numbers_are_old(&mut self, turn: &mut Turn) {
        for debt in &mut self.list {
            if let Owed::NoticesRead(all) = &mut debt.owed
                && all.numbers_are_old()
            {
                turn.act(Action::StoreOwed(self.computer, debt.line()));
            }
        }
    }

    /// The person has done something, or the phone has new keys.
    pub fn owe(&mut self, mut owed: Owed, turn: &mut Turn) {
        if matches!(owed, Owed::CardAllowed { .. }) {
            return;
        }
        if let Owed::SenderKeys {
            ids,
            seal_key,
            secret_ids,
        } = &owed
            && acknowledged_keys(ids, seal_key.as_deref(), secret_ids).is_none()
        {
            return;
        }
        if let Owed::NoticesRead(new) = &owed {
            match self.goes_on_reading_all(new, turn) {
                Some(new) => owed = Owed::NoticesRead(new),
                None => return,
            }
        }
        let thing = owed.thing();
        let until = turn.after(owed.life());
        let older = (self.list.iter_mut()).find(|debt| debt.owed.thing() == thing);
        let since = turn.now.lasting;
        let debt = match older {
            Some(older) if older.owed.covers(&owed) && !older.is_over => return,
            Some(older) => {
                older.owed = owed;
                older.since = since;
                older.until = until;
                older.not_before = None;
                older.vain = 0;
                older.is_over = false;
                if let Step::Out { replaced, .. } = &mut older.step {
                    *replaced = true;
                }
                older
            }
            None => {
                self.list.push(Debt {
                    owed,
                    since,
                    until,
                    not_before: None,
                    vain: 0,
                    step: Step::Waits,
                    is_over: false,
                });
                let Some(debt) = self.list.last_mut() else {
                    return;
                };
                debt
            }
        };
        if !debt.owed.ends_with_the_session() {
            turn.act(Action::StoreOwed(self.computer, debt.line()));
        }
    }

    /// The page has a word about all notices. What comes back is what is owed from now on, if this was a tap.
    fn goes_on_reading_all(&mut self, new: &AllRead, turn: &mut Turn) -> Option<AllRead> {
        let known = self
            .list
            .iter()
            .position(|debt| debt.owed.thing() == Thing::Notices);
        let Some((place, Owed::NoticesRead(all))) =
            known.map(|place| (place, &self.list[place].owed))
        else {
            return Some(new.clone()).filter(|new| new.how == HowRead::AtOnce);
        };
        match all.meets(new) {
            Met::Nothing => None,
            Met::New(both) => Some(both),
            Met::GoesOn(all) => {
                let debt = &mut self.list[place];
                debt.owed = Owed::NoticesRead(all);
                if let Step::Out { replaced, .. } = &mut debt.step {
                    *replaced = true;
                }
                let line = debt.line();
                turn.act(Action::StoreOwed(self.computer, line));
                None
            }
            Met::IsOver => {
                let owed = self.list.remove(place).owed;
                self.delete(owed.thing().key(), Gone::Done(owed), turn);
                None
            }
        }
    }

    /// An answer from the same computer shows that it is no longer losing every send.
    pub fn heard_from_computer(&mut self) {
        self.lost = 0;
    }

    pub fn session_up(&mut self, turn: &mut Turn) {
        self.rest = None;
        self.lost = 0;
        for debt in &mut self.list {
            debt.not_before = None;
        }
        self.numbers_are_old(turn);
    }

    /// The session has ended.
    pub fn session_down(&mut self) {
        self.list.retain_mut(|debt| {
            if !debt.owed.ends_with_the_session() {
                return true;
            }
            // One that is out keeps its line until the library has said what became of it.
            debt.is_over = true;
            match &mut debt.step {
                Step::Waits => false,
                Step::Out { is_of_before, .. } => {
                    *is_of_before = true;
                    true
                }
            }
        });
    }

    pub fn unpaired(&mut self, turn: &mut Turn) {
        for debt in std::mem::take(&mut self.list) {
            self.delete(debt.owed.thing().key(), Gone::Unpaired(debt.owed), turn);
        }
    }

    /// A send has ended. Nothing happens if it wasn't one of these.
    pub fn ended(&mut self, number: ChangeId, outcome: &Outcome, turn: &mut Turn) {
        let is_it = |debt: &Debt| matches!(debt.step, Step::Out { change, .. } if change == number);
        let Some(place) = self.list.iter().position(is_it) else {
            return;
        };
        if self.list[place].owed.is_only_true_now() {
            return self.here_has_ended(place, outcome, turn);
        }
        let debt = &mut self.list[place];
        let thing = debt.owed.thing();
        let was_replaced = matches!(debt.step, Step::Out { replaced: true, .. });
        debt.step = Step::Waits;
        let mut heard = if debt.owed.ends_with_the_session() {
            let answer = KeysHeard::of(outcome, &debt.owed);
            if debt.is_over || (answer.is_some() && !was_replaced) {
                let is_over = debt.is_over;
                self.list.remove(place);
                if let Some(heard) = answer.filter(|_| !is_over) {
                    self.lost = 0;
                    turn.act(Action::KeysHeard(self.computer, heard));
                }
                return;
            }
            answer.map_or(Heard::Lost, |_| Heard::Done)
        } else {
            Heard::of(outcome)
        };
        if !matches!(heard, Heard::Lost) {
            self.lost = 0;
        }
        if let Owed::NoticesRead(all) = &mut debt.owed
            && !was_replaced
        {
            let before = all.clone();
            let end = all.hears(heard, matches!(outcome, Outcome::Unknown));
            if *all != before && !matches!(end, Some(Heard::Done)) {
                turn.act(Action::StoreOwed(self.computer, debt.line()));
            }
            let Some(end) = end else {
                debt.vain = 0;
                return;
            };
            heard = end;
        }
        match heard {
            Heard::Done if !was_replaced => {
                let owed = self.list.remove(place).owed;
                self.delete(thing.key(), Gone::Done(owed), turn);
            }
            Heard::Refused(code) if !was_replaced => {
                let owed = self.list.remove(place).owed;
                self.delete(thing.key(), Gone::Refused(owed, code), turn);
            }
            Heard::Done | Heard::Refused(_) => {}
            Heard::NotYet(wait) => {
                debt.vain += 1;
                let wait = wait.max(growing(FIRST_REST, LONGEST_REST, debt.vain));
                debt.not_before = Some(turn.after(wait));
            }
            Heard::Lost => {
                debt.vain += 1;
                self.lost += 1;
                self.rest = Some(turn.after(growing(FIRST_REST, LONGEST_REST, self.lost)));
            }
        }
    }

    /// The computer has heard where the person is, or hasn't. A newer word that has waited for this goes now.
    fn here_has_ended(&mut self, place: usize, outcome: &Outcome, turn: &mut Turn) {
        let debt = &mut self.list[place];
        let (was_replaced, is_of_before) = match debt.step {
            Step::Waits => (false, false),
            Step::Out {
                replaced,
                is_of_before,
                ..
            } => (replaced, is_of_before),
        };
        debt.step = Step::Waits;
        let heard = HereHeard::of(outcome);
        // Whoever refuses one in this session refuses the newer one, too.
        let is_refused = matches!(heard, HereHeard::Refused(_)) && !is_of_before;
        if was_replaced && !debt.is_over && !is_refused {
            return;
        }
        self.list.remove(place);
        if !is_of_before {
            turn.act(Action::HereHeard(self.computer, heard));
        }
    }

    /// Deletes what is too old and sends what can go: where the person is, and one small thing after the other.
    ///
    /// The small ones wait here and not in the library, because after a lost answer the others rest, too, and what was given
    /// to the library can't be taken back.
    pub fn go_on(&mut self, is_here: bool, turn: &mut Turn) {
        let late = |debt: &Debt, turn: &mut Turn| match debt.step {
            Step::Out { change, until, .. } if turn.is_overdue(until) => Some(change),
            _ => None,
        };
        let late: Vec<ChangeId> = (self.list.iter())
            .filter_map(|debt| late(debt, turn))
            .collect();
        for change in late {
            self.ended(change, &Outcome::Unknown, turn);
        }
        let mut place = 0;
        while let Some(debt) = self.list.get(place) {
            // One that is out is looked at again at its end.
            if matches!(debt.step, Step::Out { .. }) || !turn.has_come(debt.until) {
                place += 1;
                continue;
            }
            let owed = self.list.remove(place).owed;
            let thing = owed.thing();
            self.delete(thing.key(), Gone::TooOld(owed), turn);
        }
        if !is_here {
            return;
        }
        let computer = self.computer;
        for debt in &mut self.list {
            if debt.is_ready(Goes::Alone) {
                debt.send(computer, turn);
            }
        }
        let mut small = (self.list.iter()).filter(|debt| debt.owed.goes() == Goes::InTurn);
        if small.any(|debt| debt.step != Step::Waits) {
            return;
        }
        if self.rest.is_some_and(|rest| !turn.has_come(rest)) {
            return;
        }
        self.rest = None;
        let next = (self.list.iter_mut())
            .filter(|debt| debt.is_ready(Goes::InTurn))
            .filter(|debt| debt.not_before.is_none_or(|at| turn.has_come(at)))
            .min_by_key(|debt| debt.vain);
        if let Some(debt) = next {
            debt.send(computer, turn);
        }
    }

    /// Has the line of something deleted that isn't owed any more. What never had a line just ends.
    fn delete(&self, key: String, gone: Gone, turn: &mut Turn) {
        let has_a_line = match &gone {
            Gone::Done(owed)
            | Gone::Refused(owed, _)
            | Gone::TooOld(owed)
            | Gone::Unpaired(owed) => !owed.ends_with_the_session(),
            Gone::ResetSettled | Gone::Unreadable => true,
        };
        if has_a_line {
            turn.act(Action::DeleteOwed {
                computer: self.computer,
                key,
                gone,
            });
        }
    }
}
