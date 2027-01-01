//! The table of all kinds of taps: one entry for each, and nothing about a kind stands anywhere else.

use phone_wire::OnAMove;
use phone_wire::services::{CINGULATE, INSULA, OCCIPITAL, PREFRONTAL};
use phone_wire::{SavedResetReply, Settles, USE_SAVED_RESET};
use serde_json::Value;
use serde_json::value::RawValue;

use crate::approve::Approve;
use crate::commands::{RunCommand, Unmute};
use crate::dnd::{ClearDnd, SetDnd};
use crate::ends::{Refused, Why};
use crate::events::{Answer, Call, CommandId, Millis};
use crate::feature::OfAFeature;
use crate::harness::{StartMove, StopMove};
use crate::lanes::Order;
use crate::limits::{FEATURE, RESET, REVOKE, RUN, STOP, TAP, Time};
use crate::plan::ApplyPlan;
use crate::publish_permission::PublishPermission;
use crate::questions::{AgainQuestion, AnswerQuestion, Clarify, Dismiss, KeepForLater, Photo};
use crate::reading::{PHOTOS_ARE_GONE, Read, Seen, body, refusal};
use crate::resets::UseSavedReset;
use crate::revoke::Revoke;
use crate::rooms::{self, AgreeToPost, CreateRoom, EndRoom, Invite, Leave, Remove};
use crate::stop::Stop;

/// What a request needs besides what the person chose.
#[derive(Clone, Debug)]
pub(crate) struct Stamp {
    /// The command, whose id is the same in each try.
    pub id: CommandId,
    /// The time of day of the tap, which is the same in each try, too.
    pub at: Millis,
    /// The ids that its photos have on the computer that it goes to, one for each.
    pub uploads: Vec<String>,
}

/// One entry of the table, for a kind of tap that holds a `T`.
pub(crate) struct Entry<T> {
    /// What the line on the disk calls it. It must never change, because an older version of the app may have written it.
    word: &'static str,
    service: &'static str,
    operation: &'static str,
    /// Which other changes it has to wait for.
    order: fn(&T) -> Order,
    /// Whether the thing goes along when its Fonso moves to another computer. Then the tap goes after it. Everything else
    /// stays where it is, and there a "not found" is the last word.
    goes_along: fn(&T) -> bool,
    /// The photos that have to be on the computer before it goes.
    photos: fn(&T) -> &[Photo],
    /// Whether the person can take it back as long as nothing of it has gone out.
    can_be_taken_back: bool,
    /// How long, and how often.
    time: Time,
    /// What to do when it's given again after a start of the core, and surely nothing of it has gone out.
    after_a_start: AfterAStart,
    /// How the parameters are made.
    params: fn(&T, &Stamp) -> Value,
    /// What the body of an answer means.
    read: fn(&T, &RawValue) -> Read,
    /// The codes of a refusal that settle a doubt about an earlier send, too, because that one would have been refused
    /// just the same.
    settles: &'static [&'static str],
    /// The codes that end it although the computer names a wait. With any other code it's tried again after that wait.
    ends_at_once: &'static [&'static str],
    /// What to do when nobody knows whether it was done.
    doubt: Doubt<T>,
}

/// What to do when nobody knows whether something was done.
enum Doubt<T> {
    /// The same once more, under the same id. It carries an id, or names exactly what it means, so twice does no harm.
    Again,
    /// Read the thing, and see how it stands.
    Look(Look<T>),
    /// The same once more, under the same id. The service keeps its answer under that id and gives it again, so it never runs twice.
    /// **After a start nothing goes again,** because by then the person doesn't wait for it any more. They are told that it may have
    /// run.
    Repeat(Codes),
    /// Nobody can find out, and a repeat could do it twice. The person is told that it may have run.
    SaySo,
    /// The page that it comes from reads the thing after each end, and shows how it stands. A look from here would read the same
    /// twice. Nothing goes a second time, and after a start nobody has to hear of it.
    ItsPageReads,
    /// It never goes a second time by itself. The person can do it again, and then it's the same request. Until its end is known, nothing
    /// else goes for the same thing, see `resets`.
    TheyRepeat,
}

/// The codes with which a service that keeps its answers says something about a send, and not about the thing.
struct Codes {
    /// Nothing ran because of this send. It's no word about an earlier one.
    nothing_ran: &'static [&'static str],
    /// The answer was lost on its way to the service that has passed it on.
    lost: &'static [&'static str],
}

