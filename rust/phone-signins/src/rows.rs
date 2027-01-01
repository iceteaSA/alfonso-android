//! What comes out: finished rows, pages and sheets. No sentences: they're the screen's.

use std::sync::Arc;

use phone_merge::{ComputerKey, MemberComputer, Millis};

use crate::change::ChangeKind;

/// A selected sign-in as seen in a single computer's list. A connection can only name a copy from that list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceCopy<'a> {
    /// This id occurs exactly once in the list and is a copy of the selected sign-in.
    Unique(&'a str),
    /// The list has no unique copy of the selected sign-in.
    None,
    /// The list has not arrived yet.
    Reading,
    /// The list couldn't be read completely.
    Unavailable,
}

/// What the person calls a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputerName {
    /// The computer.
    pub key: ComputerKey,
    /// Its name.
    pub name: Arc<str>,
    /// The first characters of its key. Only there when another paired computer has the same name.
    pub mark: Option<Arc<str>>,
}

/// One sign-in or key on one computer. It's what a page is opened with, and it stays the same while the row changes.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Place {
    /// The computer.
    pub computer: ComputerKey,
    /// The id in its vault.
    pub id: Arc<str>,
    /// Zero, except if a computer lists the same id twice. Then nothing can be changed on either. A screen only gives it back, and never
    /// makes one up.
    pub nth: u16,
}

impl Place {
    /// The sign-in or key with this id on this computer.
    pub fn new(computer: ComputerKey, id: impl Into<Arc<str>>) -> Self {
        let id = id.into();
        Self {
            computer,
            id,
            nth: 0,
        }
    }
}

/// Exactly the row that was on the screen, with everything that it said. A tap brings it back, so that nothing is changed
/// that the person hasn't seen. A screen only gives it back, and never makes one up.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Seen {
    /// Where it stands.
    pub place: Place,
    /// The state of the row.
    pub revision: u64,
}

impl Seen {
    /// Where it stands.
    pub fn place(&self) -> &Place {
        &self.place
    }
}

/// The page with all sign-ins and keys.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Page {
    /// Only groups that have rows, in the order of the page.
    pub groups: Vec<Group>,
    /// When the oldest list of the computers that answer was read, on the steady clock. Only there after five minutes.
    pub checked_at: Option<Millis>,
    /// When to make the page anew on the steady clock, because [`checked_at`](Self::checked_at) appears then.
    pub changes_at: Option<Millis>,
    /// What isn't known, by computer.
    pub notes: Vec<Note>,
    /// A list is on its way. What is known stays meanwhile.
    pub is_reading: bool,
    /// All computers have answered, everything could be read, and there's surely nothing.
    pub nothing: bool,
}

/// The rows of one kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// Which kind.
    pub kind: GroupKind,
    /// The rows, in the order of the computers and of their lists.
    pub rows: Vec<Row>,
}

/// The groups in the order of the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GroupKind {
    /// AI models.
    AiModels,
    /// Search.
    Search,
    /// Cloud services.
    Cloud,
    /// Communication.
    Communication,
    /// Everything else, and what two computers put into different groups.
    Other,
}

/// One sign-in or key, on one or several computers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// For [`SignIns::row`](crate::SignIns::row): the first of its computers. With a single line this is also what
    /// [`SignIns::sign_in`](crate::SignIns::sign_in) takes.
    pub place: Place,
    /// Its name. Several, if the computers call it differently.
    pub names: Vec<Arc<str>>,
    /// The provider in the Model Catalog, for a picture.
    pub provider: Option<Arc<str>>,
    /// The worst state of its computers.
    pub standing: Standing,
    /// The plan, if there's a single computer and it works there.
    pub plan: Option<Plan>,
    /// Its computers in the order of pairing, each at most once. Never empty.
    pub lines: Vec<Line>,
}

