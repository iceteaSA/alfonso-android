//! What comes out: finished rows and the few facts beside them. No sentences: they're the screen's.

use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId, Millis};

/// Billionths of a dollar. As wide as this, no sum of the parts of an amount can overflow.
pub type Nanos = u128;

/// The page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// No computer could be read the last time that it was asked. What is [`shown`](Self::shown) then, if anything, is from
    /// before.
    pub cannot_read: Option<CannotRead>,
    /// There's nothing to show yet, and the first answer is on its way.
    pub is_reading: bool,
    /// The reply that counts.
    pub shown: Option<Shown>,
}

/// Why nothing can be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CannotRead {
    /// The reason.
    pub why: Why,
    /// The computer that it's about. For [`Why::NotAnswering`] with several computers it's about all of them.
    pub computer: Arc<ComputerName>,
    /// How many computers are paired.
    pub computers: usize,
}

/// Why a computer can't be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Why {
    /// It doesn't answer, or nobody understands its answer.
    NotAnswering,
    /// Its Spending Tracker isn't running.
    TrackerDown,
    /// Its Spending Tracker is too old for this.
    Older,
    /// It doesn't show this to the phone.
    NotOffered,
}

/// One computer's reply, whole. It says what all computers have reported to each other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    /// The computer whose reply it is. Its limits are the ones on the page, and it's the one on which they're changed.
    pub computer: Arc<ComputerName>,
    /// When the phone read it, in Unix milliseconds, for the date on the last known amounts.
    pub read_at: Millis,
    /// When the phone read it on the steady clock, for the age of the reply.
    pub read_at_steady: Millis,
    /// When that computer has last exchanged its totals with the others, by its own clock. `None` if it hasn't yet.
    pub synced_at: Option<Millis>,
    /// That computer has answered the last time that it was asked. If not, its numbers are still the newest that there are.
    pub answers: bool,
    /// All sections, one after the other.
    pub rows: Vec<Row>,
    /// The next moment, on the clock of the day, at which the rows are other ones although nothing has happened.
    pub changes_at: Option<Millis>,
}

/// What the person calls a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputerName {
    /// The computer.
    pub key: ComputerKey,
    /// Its name.
    pub name: Arc<str>,
}

/// A computer as a reply speaks about it. It needn't be paired with this phone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WhichComputer {
    /// The computer, if it's paired. `None` also when two paired ones have the id that is meant.
    pub paired: Option<Arc<ComputerName>>,
    /// The name that it has given itself. `None` in that case, too, because it says nothing about which of the two it is.
    pub reported: Option<Arc<str>>,
}

/// What a row is known by, as long as the thing is there that it's about.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RowKey(pub(crate) Arc<str>);

impl RowKey {
    /// Any text, for the tests of those who only carry it.
    #[doc(hidden)]
    pub fn for_tests(text: impl Into<Arc<str>>) -> Self {
        Self(text.into())
    }

    /// The key as a text. It's never shown: there are ids in it.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The parts of the page, in their order. One without rows isn't there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Section {
    /// What counts here.
    About,
    /// The keys that nobody counts.
    Uncounted,
    /// Everything together.
    Overall,
    /// Each computer's part.
    Computers,
    /// The Fonsos.
    Fonsos,
    /// The projects.
    Projects,
    /// The sign-ins that charge per use.
    SignIns,
    /// The rules for generated media. Below them stands the way to the check of one Fonso.
    Media,
    /// The limits that were reached.
    Reached,
    /// What happens at a limit.
    AtLimit,
}

/// The lists in which those who haven't spent this month are one row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ShortList {
    /// The Fonsos.
    Fonsos,
    /// The projects.
    Projects,
    /// The sign-ins.
    SignIns,
}

/// One row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// What it's known by.
    pub key: RowKey,
    /// Where it stands.
    pub section: Section,
    /// What it is.
    pub what: What,
    /// Today and this month. `None` for a row that isn't about amounts.
    pub amounts: Option<Amounts>,
    /// What stands below the amounts, in this order.
    pub notes: Vec<Note>,
}