/// How to see whether something was done.
struct Look<T> {
    operation: &'static str,
    params: fn(&T) -> Value,
    read: fn(&T, &Stamp, &[u8]) -> Seen,
    /// What to do when it isn't done.
    not_done: NotDone,
}

/// What to do when a look shows that something isn't done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NotDone {
    /// Send it once more, because twice does no harm.
    OnceMore,
    /// Say that it may have arrived. It could still be done later, and a second one would do it twice.
    SaySo,
}

/// What to do with a command that is given again after a start of the core, and that surely hasn't gone out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AfterAStart {
    /// It runs now.
    Runs,
    /// The person decides again. They answered to what they saw, or they waited for the end with open eyes.
    Asks,
}

/// What of an entry doesn't depend on what the person chose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rules {
    pub word: &'static str,
    pub time: Time,
    pub after_a_start: AfterAStart,
    pub doubt: AfterADoubt,
    pub can_be_taken_back: bool,
}

/// What of an entry has to be known about a doubt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AfterADoubt {
    Again,
    Repeat,
    Look(NotDone),
    SaySo,
    ItsPageReads,
    TheyRepeat,
}

impl<T> Entry<T> {
    const fn rules(&self) -> Rules {
        Rules {
            word: self.word,
            time: self.time,
            after_a_start: self.after_a_start,
            can_be_taken_back: self.can_be_taken_back,
            doubt: match &self.doubt {
                Doubt::Again => AfterADoubt::Again,
                Doubt::Repeat(_) => AfterADoubt::Repeat,
                Doubt::Look(look) => AfterADoubt::Look(look.not_done),
                Doubt::SaySo => AfterADoubt::SaySo,
                Doubt::ItsPageReads => AfterADoubt::ItsPageReads,
                Doubt::TheyRepeat => AfterADoubt::TheyRepeat,
            },
        }
    }

    fn call(&self, tap: &T, stamp: &Stamp, raw_params: Option<&str>) -> Call {
        Call {
            service: self.service,
            operation: self.operation,
            params: raw_params.map_or_else(|| (self.params)(tap, stamp).to_string(), str::to_owned),
        }
    }

    fn read(&self, tap: &T, answer: &Answer) -> Read {
        let read = match answer {
            Answer::Refused { code, .. } if self.says_nothing_ran(code) => Read::DidNotRun,
            Answer::Refused { code, .. } if self.says_it_is_lost(code) => Read::Lost,
            // The computer has asked somebody else who doesn't answer. So it may have been done, and it's no refusal by the way.
            Answer::Refused { code, detail, .. }
                if matches!(self.doubt, Doubt::TheyRepeat)
                    && SavedResetReply::refused(code, detail.as_deref()).settles()
                        == Settles::Not =>
            {
                Read::refused(Refused::with_code(code))
            }
            Answer::Refused { code, detail, .. } => {
                match refusal(code, detail.as_deref(), self.settles) {
                    Read::Refused {
                        refused, settles, ..
                    } if self.ends_at_once.contains(&code.as_str()) => Read::Refused {
                        refused,
                        settles,
                        wait: None,
                    },
                    read => read,
                }
            }
            Answer::Body(bytes) => match body(bytes) {
                Some(raw) => (self.read)(tap, raw),
                None => Read::Unclear(None),
            },
        };
        // The services say a refusal in both ways, and it means the same.
        let Read::Refused { refused, .. } = &read else {
            return read;
        };
        let code = refused.code().unwrap_or_default();
        if PHOTOS_ARE_GONE.contains(&code) && !(self.photos)(tap).is_empty() {
            return Read::WithoutPhotos(refused.clone());
        }
        match OnAMove::of(code) {
            // Nobody waits for a setting until the Fonso has arrived.
            Some(OnAMove::NoSettings) => Read::settled(Why::Moving.into()),
            // A refusal that brings the question along has found it.
            Some(word) if refused.question.is_none() && (self.goes_along)(tap) => {
                Read::OnAMove(word, refused.clone())
            }
            _ => read,
        }
    }

    fn says_nothing_ran(&self, code: &str) -> bool {
        matches!(&self.doubt, Doubt::Repeat(codes) if codes.nothing_ran.contains(&code))
    }

    fn says_it_is_lost(&self, code: &str) -> bool {
        matches!(&self.doubt, Doubt::Repeat(codes) if codes.lost.contains(&code))
    }

