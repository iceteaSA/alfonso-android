//! What goes in and what comes out.

use std::sync::Arc;

use phone_hiring::{HireFacts, HireNow};
use phone_wire::SavedReset;

use crate::ends::{End, Reply};
use crate::hire::{Hire, HireLine};
use crate::lanes::Order;
use crate::owed::{Gone, HereHeard, KeysHeard, Owed, OwedLine};
use crate::questions::Photo;
use crate::table::{Kind, Tap};
use crate::vault::VaultLine;
use crate::{Card, Records, RecordsLine, RecordsState, VaultState, VaultYes};

pub use signed_answers::{Answer, Call, ChangeId, ComputerId, Millis, StorageTrouble};

/// How a send ended, including a change stopped before it reached the client library.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The service has answered.
    Ran(Answer),
    /// Surely nothing has happened.
    DidNotRun(WhyNot),
    /// Nobody knows whether it ran.
    Unknown,
    /// It has run, and its answer is longer than the phone takes. Whether it was refused isn't known either. Sent again, the answer
    /// would be as long.
    LeftOut,
}

/// What is known about the reason when a send surely didn't run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhyNot {
    /// The feature withdrew permission to dispatch this call. Waiting for a connection cannot make it valid.
    NotDispatched,
    /// There was no way to the computer, or the service isn't there for a reason that has no word of its own.
    NotReady,
    /// The service, or the whole computer, is being updated and will be there again in a moment.
    Updating,
    /// The computer is being brought back from a backup and has said so. That takes hours.
    Restoring,
}

/// The shared rules for signed answers go on trying either way, so a restore is to them a service that isn't there.
impl From<Outcome> for signed_answers::Outcome {
    fn from(outcome: Outcome) -> Self {
        match outcome {
            Outcome::Ran(answer) => Self::Ran(answer),
            Outcome::DidNotRun(why) => Self::DidNotRun {
                updating: why == WhyNot::Updating,
            },
            Outcome::Unknown => Self::Unknown,
            Outcome::LeftOut => Self::LeftOut,
        }
    }
}

impl From<signed_answers::Outcome> for Outcome {
    fn from(outcome: signed_answers::Outcome) -> Self {
        use signed_answers::Outcome as Shared;
        match outcome {
            Shared::Ran(answer) => Self::Ran(answer),
            Shared::DidNotRun { updating: true } => Self::DidNotRun(WhyNot::Updating),
            Shared::DidNotRun { updating: false } => Self::DidNotRun(WhyNot::NotReady),
            Shared::Unknown => Self::Unknown,
            Shared::LeftOut => Self::LeftOut,
        }
    }
}

/// A moment on the clocks used for waits, external deadlines, and the age of local work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    /// Time since the phone started, used for waits within this run.
    pub steady: Millis,
    /// The phone's date, used where it has to agree with another clock's date.
    pub real: Millis,
    /// The clock for the age of owed work and hires, including lines saved by an earlier run.
    pub lasting: Millis,
}

impl Now {
    pub(crate) fn for_signed(self) -> signed_answers::Now {
        signed_answers::Now {
            steady: self.steady,
            real: self.real,
        }
    }
}

/// The random number that the app has given a command.
///
/// Where a service recognizes a repeated change by an id, it gets this number, as sixteen hexadecimal digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CommandId(pub u64);

impl CommandId {
    /// The id as the services get it.
    pub(crate) fn text(self) -> String {
        format!("{:016x}", self.0)
    }
}

/// A reading that finds out what has become of a tap, from [`Action::Look`] to [`Event::Looked`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LookId(pub(crate) u64);

/// Where a Fonso runs, by the lists of all computers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Runs {
    /// On this paired computer.
    On {
        /// The computer.
        computer: ComputerId,
        /// How often the Fonso has moved by then, if anybody counts. With the same number it was there all the while.
        moves: Option<i64>,
    },
    /// It's just on its way from one computer to another.
    Moving,
    /// On a computer that this phone isn't paired with.
    NotPaired,
    /// Nobody can say it at the moment.
    Unknown,
}