/// What one computer says about a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// For [`SignIns::sign_in`](crate::SignIns::sign_in).
    pub place: Place,
    /// The computer.
    pub computer: Arc<ComputerName>,
    /// The key is only for this computer.
    pub only_here: bool,
    /// What it is there.
    pub what: What,
    /// How it stands there.
    pub standing: Standing,
    /// What can only be done at this computer itself.
    pub fix: Option<Fix>,
    /// The plan there.
    pub plan: Option<Plan>,
    /// What becomes of the person's last change to it.
    pub change: Option<Changing>,
}

/// What a row is on a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    /// An account that is signed in.
    Account {
        /// What tells it from others of the same provider.
        label: Option<Arc<str>>,
    },
    /// A key.
    Key {
        /// What tells it from others of the same provider.
        label: Option<Arc<str>>,
        /// When it was added.
        added_at: Option<Millis>,
    },
    /// Something of another kind.
    Other {
        /// What tells it from others of the same provider.
        label: Option<Arc<str>>,
    },
    /// A copy of a sign-in that another computer keeps. Nothing can be changed here.
    Copy {
        /// Where changes happen.
        home: Home,
        /// Whether that computer has said something about it.
        check: HomeCheck,
    },
}

/// The computer that keeps a sign-in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Home {
    /// Its name, if it's paired with this phone.
    pub computer: Option<Arc<ComputerName>>,
    /// The page of the sign-in there, if it's paired with this phone.
    pub place: Option<Place>,
}

/// Whether the computer that keeps a sign-in has said something about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HomeCheck {
    /// It has, and all is well.
    Done,
    /// It reports a problem.
    Problem,
    /// Nobody has asked it yet.
    NotYet,
}

/// How a sign-in or key stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Standing {
    /// The vault is moving this sign-in; nothing can be changed until the move ends.
    Moving {
        /// Where it's moving, if the vault's destination can be read.
        to: Option<MemberComputer>,
        /// When the move began, if the vault says.
        since_ms: Option<Millis>,
    },
    /// It works.
    Works,
    /// The person has signed it out.
    SignedOut,
    /// The provider has stopped it, although the vault could use it.
    Condition {
        /// Why.
        reason: ConditionReason,
        /// Who: the provider, or the name of the row if that isn't known.
        provider: Arc<str>,
    },
    /// The computer uses a word that this version doesn't know.
    Unknown,
    /// The provider refuses the key.
    KeyRefused,
    /// Somebody has to sign in again.
    NeedsSignIn,
    /// The vault can't read it.
    Damaged,
}

impl Standing {
    /// The higher, the worse.
    pub(crate) fn rank(&self) -> u8 {
        match self {
            Self::Works => 0,
            Self::SignedOut => 1,
            Self::Condition { .. } => 2,
            Self::Unknown => 3,
            Self::KeyRefused => 4,
            Self::NeedsSignIn => 5,
            Self::Damaged => 6,
            Self::Moving { .. } => 7,
        }
    }

    /// Whether something is wrong. Signed out isn't: the person wanted it.
    pub fn is_problem(&self) -> bool {
        !matches!(self, Self::Works | Self::SignedOut | Self::Moving { .. })
    }
}

/// Why a provider has stopped a sign-in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionReason {
    /// It wants the person to confirm the account.
    Verification,
    /// The account can't use this.
    Ineligible,
    /// A word that this version doesn't know.
    Other,
}

/// What only the computer itself can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fix {
    /// Signing in again.
    SignInAgain,
    /// Putting another key in the place of this one.
    ReplaceKey,
}

/// A plan of a sign-in or key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// The name, or the provider's own word for the plan.
    pub name: Arc<str>,
    /// The person has set it. Otherwise the vault has found it.
    pub by_person: bool,
}