/// What a row is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    /// What counts here.
    About {
        /// The zone in which the days and months begin, by its name in the time zone database.
        time_zone: Arc<str>,
        /// There are no limits but those for generated media.
        no_limits: bool,
        /// The computers on which something is set differently.
        differ: Vec<WhichComputer>,
    },
    /// A key whose calls no limit counts, because nobody has said how it's paid.
    Uncounted {
        /// Its id, to open the page on which one says it. Never shown.
        credential: Arc<str>,
        /// `None` if nobody knows it.
        name: Option<SignInName>,
        /// Its calls this month.
        calls: u64,
    },
    /// All paid usage.
    Overall,
    /// One computer's part. Its amounts have no limits.
    Computer {
        /// The computer.
        computer: WhichComputer,
        /// What it has reported.
        report: Reported,
        /// What is set differently there. Empty if nothing is, as far as it's known.
        differs: Vec<Difference>,
    },
    /// The limits for a Fonso without its own. It has no amounts.
    EveryFonso,
    /// A Fonso.
    Fonso {
        /// Its id, for its picture. Never shown.
        id: FonsoId,
        /// `None` if nobody knows it.
        name: Option<Arc<str>>,
        /// It has limits of its own, and not the ones for every Fonso.
        own_limits: bool,
        /// It stands below the row that counts those without spending, and only its name is shown.
        folded: bool,
    },
    /// A project.
    Project {
        /// `None` if nobody knows it.
        name: Option<Arc<str>>,
        /// The name of its workspace.
        workspace: Option<Arc<str>>,
        /// As for a Fonso.
        folded: bool,
    },
    /// A sign-in that charges per use.
    SignIn {
        /// `None` if nobody knows it.
        name: Option<SignInName>,
        /// As for a Fonso.
        folded: bool,
    },
    /// Those of this list that haven't spent this month and have no limits of their own. A tap opens or closes them.
    More {
        /// The list.
        list: ShortList,
        /// How many there are.
        count: usize,
        /// Their rows follow.
        is_open: bool,
    },
    /// Before the rules for generated media.
    AboutMedia {
        /// Whether the computers count together. `None` if that can't be said for all rules at once.
        across_computers: Option<bool>,
        /// How many rules this version of the app can't read.
        unreadable: u32,
        /// It can't read any of them.
        is_unreadable: bool,
    },
    /// There are no rules for generated media, so the person is asked every time.
    NoMediaRule,
    /// A rule for generated media.
    MediaRule(MediaRule),
    /// What happens at a limit.
    AtLimit(AtLimit),
    /// What happens when the computer can't reach the others.
    WhenUnreachable {
        /// What it does.
        does: WhenUnreachable,
        /// Generated media goes on with the last known totals, also when other paid work stops.
        media_goes_on: bool,
    },
    /// A limit was reached.
    Reached {
        /// Whose limit.
        whose: Who,
        /// The limit of a day or of a month.
        span: Span,
        /// The limit.
        limit: Nanos,
        /// When.
        at: Millis,
        /// What came of it.
        outcome: Outcome,
    },
}

/// How a sign-in is called.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignInName {
    /// The id of its provider, for the picture.
    pub provider: Arc<str>,
    /// The name of its provider.
    pub name: Arc<str>,
    /// What the person has called it.
    pub label: Option<Arc<str>>,
}

/// Somebody or something that has a limit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Who {
    /// Everybody together.
    Everyone,
    /// A Fonso.
    Fonso {
        /// Its id, for its picture. Never shown.
        id: Option<FonsoId>,
        /// `None` if nobody knows it.
        name: Option<Arc<str>>,
    },
    /// A project.
    Project {
        /// `None` if nobody knows it.
        name: Option<Arc<str>>,
    },
    /// A workspace.
    Workspace {
        /// `None` if nobody knows it.
        name: Option<Arc<str>>,
    },
    /// A sign-in.
    SignIn {
        /// `None` if nobody knows it.
        name: Option<SignInName>,
    },
    /// Some that this version of the app doesn't know.
    Some,
}

/// Both columns of a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Amounts {
    /// Today.
    pub today: Amount,
    /// This month.
    pub month: Amount,
    /// What stands beside the name when one of the limits is reached.
    pub mark: Option<AtLimit>,
}

/// One column of a row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Amount {
    /// What was spent. **`None` means that nobody has reported it. It's a dash, and never $0.**
    pub spent: Option<Nanos>,
    /// The limit. `None` if there is none.
    pub limit: Option<Nanos>,
    /// The amount fills the limit now, with what is set aside for running work. That something didn't fit earlier stands among the
    /// limits that were reached.
    pub reached: bool,
    /// The bar. `None` without an amount or a limit.
    pub bar: Option<Bar>,
}

/// How full a limit is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bar {
    /// In thousandths, at most 1,000.
    pub filled: u16,
    /// Its colour.
    pub tone: Tone,
}

/// The colour of a bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tone {
    /// There's enough left.
    Green,
    /// Four fifths are spent.
    Amber,
    /// The limit is reached.
    Red,
}

/// What happens at a limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AtLimit {
    /// Paid work is refused.
    Refuses,
    /// The person is asked first.
    AsksFirst,
}

/// What a computer does when it can't reach the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WhenUnreachable {
    /// It goes on with the last totals.
    KeepsGoing,
    /// It stops paid work.
    StopsPaidWork,
}

/// A day or a month.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Span {
    /// The day.
    Day,
    /// The month.
    Month,
}

/// Something about the amounts of a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Note {
    /// So much of today's amount is held for jobs that are running.
    HeldToday {
        /// How much.
        nano_usd: Nanos,
    },
    /// So many paid calls have no price yet.
    NotPriced {
        /// How many.
        calls: u64,
    },
    /// The parts of one amount, when not all of it is charged.
    Parts {
        /// Of which amount.
        of: Span,
        /// Charged.
        charged: Nanos,
        /// Held for jobs that are running.
        held: Nanos,
        /// Estimated.
        estimated: Nanos,
    },
    /// The computer's report counts for this one but not for the other.
    CountsOnlyFor(Span),
    /// The computer's report counts for neither.
    CountsForNothing,
    /// The report is old, and what it says is in the total.
    IncludesLastReport,
}