/// Why photos couldn't be brought to a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotBrought {
    /// It has taken longer than anybody waits.
    TookTooLong,
    /// The phone can't do it, for example because a file isn't there any more.
    NotPossible,
    /// The computer doesn't take them, and this is its code.
    Code(String),
}

/// How far a command is that has no reply yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// Its Fonso is moving to another computer. The command waits for that and goes on by itself.
    pub is_moving: bool,
    /// Its photos are on their way to the computer.
    pub brings_photos: bool,
    /// Surely nothing of it has gone out, so an [`Event::TakeBack`] would end it.
    pub can_be_taken_back: bool,
    /// The answer to a [`Tap::RunCommand`] was lost, and it's being found out what became of it. The other kinds never say it,
    /// because their pages have nothing to show for it.
    pub is_in_doubt: bool,
}

/// A change that this crate knows nothing about, for example a message or a piece of a file. Its owner gives out the numbers
/// and never uses one twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ticket(pub u64);

/// A tap of the person that ends with one [`Reply`].
#[derive(Clone, Debug, PartialEq)]
pub struct Command {
    /// Its number.
    pub id: CommandId,
    /// The computer of the row that the person has touched.
    pub computer: ComputerId,
    /// Whether it was given before.
    pub given: Given,
    /// What to do.
    pub tap: Tap,
    /// A last moment on the steady clock, for something that would surprise the person if it came later: at this moment
    /// or after it, no send begins any more. `None` if the time of its kind is enough. A send that has begun can still wait a moment for
    /// a free place in the library, if its kind lets the computer ask somebody before it answers.
    pub until: Option<Millis>,
}

/// Whether a command is new, and what the store says about it if it isn't.
///
/// The core of the app, which holds this crate, can end and begin anew while the screens stay. They then give every
/// command without a reply to the new core.
///
/// When its line holds a reply already, the caller gives that reply once more and doesn't hand on the command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Given {
    /// The person has just tapped.
    First,
    /// An earlier core has got it and hasn't replied. It has no line, so surely nothing of it has gone out.
    AgainWithoutLine,
    /// An earlier core has got it and hasn't replied. Its line says that it may have gone out.
    AgainStarted,
}