/// What isn't known, or can't be done, on a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    /// It hasn't answered since the app was started, and is being asked.
    NotYetRead(Arc<ComputerName>),
    /// It doesn't answer. Its last list stays.
    Silent {
        /// The computer.
        computer: Arc<ComputerName>,
        /// When that list was read. `None` if there's none.
        since: Option<Millis>,
    },
    /// It has answered, and not with a list. Its last one stays.
    CantRead {
        /// The computer.
        computer: Arc<ComputerName>,
        /// When that list was read. `None` if there's none.
        since: Option<Millis>,
    },
    /// Its vault answers no phone until somebody allows that there.
    PhoneAccessOff(Arc<ComputerName>),
    /// It has no vault that a phone can read.
    NotOffered(Arc<ComputerName>),
    /// Some of its rows can't be read, or some of what they say.
    RowsUnreadable {
        /// The computer.
        computer: Arc<ComputerName>,
        /// How many.
        count: u32,
    },
}

/// The page of one sign-in or key on one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignInPage {
    /// Which one.
    pub place: Place,
    /// The computer. `None` if it isn't paired any more.
    pub computer: Option<Arc<ComputerName>>,
    /// What is on it.
    pub shows: Shows,
    /// What becomes of the last change. It's there without a row, too: after "Delete" there is none.
    pub change: Option<Changing>,
    /// What isn't known on this computer.
    pub notes: Vec<Note>,
    /// Its list is on the way.
    pub is_reading: bool,
}

/// What the page of a sign-in or key shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shows {
    /// The row.
    Row(Box<Details>),
    /// The computer has said that it isn't there any more, or isn't paired itself.
    Gone,
    /// Nobody can say whether it's there: the list hasn't come yet, or a part of it can't be read.
    NotKnown,
}

/// Everything about one sign-in or key on one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Details {
    /// For each tap on this page.
    pub seen: Seen,
    /// Its name.
    pub name: Arc<str>,
    /// The provider in the Model Catalog, for a picture.
    pub provider: Option<Arc<str>>,
    /// What it is, with its label.
    pub what: What,
    /// The mail address or organization of the account, as the vault has it.
    pub account: Option<Arc<str>>,
    /// Who is signed in: [`account`](Self::account), or the label if there's none. Only for accounts.
    pub signed_in_as: Option<Arc<str>>,
    /// The key is only for this computer.
    pub only_here: bool,
    /// How it stands.
    pub standing: Standing,
    /// What can only be done at the computer itself.
    pub fix: Option<Fix>,
    /// The page of the provider about its condition. It's an `https` address.
    pub link: Option<Arc<str>>,
    /// The plan.
    pub plan: Option<Plan>,
    /// Another plan can be chosen: [`SignIns::open_plans`](crate::SignIns::open_plans).
    pub plan_opens: bool,
    /// How it's paid. `None` for a copy.
    pub cost: Option<ShownCost>,
    /// That can be changed: [`SignIns::open_cost`](crate::SignIns::open_cost).
    pub cost_opens: bool,
    /// The computer's list of plans and prices isn't trusted any more.
    pub prices_withdrawn: bool,
    /// How many different keys there are under this name. Zero if there's nothing to choose.
    pub versions: u32,
    /// One of them can be chosen: [`SignIns::open_versions`](crate::SignIns::open_versions).
    pub versions_open: bool,
    /// Who may use it because the person has allowed it.
    pub access: Vec<Access>,
    /// How many more there are whose name the computer didn't say.
    pub access_unnamed: u32,
    /// The card at the bottom, in its order.
    pub actions: Vec<Action>,
    /// The actions, the sheets and the removal of access work now. They don't while a change is under way, and while the
    /// computer doesn't answer.
    pub can_change: bool,
    /// The computer lets no phone change anything yet.
    pub read_only: bool,
    /// The person has kept this key on another computer only, or is about to, and this one hasn't heard of it yet. Until it
    /// has, "Delete" and "keep it here only" aren't among the [`actions`](Self::actions).
    pub kept_on: Option<KeptOn>,
}

/// The other computer that a key is kept on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptOn {
    /// Which one.
    pub computer: Arc<ComputerName>,
    /// It has done it. Otherwise the change is still on its way, or nobody knows what became of it.
    pub is_done: bool,
}

/// How a sign-in or key is paid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShownCost {
    /// `None` if nobody knows it.
    pub cost: Option<Paid>,
    /// The person has chosen it.
    pub by_person: bool,
}