    fn look(&self, tap: &T) -> Option<Call> {
        let Doubt::Look(look) = &self.doubt else {
            return None;
        };
        Some(Call {
            service: self.service,
            operation: look.operation,
            params: (look.params)(tap).to_string(),
        })
    }

    fn see(&self, tap: &T, stamp: &Stamp, bytes: &[u8]) -> Seen {
        match &self.doubt {
            Doubt::Look(look) => (look.read)(tap, stamp, bytes),
            Doubt::Again
            | Doubt::Repeat(_)
            | Doubt::SaySo
            | Doubt::ItsPageReads
            | Doubt::TheyRepeat => Seen::Unclear,
        }
    }
}

/// Makes the types [`Tap`] and [`Kind`] from the table, and everything that needs the entry of a kind. So a kind without
/// an entry, or an entry without one of its fields, doesn't compile.
macro_rules! table {
    ($( $(#[$doc:meta])* $kind:ident($of:ty) = $entry:expr; )*) => {
        /// What the person has tapped.
        #[derive(Clone, Debug, PartialEq)]
        pub enum Tap {
            $( $(#[$doc])* $kind($of), )*
        }

        /// What a tap does, without what the person chose.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum Kind {
            $( $(#[$doc])* $kind, )*
        }

        impl Kind {
            /// All kinds.
            pub const ALL: &[Self] = &[$( Self::$kind, )*];

            pub(crate) fn rules(self) -> Rules {
                match self {
                    $( Self::$kind => {
                        const ENTRY: Entry<$of> = $entry;
                        ENTRY.rules()
                    } )*
                }
            }
        }

        impl Tap {
            /// What it does.
            pub fn kind(&self) -> Kind {
                match self {
                    $( Self::$kind(_) => Kind::$kind, )*
                }
            }

            /// The call that does it, as its entry makes it.
            fn call_of_its_entry(&self, stamp: &Stamp, raw_params: Option<&str>) -> Call {
                match self {
                    $( Self::$kind(tap) => {
                        const ENTRY: Entry<$of> = $entry;
                        ENTRY.call(tap, stamp, raw_params)
                    } )*
                }
            }

            /// Which other changes it has to wait for.
            pub(crate) fn order(&self) -> Order {
                match self {
                    $( Self::$kind(tap) => {
                        const ENTRY: Entry<$of> = $entry;
                        (ENTRY.order)(tap)
                    } )*
                }
            }

            /// Whether the thing that it's about goes along when its Fonso moves.
            pub(crate) fn goes_along(&self) -> bool {
                match self {
                    $( Self::$kind(tap) => {
                        const ENTRY: Entry<$of> = $entry;
                        (ENTRY.goes_along)(tap)
                    } )*
                }
            }

            /// The photos that have to be on the computer before it goes.
            pub(crate) fn photos(&self) -> &[Photo] {
                match self {
                    $( Self::$kind(tap) => {
                        const ENTRY: Entry<$of> = $entry;
                        (ENTRY.photos)(tap)
                    } )*
                }
            }

            /// What an answer to that call means.
            pub(crate) fn read(&self, answer: &Answer) -> Read {
                match self {
                    $( Self::$kind(tap) => {
                        const ENTRY: Entry<$of> = $entry;
                        ENTRY.read(tap, answer)
                    } )*
                }
            }

            /// The call that shows whether it was done, if there is one.
            pub(crate) fn look(&self) -> Option<Call> {
                match self {
                    $( Self::$kind(tap) => {
                        const ENTRY: Entry<$of> = $entry;
                        ENTRY.look(tap)
                    } )*
                }
            }

            /// What the body of the answer to that second call shows.
            pub(crate) fn see(&self, stamp: &Stamp, body: &[u8]) -> Seen {
                match self {
                    $( Self::$kind(tap) => {
                        const ENTRY: Entry<$of> = $entry;
                        ENTRY.see(tap, stamp, body)
                    } )*
                }
            }
        }
    };
}

table! {
    /// Answers a question: with one answer, or with the answers of a form.
    Answer(AnswerQuestion) = Entry {
        word: "ask.answer",
        service: PREFRONTAL,
        operation: "ask.persist_answer",
        order: |_| Order::Now,
        goes_along: |_| true,
        photos: |tap| &tap.photos,
        can_be_taken_back: true,
        time: TAP,
        after_a_start: AfterAStart::Asks,
        params: AnswerQuestion::params,
        read: AnswerQuestion::read,
        settles: &[],
        ends_at_once: &[],
        doubt: Doubt::Look(Look {
            operation: "ask.get",
            params: AnswerQuestion::look,
            read: AnswerQuestion::see,
            not_done: NotDone::OnceMore,
        }),
    };
    /// Asks the Fonso something about its question, which stays open.
    Clarify(Clarify) = Entry {
        word: "ask.clarify",
        service: PREFRONTAL,
        operation: "ask.request_clarification",
        order: |tap| Order::question(&tap.question),
        goes_along: |_| true,
        photos: |tap| &tap.photos,
        can_be_taken_back: true,
        time: TAP,
        after_a_start: AfterAStart::Runs,
        params: Clarify::params,
        read: Clarify::read,
        settles: &[],
        ends_at_once: &[],
        doubt: Doubt::Look(Look {
            operation: "ask.get",
            params: Clarify::look,
            read: Clarify::see,
            // A second one would put the same words into the thread twice.
            not_done: NotDone::SaySo,
        }),
    };
    /// Puts a question aside for later, or takes that back.
    KeepForLater(KeepForLater) = Entry {
        word: "ask.keep_for_later",
        service: PREFRONTAL,
        operation: "ask.keep_for_later",
        order: |tap| Order::question(&tap.question),
        goes_along: |_| true,
        photos: |_| &[],
        can_be_taken_back: false,
        time: TAP,
        after_a_start: AfterAStart::Runs,
        params: KeepForLater::params,
        read: KeepForLater::read,
        settles: &["ask_not_open", "ask_not_user_ask"],
        ends_at_once: &[],
        doubt: Doubt::Look(Look {
            operation: "ask.get",
            params: KeepForLater::look,
            read: KeepForLater::see,
            not_done: NotDone::OnceMore,
        }),
    };
    /// Closes a question without an answer.
    Dismiss(Dismiss) = Entry {
        word: "ask.dismiss",
        service: PREFRONTAL,
        // Only this one looks at the revision. A computer that doesn't know it refuses, and nothing happens.
        operation: "ask.resolve_user_ask_checked",
        order: |_| Order::Now,
        goes_along: |_| true,
        photos: |_| &[],
        can_be_taken_back: true,
        time: TAP,
        after_a_start: AfterAStart::Asks,
        params: Dismiss::params,
        read: Dismiss::read,
        settles: &[],
        ends_at_once: &[],
        doubt: Doubt::Look(Look {
            operation: "ask.get",
            params: Dismiss::look,
            read: Dismiss::see,
            not_done: NotDone::OnceMore,
        }),
    };
    /// Answers an approval, with a yes or a no.
    Approve(Approve) = Entry {
        word: "consent.answer",
        service: CINGULATE,
        operation: "consent.answer",
        order: |_| Order::Now,
        goes_along: |_| false,
        photos: |_| &[],
        can_be_taken_back: false,
        time: TAP,
        after_a_start: AfterAStart::Asks,
        params: Approve::params,
        read: Approve::read,
        settles: &[],
        ends_at_once: &[],
        // The page of the approval reads the card after a doubt, and then the person decides. A yes never goes a second
        // time by itself.
        doubt: Doubt::SaySo,
    };
    /// Stops the reply that a Fonso is writing.
    Stop(Stop) = Entry {
        word: "session.stop",
        service: OCCIPITAL,
        operation: "session.stop",
        order: |_| Order::Now,
        goes_along: |_| false,
        photos: |_| &[],
        can_be_taken_back: false,
        time: STOP,
        after_a_start: AfterAStart::Asks,
        params: Stop::params,
        read: Stop::read,
        settles: &["unsupported", "enqueue_not_authorized"],
        ends_at_once: &[],
        // It names one turn, so a repeat can't stop the next one.
        doubt: Doubt::Again,
    };
    /// Turns on do not disturb, or puts a Fonso to sleep.
    SetDnd(SetDnd) = Entry {
        word: "dnd.set",
        service: PREFRONTAL,
        operation: "dnd.set",
        order: |_| Order::DO_NOT_DISTURB,
        goes_along: |tap| tap.whom.is_one(),
        photos: |_| &[],
        can_be_taken_back: false,
        time: TAP,
        after_a_start: AfterAStart::Asks,
        params: SetDnd::params,
        read: SetDnd::read,
        settles: &[],
        ends_at_once: &[],
        doubt: Doubt::Look(Look {
            operation: "fleet.status",
            params: SetDnd::look,
            read: SetDnd::see,
            not_done: NotDone::OnceMore,
        }),
    };
    /// Turns off do not disturb, or wakes a Fonso.
    ClearDnd(ClearDnd) = Entry {
        word: "dnd.clear",
        service: PREFRONTAL,
        operation: "dnd.clear",
        order: |_| Order::DO_NOT_DISTURB,
        goes_along: |tap| tap.whom.is_one(),
        photos: |_| &[],
        can_be_taken_back: false,
        time: TAP,
        after_a_start: AfterAStart::Asks,
        params: ClearDnd::params,
        read: ClearDnd::read,
        settles: &[],
        ends_at_once: &[],
        doubt: Doubt::Look(Look {
            operation: "fleet.status",
            params: ClearDnd::look,
            read: ClearDnd::see,
            not_done: NotDone::OnceMore,
        }),
    };
    /// Creates a room.
    CreateRoom(CreateRoom) = Entry {
        word: "rooms.create",
        service: PREFRONTAL,
        operation: "rooms.create",
        order: |_| Order::NEW_ROOMS,
        goes_along: |_| false,
        photos: |_| &[],
        can_be_taken_back: false,
        time: TAP,
        after_a_start: AfterAStart::Runs,
        params: CreateRoom::params,
        read: CreateRoom::read,
        settles: &["title_empty", "title_too_long"],
        ends_at_once: &[rooms::NOT_READY],
        doubt: Doubt::Again,
    };
    /// Invites a Fonso into a room.
    Invite(Invite) = Entry {
        word: "rooms.invite",
        service: PREFRONTAL,
        operation: "rooms.invite",
        order: |tap| Order::room(&tap.room),
        goes_along: |_| false,
        photos: |_| &[],
        can_be_taken_back: false,
        time: TAP,
        after_a_start: AfterAStart::Runs,
        params: Invite::params,
        read: Invite::read,
        settles: &[],
        ends_at_once: &[],
        doubt: Doubt::Again,
    };
    /// Removes a Fonso from a room.
    Remove(Remove) = Entry {
        word: "rooms.remove",
        service: PREFRONTAL,
        operation: "rooms.remove",
        order: |tap| Order::room(&tap.room),
        goes_along: |_| false,
        photos: |_| &[],
        can_be_taken_back: false,
        time: TAP,
        after_a_start: AfterAStart::Runs,
        params: Remove::params,
        read: Remove::read,
        settles: &[],
        ends_at_once: &[],
        doubt: Doubt::Again,
    };
    /// Leaves a room.
    Leave(Leave) = Entry {
        word: "rooms.leave",
        service: PREFRONTAL,
        operation: "rooms.leave",
        order: |tap| Order::room(&tap.room),
        goes_along: |_| false,
        photos: |_| &[],
        can_be_taken_back: false,
        time: TAP,
        after_a_start: AfterAStart::Runs,
        params: Leave::params,
        read: Leave::read,
        settles: &[],
        ends_at_once: &[],
        doubt: Doubt::Again,
    };
    /// Ends a room for everybody. It can still be read.
    EndRoom(EndRoom) = Entry {
        word: "rooms.end",
        service: PREFRONTAL,
        operation: "rooms.adjourn",
        order: |tap| Order::room(&tap.room),
        goes_along: |_| false,
        photos: |_| &[],
        can_be_taken_back: false,
        time: TAP,
        // By then the person may want something else, and nobody can take this back.
        after_a_start: AfterAStart::Asks,
        params: EndRoom::params,
        read: EndRoom::read,
        settles: &[],
        ends_at_once: &[],
        doubt: Doubt::Again,
    };
    /// Agrees to a post in a room.
    AgreeToPost(AgreeToPost) = Entry {
        word: "rooms.agree",
        service: PREFRONTAL,
        operation: "rooms.signal",
        order: |tap| Order::room(&tap.room),
        goes_along: |_| false,
        photos: |_| &[],
        can_be_taken_back: false,
        time: TAP,
        after_a_start: AfterAStart::Runs,
        params: AgreeToPost::params,
        read: AgreeToPost::read,
        settles: &["signal_target_not_post"],
        ends_at_once: &[],
        doubt: Doubt::Again,
    };
    /// Runs a command in a chat.
    RunCommand(RunCommand) = Entry {
        word: "commands.run",
        service: OCCIPITAL,
        operation: "commands.run",
        order: RunCommand::order,
        goes_along: |_| false,
        photos: |_| &[],
        can_be_taken_back: false,
        time: RUN,
        after_a_start: AfterAStart::Asks,
        params: RunCommand::params,
        read: RunCommand::read,
        settles: &[],
        ends_at_once: &[],
        doubt: Doubt::Repeat(Codes {
            // A service also says "unavailable" to a repeat while the first one still waits for its approval.
            nothing_ran: &["unavailable", "command_unavailable"],
            lost: &["command_outcome_unknown"],
        }),
    };
    /// Lets notices through again that were muted.
    Unmute(Unmute) = Entry {
        word: "notice.unmute",
        service: PREFRONTAL,
        operation: "notice.unmute",
        order: |tap| Order::mute(tap.mute),
        goes_along: |_| false,
        photos: |_| &[],
        can_be_taken_back: false,
        time: TAP,
        after_a_start: AfterAStart::Runs,
        params: Unmute::params,
        read: Unmute::read,
        settles: &[],
        ends_at_once: &[],
        // It names one mute.
        doubt: Doubt::Again,
    };
    /// Ends a permission.
    Revoke(Revoke) = Entry {
        word: "permissions.revoke",
        service: CINGULATE,
        operation: "permissions.revoke",
        order: |_| Order::PERMISSIONS,
        goes_along: |_| false,
        photos: |_| &[],
        can_be_taken_back: false,
        time: REVOKE,
        after_a_start: AfterAStart::Asks,
        params: Revoke::params,
        read: Revoke::read,
        settles: &[],
        ends_at_once: &[],
        doubt: Doubt::ItsPageReads,
    };
    /// Uses a saved reset of a subscription.
    UseSavedReset(UseSavedReset) = Entry {
        word: "usage.use_saved_reset",
        service: INSULA,
        operation: USE_SAVED_RESET,
        order: |tap| Order::saved_reset(&tap.reset),
        goes_along: |_| false,
        photos: |_| &[],
        can_be_taken_back: false,
        time: RESET,
        after_a_start: AfterAStart::Asks,
        params: UseSavedReset::params,
        read: UseSavedReset::read,
        settles: &[],
        ends_at_once: &[],
        doubt: Doubt::TheyRepeat,
    };
    /// Has a Fonso take over the plan that waits for it.
    ApplyPlan(ApplyPlan) = Entry {
        word: "plan.apply",
        service: PREFRONTAL,
        operation: "runner_head.flush",
        order: |tap| Order::plan(&tap.fonso),
        // The number that it names is the computer's own. What waits on the next computer, the person hasn't seen.
        goes_along: |_| false,
        photos: |_| &[],
        can_be_taken_back: false,
        // The computer hands it on to the program that runs the Fonso, and answers when that one has taken it.
        time: TAP,
        after_a_start: AfterAStart::Asks,
        params: ApplyPlan::params,
        read: ApplyPlan::read,
        settles: &[],
        ends_at_once: &[],
        doubt: Doubt::Look(Look {
            operation: "runner_head.pending_changes",
            params: ApplyPlan::look,
            read: ApplyPlan::see,
            // It costs money, and by now the person may want something else.
            not_done: NotDone::SaySo,
        }),
    };
    /// Moves a Fonso to another harness.
    StartMove(StartMove) = Entry {
        word: "harness.start",
        service: PREFRONTAL,
        operation: "agent.switch_harness",
        order: |tap| Order::harness(&tap.fonso),
        goes_along: |_| false,
        photos: |_| &[],
        can_be_taken_back: false,
        // The computer asks every service that takes part before it answers, and gives each a few seconds. The move itself
        // goes on after the answer.
        time: TAP,
        after_a_start: AfterAStart::Asks,
        params: StartMove::params,
        read: StartMove::read,
        settles: &[],
        ends_at_once: &[],
        doubt: Doubt::Look(Look {
            operation: "agent.switch_status",
            params: StartMove::look,
            read: StartMove::see,
            // The first one can still begin after the look.
            not_done: NotDone::SaySo,
        }),
    };
    /// Stops the move of a Fonso to another harness.
    StopMove(StopMove) = Entry {
        word: "harness.stop",
        service: PREFRONTAL,
        operation: "agent.switch_harness_cancel",
        order: |_| Order::Now,
        goes_along: |_| false,
        photos: |_| &[],
        can_be_taken_back: false,
        // The computer waits a few seconds for the cleaning up, and answers also when that takes longer.
        time: TAP,
        after_a_start: AfterAStart::Asks,
        params: StopMove::params,
        read: StopMove::read,
        // "It can't be stopped" is also what the computer says once an earlier one has stopped it, so it settles nothing.
        settles: &[],
        ends_at_once: &[],
        doubt: Doubt::Look(Look {
            operation: "agent.switch_status",
            params: StopMove::look,
            read: StopMove::see,
            // It names one move, so it can't stop another one.
            not_done: NotDone::OnceMore,
        }),
    };
    /// Changes something for a feature of the app, which this crate doesn't know.
    OfAFeature(OfAFeature) = Entry {
        word: "feature.tap",
        // It brings its own call, see `Tap::call`.
        service: "",
        operation: "",
        order: |tap| tap.order.clone(),
        goes_along: |_| false,
        photos: |_| &[],
        can_be_taken_back: false,
        time: FEATURE,
        after_a_start: AfterAStart::Asks,
        params: OfAFeature::params,
        read: OfAFeature::read,
        settles: &[],
        ends_at_once: &[],
        doubt: Doubt::ItsPageReads,
    };
    /// Publishes signed permission records without starting another approval.
    PublishPermission(PublishPermission) = Entry {
        word: "fleet.record_publish",
        service: CINGULATE,
        operation: "fleet.record_publish",
        order: |_| Order::PERMISSIONS,
        goes_along: |_| false,
        photos: |_| &[],
        can_be_taken_back: false,
        time: Time { sends: 1, ..FEATURE },
        after_a_start: AfterAStart::Asks,
        // The signed record publisher already made the request as text; see `Tap::call`.
        params: |_, _| Value::Null,
        read: PublishPermission::read,
        settles: &[],
        ends_at_once: &[],
        doubt: Doubt::ItsPageReads,
    };
    /// Opens a closed question again.
    OpenAgain(AgainQuestion) = closed_question("ask.reopen", "ask.reopen");
    /// Opens a closed question again and parks it, in one change.
    ParkClosed(AgainQuestion) = closed_question("ask.park_closed", "ask.keep_for_later");
}

const fn closed_question(word: &'static str, operation: &'static str) -> Entry<AgainQuestion> {
    Entry {
        word,
        service: PREFRONTAL,
        operation,
        order: |tap| Order::question(&tap.question),
        goes_along: |_| false,
        photos: |_| &[],
        can_be_taken_back: false,
        time: TAP,
        after_a_start: AfterAStart::Asks,
        params: AgainQuestion::params,
        read: AgainQuestion::read,
        settles: &[],
        ends_at_once: &[
            "ask_revised",
            "agent_move_frozen",
            "session_moving",
            "agent_moving",
        ],
        doubt: Doubt::ItsPageReads,
    }
}

impl Tap {
    /// The call that does it. It's the same in each try.
    pub(crate) fn call(&self, stamp: &Stamp) -> Call {
        let raw_params = match self {
            Self::OfAFeature(tap) => return tap.call.clone(),
            Self::PublishPermission(tap) => Some(tap.params.get()),
            _ => None,
        };
        self.call_of_its_entry(stamp, raw_params)
    }

    /// How long, and how often.
    pub(crate) fn time(&self) -> Time {
        let time = self.kind().rules().time;
        match self {
            Self::OfAFeature(tap) => Time {
                send: tap.send(),
                sends: if tap.once { 1 } else { time.sends },
                ..time
            },
            _ => time,
        }
    }

    pub(crate) fn is_one_attempt(&self) -> bool {
        matches!(self, Self::OfAFeature(tap) if tap.once)
    }
}

impl Kind {
    /// What the line of such a command holds in the store.
    pub fn word(self) -> &'static str {
        self.rules().word
    }

    /// The kind of a line. `None` for a line that isn't about a tap of this crate.
    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|kind| kind.word() == word)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_has_a_word_of_its_own() {
        for &kind in Kind::ALL {
            assert_eq!(Kind::from_word(kind.word()), Some(kind));
        }
        assert_eq!(Kind::from_word("chat.send"), None);
    }
}