/// What a computer has reported to the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reported {
    /// The computer stops paid work without the others, and hasn't heard of them yet.
    NotSynced,
    /// It has, at this moment.
    At {
        /// When.
        at: Millis,
    },
    /// It hasn't for more than five minutes. This was the last time.
    OutOfDate {
        /// The last time.
        at: Millis,
    },
    /// Nothing.
    Nothing,
}

/// What is set differently on another computer. "Here" is the computer whose reply is on the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Difference {
    /// At least one limit.
    Limits,
    /// What happens at a limit.
    AtLimit {
        /// Here.
        here: AtLimit,
        /// On the other one.
        there: AtLimit,
    },
    /// What it does without the others.
    WhenUnreachable {
        /// Here.
        here: WhenUnreachable,
        /// On the other one.
        there: WhenUnreachable,
    },
    /// When a day begins.
    TimeZone {
        /// Here.
        here: Arc<str>,
        /// On the other one.
        there: Arc<str>,
    },
    /// Something, and this version of the app can't say what.
    Something,
}

/// A rule for generated media.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaRule {
    /// For whom it is.
    pub who: Who,
    /// For what it is.
    pub covers: Covers,
    /// What it allows.
    pub allowance: Allowance,
}

/// What a rule for generated media is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Covers {
    /// All kinds.
    Everything,
    /// One kind.
    Only(Media),
    /// A kind that this version of the app doesn't know.
    Other,
}

/// A kind of generated media.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Media {
    /// Images.
    Images,
    /// Video.
    Video,
    /// Speech.
    Speech,
    /// Transcription.
    Transcription,
    /// Music.
    Music,
}

/// What a rule for generated media allows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Allowance {
    /// The person is asked every time.
    AsksEveryTime,
    /// So much.
    Limit {
        /// The limit.
        limit: Nanos,
        /// For how long.
        per: Per,
        /// What is left of it. `None` if nobody knows it for this very period.
        left: Option<Nanos>,
    },
    /// This version of the app can't read it.
    Unreadable,
}

/// How long an allowance counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Per {
    /// For a day.
    Day,
    /// For a month.
    Month,
    /// Once, until it's used up.
    Once,
}

/// What came of a limit that was reached.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// It was refused.
    Refused,
    /// The person was asked, and that is over.
    AskedFirst,
    /// The person is asked, and the card still waits.
    Waits {
        /// The computer that has the card.
        computer: ComputerKey,
        /// The card's id.
        card: Arc<str>,
    },
}

/// The check of one Fonso: which rule decides about each kind of media.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckPage {
    /// The computer that is asked. It's the one whose reply is on the page.
    pub computer: Option<Arc<ComputerName>>,
    /// The chosen Fonso.
    pub fonso: Option<ChosenFonso>,
    /// The chosen project. `None` for the check without one.
    pub project: Option<ChosenProject>,
    /// Everyone who can be chosen, by name.
    pub fonsos: Vec<(FonsoId, Arc<str>)>,
    /// The projects that can be chosen, by name.
    pub projects: Vec<crate::Project>,
    /// How far it is.
    pub state: CheckState,
}

/// Which Fonso is checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChosenFonso {
    /// Its id. Never shown.
    pub id: FonsoId,
    /// `None` if nobody knows it.
    pub name: Option<Arc<str>>,
}

/// In which project the Fonso is checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChosenProject {
    /// Its id. Never shown.
    pub id: Arc<str>,
    /// `None` if nobody knows it.
    pub name: Option<Arc<str>>,
}

/// How far the check is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckState {
    /// No computer's spending could be read, so there's none to ask.
    NoComputer,
    /// The app knows no Fonso yet.
    NoFonsos,
    /// A Fonso has to be chosen.
    NotChosen,
    /// The computer is asked.
    Checking,
    /// The answer can't be read.
    Unreadable,
    /// There's no answer.
    CannotRead(Why),
    /// The answer to the question that stands there now.
    Checked {
        /// When it was read.
        at: Millis,
        /// All five kinds.
        kinds: Vec<Kind>,
    },
}

/// What counts for one kind of media.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kind {
    /// The kind.
    pub media: Media,
    /// What decides.
    pub decides: Decides,
    /// Other limits that apply as well.
    pub also: Vec<MediaRule>,
    /// How many more limits there are that this version of the app can't show.
    pub unreadable: u32,
}

/// What decides about one kind of media.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decides {
    /// No rule, so the person is asked every time.
    Nothing,
    /// This rule.
    Rule(MediaRule),
    /// A rule that asks every time. Whose it is isn't known.
    SomeRuleThatAsks,
    /// This version of the app can't say.
    Unreadable,
}