/// The two ways of paying.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paid {
    /// For each use.
    PerUse,
    /// By a plan, or it's free.
    ByPlan,
}

/// Something that may use a sign-in or key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Access {
    /// For [`Action::RemoveAccess`]. It's never shown.
    pub grant: Arc<str>,
    /// Who.
    pub name: Arc<str>,
    /// It can be removed now.
    pub can_remove: bool,
    /// What becomes of its removal.
    pub change: Option<Changing>,
}

/// The page of one access.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessPage {
    /// It. `None` if it isn't there.
    pub access: Option<Access>,
    /// The computer has said that it isn't there any more.
    pub is_gone: bool,
    /// What becomes of its removal. It's there without the access, too.
    pub change: Option<Changing>,
}

/// What a tap on the page of a sign-in or key does at once. What needs a choice has a [`Sheet`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Tell the vault that the provider's condition is over.
    ClearCondition {
        /// The person has confirmed the account. Otherwise it's only tried again.
        confirmed: bool,
    },
    /// Turn a signed-out one back on.
    TurnBackOn,
    /// Sign out.
    SignOut,
    /// Keep it on its computer only. The others delete their copies.
    KeepOnlyHere,
    /// Share it with all computers again.
    ShareAgain,
    /// Delete it.
    Delete,
    /// Take this permission back. It's never among [`Details::actions`], but with the access itself.
    RemoveAccess(Arc<str>),
}

/// What becomes of a change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Changing {
    /// Which one.
    pub kind: ChangeKind,
    /// How far it is.
    pub state: ChangeState,
}

/// How far a change is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChangeState {
    /// Nothing has left yet: the prices are read once more.
    CheckingPrices,
    /// It's on its way, and the computer hasn't said anything.
    UnderWay {
        /// The computer has asked on this phone who is there, and waits for that.
        waits_for_person: bool,
    },
    /// The computer has said that it's done. The row is read anew.
    Done,
    /// Nobody knows whether it has arrived. The next list decides.
    NotKnown,
    /// The answer was lost, and a list has shown that it happened.
    Happened,
    /// The answer was lost, and a list has shown that it hadn't happened.
    DidNotHappen,
    /// It surely hasn't happened.
    NotDone(NotDone),
}

/// Why a change hasn't happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotDone {
    /// The person has declined when the computer asked who is there.
    Declined,
    /// Nobody has answered when the computer asked who is there.
    NotAnswered,
    /// It has changed before the change arrived, or before it left.
    RowChanged,
    /// It isn't there any more.
    Gone,
    /// It's a copy, and changes happen on another computer.
    HomeElsewhere(Home),
    /// Two computers have saved different keys under this name.
    ChooseVersionFirst,
    /// The computer doesn't share keys with the others yet.
    SyncNotReady,
    /// Sharing is switched off. Say the vault's plain text, if it gave one, and don't offer to try again.
    SyncDisabled {
        /// The vault's sentence, without control characters or markup interpretation.
        message: Option<Arc<str>>,
    },
    /// A newer CortexKit on another computer has changed the key in a way that this computer can't read. It needs an update.
    ComputerTooOld,
    /// The computers never share something of this kind, so it can't be kept on one of them or shared again.
    NeverShared,
    /// The computer couldn't check this phone in time.
    PairingNotRead,
    /// The computer doesn't list this phone. Nothing is registered or sent again by itself: only pairing anew helps.
    PhoneNotListed,
    /// The computer doesn't accept this app.
    PhoneNotAccepted,
    /// The vault answers no phone.
    PhoneAccessOff,
    /// The vault doesn't understand the call.
    NotAccepted,
    /// The vault couldn't save it.
    StoreFailed,
    /// It has to be signed in first.
    SignInFirst,
    /// The computer couldn't be reached, and nothing has left the phone.
    NotReached,
    /// The plans are others than those on the sheet.
    PricesChanged,
    /// The plans couldn't be read once more.
    PricesNotChecked,
    /// The list of plans isn't trusted any more.
    PricesWithdrawn,
    /// Another refusal.
    Refused {
        /// Its code, for the record. `None` if it doesn't look like one.
        code: Option<Arc<str>>,
    },
}