/// Something that has happened.
///
/// An event about a command, a send or a look that is over changes nothing, so the caller needn't sort them out.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// This computer is paired. To be said of each one right after the start, and when one is new, whether or not it has a session. What
    /// concerns all computers, such as the guard of a saved reset, is written down for this one, too, from then on.
    Paired(ComputerId),
    /// There is a session with this computer, and it's a new one.
    SessionUp(ComputerId),
    /// The session is gone. A change that is out goes on: the library asks what became of it in the next session, and
    /// its end is still reported. A look in this session is over.
    SessionDown(ComputerId),
    /// The computer no longer knows the phone. Only answers and decisions stop; the pairing and its other work stay.
    RefusesPhone(ComputerId),
    /// Whether the computer, or one of its services, is being updated.
    Updating(ComputerId, bool),
    /// The computer isn't paired any more.
    Unpaired(ComputerId),

    /// The person has tapped.
    Tap(Command),
    /// The line of this command is on the storage.
    LineStored(CommandId),
    /// The line of this command couldn't be written.
    LineNotStored(CommandId, StorageTrouble),
    /// A send has ended. **Each [`Action::Send`] gets exactly one,** also when it was thrown away because
    /// its session was over.
    Ended(ChangeId, Outcome),
    /// A look has ended: with an answer, or with `None` if there is none.
    Looked(LookId, Option<Answer>),
    /// Where the Fonso runs that this command is about. It answers [`Action::WhereIs`], and then **every list that counts
    /// was asked for after that action,** or it's [`Runs::Unknown`]. It may also come without a question, when the lists have
    /// changed while its [`Progress`] says that it waits for a move.
    Runs(CommandId, Runs),
    /// What has become of an [`Action::Bring`]: the ids that the photos have on that computer now, one for each and in the
    /// same order, or why they couldn't be brought.
    Brought(CommandId, Result<Vec<String>, NotBrought>),
    /// The person doesn't want this command any more: an answer, a question back or a dismissal. It ends with
    /// [`End::TakenBack`] if surely nothing of it has gone out. If a send of it is out or in doubt, nothing happens, see
    /// [`Progress::can_be_taken_back`].
    TakeBack(CommandId),
    /// The person has read that this command may have run. See [`Action::Untold`].
    Told(CommandId),

    /// A change of somebody else wants to go. The answer comes at once: [`Action::YourTurn`] or [`Action::DidNotGo`]. Whoever
    /// sends it names its [`Order`] to the library.
    ///
    /// **All that a ticket still asks is whether there's a session,** because the client library keeps the order. Whoever
    /// sends something can also look for the session by itself, and then nobody needs tickets any more.
    Queue {
        /// Its number.
        ticket: Ticket,
        /// The computer it goes to.
        computer: ComputerId,
    },

    /// The person has said yes to a card whose permission a vault gives, and it's signed. The [`Action::Reply`] comes as soon
    /// as it's on the storage, with [`Done::Kept`](crate::Done::Kept). Everything after that is an [`Action::Vault`].
    ///
    /// It gets [`End::NotSent`] when another yes for the same card or the same request is under way or may have counted, and
    /// when it's too old already.
    VaultYes {
        /// The number of the command.
        id: CommandId,
        /// An earlier core has got it and hasn't replied. If its line is there, it's under way already. If not, it was
        /// never sent and isn't now: the person decides again.
        again: bool,
        /// The yes.
        yes: VaultYes,
    },
    /// The lines of [`Action::StoreVault`] that the store still had at the start, the oldest first, as far as both of their
    /// computers are paired. They're sealed, so they
    /// come once the key is open. **It's sent at each start, with an empty list, too:** until then every
    /// [`VaultYes`](Self::VaultYes) waits, because there may be a line for its card.
    VaultFound(Vec<VaultLine>),
    /// The line of this command is on the storage.
    VaultStored(CommandId),
    /// The line of this command couldn't be written, or there's one for its card already.
    VaultNotStored(CommandId, StorageTrouble),
    /// There's no line for this card any more.
    VaultDeleted(Card),
    /// The line of this card couldn't be deleted. It's tried again.
    VaultNotDeleted(Card),
    /// The registration that [`Action::Register`] has asked for is over, in whatever way.
    Registered(ComputerId),
    /// The phone was locked. A [`VaultYes`](Self::VaultYes) of which surely nothing has left never leaves any more: its command
    /// gets [`End::NotSent`], or its state is
    /// [`NeedsAnotherYes`](crate::VaultEnd::NeedsAnotherYes). What may have arrived is asked about as before. Taps aren't
    /// touched: only the caller knows which of those needed the person's fingerprint.
    Locked,

    /// The person has signed these records. Everything that becomes of them is an [`Action::Records`].
    Publish(Records),
    /// The lines of [`Action::StoreRecords`] that the store still had at the start, the oldest first, as far as their computers are
    /// paired. They're sealed, so they come once the key is open, and before anything new is signed. Each of them goes out once
    /// more.
    RecordsFound(Vec<RecordsLine>),
    /// The line with this key is on the storage.
    RecordsStored(ComputerId, String),
    /// The line with this key couldn't be written.
    RecordsNotStored(ComputerId, String, StorageTrouble),

    /// The person hires a Fonso. The [`Action::Reply`] comes as soon as it's on the storage, with
    /// [`Done::Kept`](crate::Done::Kept). Everything after that is an [`Action::Hire`].
    ///
    /// It waits for [`HiresFound`](Self::HiresFound), because the same hire can be among those.
    Hire {
        /// The number of the command.
        id: CommandId,
        /// An earlier core has got it and hasn't replied. If its line is there, it's under way already. If not, it was never sent
        /// and isn't now: the person decides again.
        again: bool,
        /// The hire.
        hire: Hire,
    },
    /// The person wants this hire to be sent once more, by its key.
    HireAgain(String),
    /// The person has seen how the hire with this key has ended. Its line goes, but not as long as somebody may have been hired under
    /// this key without the phone knowing it.
    HireSeen(String),
    /// The lines of [`Action::StoreHire`] that the store still had at the start, as far as their computers are paired. They're
    /// sealed, so they come once the key is open. **It's sent at each start, with an empty list, too.** Each of them goes out once
    /// more, but for those that are older than a week.
    HiresFound(Vec<HireLine>),
    /// The line of this hire is on the storage.
    HireStored(CommandId),
    /// The line of this hire couldn't be written.
    HireNotStored(CommandId, StorageTrouble),
    /// Whether the app is in front. Only then a hire goes again by itself. Before the first word about it the app counts as being
    /// in the back.
    InFront(bool),

    /// The person has done something small that the computer only has to hear some time, or the phone has read back which of
    /// the computer's keys it has.
    Owe(ComputerId, Owed),
    /// The person has read that nobody knows whether this saved reset was used, see [`ResetState::Guarded`](crate::ResetState::Guarded).
    ResetIsRead(SavedReset),

    /// Nothing but the time. To be sent when [`Changes::wake_at`](crate::Changes::wake_at) has come, after everything
    /// else that waits.
    Tick,
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Write the line of this command, and answer with [`Event::LineStored`] or [`Event::LineNotStored`]. Nothing of the
    /// command goes out before that.
    StoreLine {
        /// The command.
        id: CommandId,
        /// What it does. [`Kind::word`] is what the line holds.
        kind: Kind,
        /// The computer it goes to.
        computer: ComputerId,
    },
    /// Write the end into the line of this command, if it has one. Nobody gets a reply. Without it on the storage, the
    /// next start would tell the person the same thing once more.
    EndLine(CommandId, End),
    /// The reply to a command. It's also written into its line, if it has one.
    Reply(Reply),
    /// Send a change to a computer. Answered with exactly one [`Event::Ended`].
    Send {
        /// The number of this send.
        change: ChangeId,
        /// The command that it belongs to, for the caller's record. `None` for an owed thing and for a yes to a vault, which
        /// have no command any more.
        command: Option<CommandId>,
        /// The computer.
        computer: ComputerId,
        /// Which changes it has to wait for. The library sees to it.
        order: Order,
        /// What to call.
        call: Call,
        /// The library gives up after this time. Waiting for its turn counts, and one that hasn't left by then never does.
        time: Millis,
    },
    /// Read something from a computer. It waits for no change. Answered with [`Event::Looked`].
    Look {
        /// The number of this look.
        look: LookId,
        /// The computer.
        computer: ComputerId,
        /// What to call.
        call: Call,
        /// After this time the answer isn't needed any more.
        time: Millis,
    },
    /// The answer to this look isn't needed any more.
    ForgetLook(LookId),
    /// The computer doesn't have the thing any more that this command is about, so its Fonso may have moved. Read once more
    /// where that one runs, and answer with [`Event::Runs`]. What was asked for before this doesn't count.
    WhereIs(CommandId),
    /// How far this command is, when that's another thing than it was before. Before the first word about it, it's
    /// [`Progress::default`].
    Progress(CommandId, Progress),
    /// This command goes to another computer from now on, because its Fonso runs there. Its line on the storage stays as it
    /// is.
    Goes {
        /// The command.
        id: CommandId,
        /// The computer.
        computer: ComputerId,
    },
    /// Bring the photos of this command to this computer, and answer with [`Event::Brought`]. It comes before the first send,
    /// and once more when its Fonso has moved, because an upload stays on the computer that it was made to. It ends with
    /// the reply to the command, whether they are there by then or not.
    Bring {
        /// The command.
        id: CommandId,
        /// The computer that has to have them.
        computer: ComputerId,
        /// The photos in their order.
        photos: Vec<Photo>,
    },
    /// What the person hasn't read yet about the time before the start. It's always the whole list, and an empty one
    /// takes everything back.
    Untold(Vec<Untold>),

    /// This change of somebody else can go to the library, which keeps the order.
    YourTurn(Ticket),
    /// This change of somebody else surely didn't go, because there is no session.
    DidNotGo(Ticket),

    /// Write this line in place of an older one for the same thing. Nothing waits for it, so it can go along with the
    /// next write that comes anyway.
    StoreOwed(ComputerId, OwedLine),
    /// Delete the line of this thing, because it isn't owed any more.
    DeleteOwed {
        /// The computer.
        computer: ComputerId,
        /// The key of the line.
        key: String,
        /// Why.
        gone: Gone,
    },
    /// Write this line, sealed, and answer with [`Event::VaultStored`] or [`Event::VaultNotStored`]. Nothing of it goes out
    /// before that. **Never put it in the place of another one for the same card.**
    StoreVault(CommandId, VaultLine),
    /// Delete the line of this card if there is one, and answer with [`Event::VaultDeleted`] or [`Event::VaultNotDeleted`].
    /// It has to come after every write that was asked for before, and right away. When a vault has granted something, a
    /// [`StoreOwed`](Self::StoreOwed) stands before it, and both have to be on the storage together or in this order.
    DeleteVault(Card),
    /// How far the yes to this card is now. It's always the whole state.
    Vault(Card, VaultState),
    /// Write this line, sealed, and answer with [`Event::RecordsStored`] or [`Event::RecordsNotStored`]. Nothing of it goes out
    /// before that. It takes the place of a line with the same key: that one can only be left over from an earlier start.
    StoreRecords(RecordsLine),
    /// Delete the line of this computer with this key, after every write that was asked for before. Nothing waits for it: one
    /// that stays only makes the next start send the same records once more.
    DeleteRecords(ComputerId, String),
    /// How far signed records are now. It's always the whole state.
    Records {
        /// The computer that gets them.
        computer: ComputerId,
        /// What their page has said about them: [`Records::about`].
        about: String,
        /// How far they are.
        state: RecordsState,
    },
    /// Write the line of this hire, sealed, and answer with [`Event::HireStored`] or [`Event::HireNotStored`]. Nothing of it goes out
    /// before that. It takes the place of a line with the same key.
    StoreHire {
        /// The command.
        id: CommandId,
        /// The line.
        line: HireLine,
        /// Delete the line with this key **in the same write.** Otherwise a start in between would send both.
        instead_of: Option<String>,
    },
    /// Write this line in the place of the one with the same key. Nothing waits for it. If it can't be written, nothing is lost that
    /// the computer wouldn't say again.
    KeepHire(HireLine),
    /// Delete the line of the hire with this key, after every write that was asked for before. Nothing waits for it: one that stays
    /// only makes the next start ask the computer for the same end once more.
    DeleteHire(String),
    /// How the hire with this key stands now. It's always the whole state. When it rests, the person decides, or it's over.
    Hire {
        /// Its key.
        key: String,
        /// The computer that hires.
        computer: ComputerId,
        /// What it's about. After a start of the app this is all that is left of the form.
        facts: Arc<HireFacts>,
        /// How it stands.
        now: HireNow,
    },
    /// The vault of this computer doesn't know the phone. Register its keys there, as it's done in each session, and answer
    /// with [`Event::Registered`]. A yes waits for it.
    Register(ComputerId),
    /// The computer has answered to the last [`Owed::SenderKeys`]. One that was replaced meanwhile, or whose session has
    /// ended, isn't reported.
    KeysHeard(ComputerId, KeysHeard),
    /// What has become of the last [`Owed::Here`] in this session. One that was replaced meanwhile is only reported when the computer
    /// has refused it. Then the newer one isn't sent.
    HereHeard(ComputerId, HereHeard),
}

/// A command from before the start that may have run and that nobody can ask about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Untold {
    /// The command.
    pub id: CommandId,
    /// What it does.
    pub kind: Kind,
    /// The computer it went to. `None` if it isn't paired any more.
    pub computer: Option<ComputerId>,
}