/// Which sheet a choice is for. Each opening has another one.
/// A screen only gives it back, and never makes one up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SheetId(pub u64);

/// The open sheet. It belongs to the row that was on the screen when it was opened, and is over when that one changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    /// For the choice.
    pub id: SheetId,
    /// The sign-in or key.
    pub place: Place,
    /// Its name.
    pub name: Arc<str>,
    /// Its label.
    pub label: Option<Arc<str>>,
    /// What is on it.
    pub shows: SheetShows,
    /// Something can be chosen now.
    pub can_choose: bool,
}

/// What is on a sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SheetShows {
    /// The plans of the provider.
    Plans {
        /// In the catalog's order.
        plans: Vec<PlanChoice>,
        /// The plan that the vault has found, by its name. `None` if the person has set one, or there's none.
        found: Option<Arc<str>>,
        /// The person has set one, and can let the vault find it again: [`SignIns::choose_plan`](crate::SignIns::choose_plan)
        /// without a plan.
        can_find: bool,
    },
    /// How it's paid.
    Cost {
        /// All three.
        choices: Vec<CostChoice>,
    },
    /// The versions of a key.
    Versions {
        /// In the order of the vault.
        versions: Vec<VersionChoice>,
    },
    /// It has to be closed, and nothing was sent.
    Over(SheetOver),
}

/// Why a sheet is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetOver {
    /// The row has changed.
    RowChanged,
    /// The row or its computer is gone.
    Gone,
    /// The plans are others now.
    PricesChanged,
    /// The list of plans isn't trusted any more.
    PricesWithdrawn,
}

/// One plan on the sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanChoice {
    /// The provider's word for it, for [`SignIns::choose_plan`](crate::SignIns::choose_plan).
    pub tier: Arc<str>,
    /// Its name. Without one it's called by its provider and its price, or else by its [`tier`](Self::tier).
    pub name: Option<Arc<str>>,
    /// The provider's name, or its id.
    pub provider: Arc<str>,
    /// The list price.
    pub price: Option<Price>,
    /// It's the plan that the row has. Choosing it changes nothing.
    pub current: bool,
    /// The vault has found this one.
    pub found: bool,
}

/// A list price.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Price {
    /// Its three letters.
    pub currency: Arc<str>,
    /// How many digits of [`minor_units`](Self::minor_units) stand behind the point.
    pub exponent: u32,
    /// The amount without a point.
    pub minor_units: i64,
    /// For how long, such as `month`.
    pub period: Option<Arc<str>>,
}

/// What the person can choose for the cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cost {
    /// The vault uses the plan or the kind of the key. It takes back what the person has chosen.
    Default,
    /// Pay per use.
    PayPerUse,
    /// Covered by a plan.
    CoveredByPlan,
}

/// One choice for the cost.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CostChoice {
    /// Which one.
    pub cost: Cost,
    /// It's chosen already.
    pub current: bool,
    /// It can be chosen. The default can't while the list of prices is withdrawn and the person has nothing to take back.
    pub available: bool,
    /// The monthly allowance that is lost with this choice.
    pub loses: Option<Allowance>,
    /// Nobody will know the cost then, because the list of prices is withdrawn.
    pub leaves_unknown: bool,
}

/// What is free each month with a key that is paid per use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Allowance {
    /// A decimal number, as the vault has it.
    pub amount: Arc<str>,
    /// The vault's word for what is counted, such as `usd` or `request`.
    pub unit: Arc<str>,
}

/// One version of a key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionChoice {
    /// For [`SignIns::choose_version`](crate::SignIns::choose_version). It's never shown.
    pub item: Arc<str>,
    /// The computer that has saved it. `None` if it isn't paired with this phone.
    pub computer: Option<Arc<ComputerName>>,
    /// When it was saved.
    pub created_at: Option<Millis>,
    /// This computer uses it.
    pub in_use: bool,
}
