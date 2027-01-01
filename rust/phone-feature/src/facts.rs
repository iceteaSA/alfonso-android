//! What everybody needs to know.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

pub use phone_approval::{NotHere, SigningHere};
use phone_changes::OpenResets;
use phone_link::ComputerId;
use phone_merge::AccountMembers;
pub use phone_pictures::{Creature, Offered};
use phone_rooms::OpenRoom;
use phone_views::{
    BoardTrouble, ChatOf, ComputerKey, ComputerName, Doing, Face, FonsoId, Millis, QuestionId,
    Reach, WhereNow, WorkKey,
};
use phone_wire::FleetRow;
use phone_wire::parts::{PARTS, Part};
use phone_wire::services::CLAUSTRUM;

use crate::events::{PageNumber, Session};
use crate::hires::OpenHire;
use crate::owed::{NotOwed, OwedThere};
use crate::told::AllTold;

/// Saved-key labels by the vault's id for each key.
pub type KeyLabels = BTreeMap<Arc<str>, Arc<str>>;

/// The saved-key labels known from each computer's own vault.
pub type SavedLabels = BTreeMap<ComputerKey, KeyLabels>;

/// The facts of one moment, the same for all features.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facts {
    /// What language the app's own pages speak.
    pub language: phone_causes::Language,
    /// How the words on a feature's buttons speak of Android's check of the person: not at all where the app draws the sign of the check.
    pub check_by: approval_words::CheckBy,
    /// The version of the app that draws these pages.
    pub app_version: Arc<str>,
    /// What is added to steady time to age records kept across starts of the app.
    pub lasting_offset: Option<Millis>,
    /// Another number as soon as Android has said that the phone's clock or its time zone is another one. What is today depends on both.
    pub time_changes: u32,
    /// The paired computers, in the order of pairing.
    pub computers: Arc<[Computer]>,
    /// What each paired computer says about this phone's approval key.
    pub approval_keys: Arc<BTreeMap<ComputerKey, approval_standing::View>>,
    /// The vault ids and names of unpaired computers in the account's list.
    pub account_members: AccountMembers,
    /// Every Fonso that some computer names, in the order of the home page's list.
    pub fonsos: Arc<[Fonso]>,
    /// The names of projects that the app already knows.
    pub projects: Arc<BTreeMap<Arc<str>, Arc<str>>>,
    /// The names of saved keys already read from each computer's vault.
    pub saved: Arc<SavedLabels>,
    /// The app is in front. Android's own prompt over it doesn't count as the back.
    pub in_front: bool,
    /// The page of a feature that lies uppermost. `None` when it's a page of the core. A list under a sheet is open and not on top.
    pub on_top: Option<PageNumber>,
    /// The phone is in some network, which needn't reach the internet.
    pub has_network: bool,
    /// Android asks the person for a finger just now, for something that isn't of a feature, such as a card. It has one such prompt, so an
    /// [`Order::Sign`](crate::Order::Sign) or an [`Order::Check`](crate::Order::Check) would end at once.
    pub is_asked_elsewhere: bool,
    /// A check other than the presence sheet's own check is open, including checks of other features.
    pub is_presence_check_busy: bool,
    /// The pictures that the open pages have [asked for](crate::Order::Portraits). See [`face`](Self::face).
    pub portraits: Arc<[(Portrait, Face)]>,
    /// What the computers call this phone when they write down which device has done something. `None` until the phone's keys are open.
    pub own_device: Option<Arc<str>>,
    /// The kind and the version of the [creature](Creature) that a new Fonso gets. The library that draws them says it, so this app can draw
    /// it.
    pub new_creature: (Arc<str>, u32),
    /// Every kind of creature that the same library offers for new Fonsos, in its order.
    pub creatures: Arc<[Offered]>,
    /// Every use of a saved reset that isn't settled, also from before the start of the app. `phone-changes` holds them, and says with
    /// [`may_use`](phone_changes::OpenResets::may_use) which button can be offered.
    pub saved_resets: Arc<OpenResets>,
    /// The hires that the person has pressed for and hasn't put away, also those from before the start of the app. `phone-changes` holds
    /// them, and sends them again by itself where that's right. **`None` as long as nobody knows what the last start has left. A page
    /// mustn't hire before that:** the same hire can be among those, and under a second key the computer would hire a second Fonso.
    pub hires: Option<Arc<[OpenHire]>>,
    /// Every approval that waits for the person, by its computer and its card there. When a computer's answer names a card, this says
    /// whether they can still answer it, and [`GoTo::Approval`](crate::GoTo::Approval) leads there.
    pub waiting: Arc<[(ComputerKey, Arc<str>)]>,
    /// Every question that waits for the person, with the Fonso that it counts for. They are those of the bell and of the page of that
    /// Fonso, also what the person has kept for later. One that belongs to nobody isn't here.
    pub questions: Arc<[(FonsoId, QuestionId)]>,
    /// The review whose notes lie on the screen, while the app is in front. `None` when no page of notes is open, or when its document
    /// has no review yet.
    pub open_review: Option<OpenReview>,
    /// A reply whose review names no document, shown on this question's own page.
    pub question_review: Option<phone_views::ReadReview>,
    /// The exact attachment version visible on the open document page.
    pub open_question_document: Option<phone_views::ReadDocument>,
    /// What the person has [read, put away or muted](crate::Order::Owes) and a computer's list may not say yet, also from before the start of
    /// the app. A page lays it over what the computer has said.
    pub owed: Arc<[OwedThere]>,
    /// What computers have refused of that since the start of the core, the newest last. Only the last few stand here.
    pub not_owed: Arc<[NotOwed]>,
    /// The small things that one feature has [told](crate::Order::Tells) the whole app.
    pub told: AllTold,
    /// What the permissions say about the rules of Service Connections on the computer that an open page has
    /// [asked for](crate::Order::ServiceRules). `None` as long as no page has. When several have, it's what the uppermost one wants, so look
    /// whose they are.
    pub service_rules: Option<Arc<ServiceRules>>,
    /// The room whose page is open: who is in it, how it stands, and what of the person's changes waits there. It comes from the same answers
    /// as the page. `None` while no room is open, and as long as nobody has said anything of it. **A sheet of a feature over that page changes
    /// nothing about it.** [`Order::ReadsRoom`](crate::Order::ReadsRoom) has it read once more.
    pub open_room: Option<Arc<OpenRoom>>,
    /// Why nothing newer comes of the open room although its computer answers, in the word that its page has for it. `None` when all is well,
    /// and as long as nobody knows. Whether the computer answers at all is said by its own [`reach`](Computer::reach).
    pub room_trouble: Option<BoardTrouble>,
    /// The work whose card is open in a Fonso's details. A feature over the card leaves it open and sees the same readings.
    pub open_work: Option<Arc<OpenWork>>,
    /// Form fields whose recordings still have no durable words. See [`Self::speaking`].
    pub speaking_fields: Arc<[(String, String)]>,
}

impl Default for Facts {
    /// Nothing is known. A new Fonso gets the kind that every version of the app can draw.
    fn default() -> Self {
        Self {
            language: Default::default(),
            check_by: approval_words::CheckBy::ThenVerify,
            app_version: "".into(),
            lasting_offset: None,
            time_changes: 0,
            computers: Arc::new([]),
            approval_keys: Arc::default(),
            account_members: Arc::new([]),
            fonsos: Arc::new([]),
            projects: Arc::default(),
            saved: Arc::default(),
            in_front: false,
            on_top: None,
            has_network: false,
            is_asked_elsewhere: false,
            is_presence_check_busy: false,
            portraits: Arc::new([]),
            own_device: None,
            new_creature: ("creature.wild".into(), 1),
            creatures: Arc::new([Offered {
                kind: "creature.wild".into(),
                version: 1,
                versions: vec![1],
            }]),
            saved_resets: Arc::default(),
            hires: None,
            waiting: Arc::new([]),
            questions: Arc::new([]),
            open_review: None,
            question_review: None,
            open_question_document: None,
            owed: Arc::new([]),
            not_owed: Arc::new([]),
            told: AllTold::default(),
            service_rules: None,
            open_room: None,
            room_trouble: None,
            open_work: None,
            speaking_fields: Arc::new([]),
        }
    }
}

impl Facts {
    /// Whether a field is recording or still waiting for its words.
    pub fn speaking(&self, form: &str, name: &str) -> bool {
        self.speaking_fields
            .iter()
            .any(|(its, field)| its == form && field == name)
    }

    /// The age clock at the time of this event. Before the store has opened, it follows the date.
    pub fn lasting(&self, now: crate::Now) -> Millis {
        self.lasting_offset
            .map_or(now.real, |offset| now.steady.saturating_add(offset))
    }

    /// The paired computer with this number.
    pub fn computer(&self, id: ComputerId) -> Option<&Computer> {
        self.computers.iter().find(|its| its.id == id)
    }

    /// Whether this computer asks just now if it's really the person. A change that has gone there waits for them, on this phone.
    pub fn asks_the_person(&self, key: &ComputerKey) -> bool {
        self.told.asks.contains(key)
    }

    /// The paired computer with this key.
    pub fn computer_with_key(&self, key: &ComputerKey) -> Option<&Computer> {
        self.computers.iter().find(|its| its.key == *key)
    }

    /// The computer of this session. `None` when it's over.
    pub fn computer_in(&self, session: Session) -> Option<&Computer> {
        let mut computers = self.computers.iter();
        computers.find(|its| its.session == Some(session))
    }

    /// This Fonso.
    pub fn fonso(&self, id: &FonsoId) -> Option<&Fonso> {
        self.fonsos.iter().find(|its| its.id == *id)
    }

    /// How this portrait looks now, for a page that has [asked for](crate::Order::Portraits) it. Without a file it's the quiet circle: it's
    /// still being fetched or drawn, or nobody can.
    pub fn face(&self, portrait: &Portrait) -> Face {
        let its = self.portraits.iter().find(|(its, _)| its == portrait);
        its.map(|(_, face)| face.clone()).unwrap_or_default()
    }

    /// Whether this approval still waits for the person.
    pub fn waits(&self, computer: &ComputerKey, card: &str) -> bool {
        let mut waiting = self.waiting.iter();
        waiting.any(|(its, one)| its == computer && **one == *card)
    }

    /// Whether the person sees this page: it's uppermost, and the app is in front.
    pub fn is_seen(&self, page: PageNumber) -> bool {
        self.in_front && self.on_top == Some(page)
    }
}

/// A review whose notes lie on the screen: the notes on one document, with their answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenReview {
    /// The computer that has it.
    pub computer: ComputerKey,
    /// The Fonso that has it. **It goes along when that moves to another computer,** and keeps its id.
    pub fonso: FonsoId,
    /// Its id.
    pub review: Arc<str>,
    /// The moment of the newest answer of a Fonso that stands there, in the time of the computer that has it. `None` if there's none. The
    /// notes on the screen can be older than those of the computer, so this says up to where the person has seen them, and the time of day
    /// doesn't.
    pub answered_at: Option<Millis>,
}

/// A paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// Its number in this core. One that is paired anew is another one.
    pub id: ComputerId,
    /// Its public key, which stays the same for ever.
    pub key: ComputerKey,
    /// What the person calls it.
    pub name: Arc<ComputerName>,
    /// What its vault is called in everything that is signed or shared: `fed-computer:` and 32 hex digits, made from the [key](Self::key).
    /// **A vault that calls itself by another name isn't believed.** `None` only for a key that isn't one.
    pub vault: Option<Arc<str>>,
    /// What its own machine is called, in 32 hex digits. With that the computers speak about each other. It came with the pairing or with the
    /// first hello after it, and stays as it is until the next pairing. `None` before that hello, and for an older computer that names none.
    ///
    /// **When two paired computers have the same, it names neither of them.** Whoever has taken one over could have it take the id of another,
    /// and a person who allows something for one computer would read the name of the other.
    pub machine: Option<Arc<str>>,
    /// The session, while there is one. **Its end is the end of everything in it.**
    pub session: Option<Session>,
    /// Whether it answers, as every page of the app says it.
    pub reach: Reach,
    /// What it offers this phone.
    pub offers: Offers,
    /// Its latest answer says the phone needs permission to use this vault, and it offers no vault operations yet.
    pub vault_held: bool,
    /// What the services announced beyond the operations they offer this phone.
    pub extras: phone_wire::services::Extras,
    /// In this session it announces that a phone may review what it asks the person for. `false` without a session.
    pub reviews_presence: bool,
    /// In this session it announces that it knows `marks` on that watch: how much time a request has left, and when all that are open
    /// were sent. `false` without a session. Like everything that a session announces, it can come a moment after the session itself.
    pub marks_presence: bool,
    /// This session's hello says that the presence watch can send display words beside its question.
    pub words_presence: bool,
    /// Whether this phone may sign something that **the computer itself** checks, and with what. That names the session and no pairing.
    pub signing: SigningHere,
    /// Only this connection's explicit proof counts for device administration, not a stored pairing or signing key.
    pub session_proven: bool,
    /// The second key, only while signing is ready and this computer has accepted it in the current session.
    pub tap_key: Option<phone_approval::phone_signed::PublicKey>,
    /// Whether it may sign something that **its vault** checks, such as the delete of a saved key. That names the pairing, and it's ready
    /// only when the vault has taken the phone's keys in this session.
    pub signs_at_vault: SigningHere,
    /// By how much its clock is ahead of the steady one, as far as it's known.
    pub clock_ahead: Option<Millis>,
}

/// What the open work card says about the execution, not what the control service says in reply to a press.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenWork {
    /// The Fonso whose details show it.
    pub fonso: FonsoId,
    /// Which work is shown.
    pub key: WorkKey,
    /// Where it can be read; `None` when no computer is known to have it.
    pub computer: Option<ComputerKey>,
    /// The last execution that can be asked about.
    pub execution: Option<Arc<str>>,
    /// What the row says now.
    pub doing: Doing,
}

/// The rules of Service Connections on one computer, as its list of permissions has them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServiceRules {
    /// The computer.
    pub computer: ComputerKey,
    /// Each rule by its id, always all of them. The list can be an older one, and as long as there's none, this is empty. **So a rule that
    /// isn't here isn't gone. It only can't be removed.**
    pub rules: Vec<(Arc<str>, Removable)>,
}

/// Whether a rule can be removed, and how far that is. The page of the permissions decides it and does it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Removable {
    /// Not from this phone, or not now.
    NotOffered,
    /// [`GoTo::Removal`](crate::GoTo::Removal) leads to the question. It's the same after a removal that has come to nothing, and while nobody
    /// knows whether one has got through.
    Offered {
        /// The computer will want to know who asks before it does it.
        asks_the_person: bool,
    },
    /// The removal is on its way.
    Underway,
    /// The computer keeps the removal until it can do it. The rule is still in force.
    Pending,
    /// The computer has said that it's gone.
    Removed,
}

/// A picture that a page shows of a Fonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Portrait {
    /// Whose.
    pub of: Whose,
    /// How large.
    pub size: PortraitSize,
}

/// Whose picture it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Whose {
    /// A Fonso that some computer names.
    Fonso(FonsoId),
    /// A creature that no computer knows yet, for a Fonso that is only being hired.
    Creature(Creature),
}

/// The size of a picture. The look of the app says how many pixels that is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortraitSize {
    /// In the row of a list.
    Row,
    /// In the head of a sheet or a page.
    Head,
    /// On the page where the look of a new Fonso is picked. Only a [`Creature`](Whose::Creature) is drawn so large: a Fonso keeps the
    /// picture of its [`Head`](Self::Head).
    Large,
}

/// A Fonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fonso {
    /// Its id.
    pub id: FonsoId,
    /// Its name, if some computer has said it.
    pub name: Option<Arc<str>>,
    /// The name that counts where the person signs something for it: the one of the computer that it lives on, and [`name`](Self::name)
    /// if that one says none. `name` is the newest of all computers, and one that somebody has taken over could call it by the name of
    /// another Fonso.
    pub name_at_home: Option<Arc<str>>,
    /// Its face, in the size of the home page's rows. **It's only sure to be drawn for one that the home page shows.** A page asks for the
    /// pictures that it needs with [`Order::Portraits`](crate::Order::Portraits).
    pub face: Face,
    /// The computer that it's on. `None` when nobody knows it, or when that one isn't paired. **It's the last word,** and the computer that
    /// has said it can be silent by now.
    pub on: Option<ComputerId>,
    /// Where it is by the computers that answer at this moment, and the move to another computer that is under way. For a page that must
    /// not say it unless it's certain.
    pub now: WhereNow,
    /// Its chat: the computer, the program and the session there.
    pub chat: ChatOf,
    /// What its project is called. Two projects can have the same name.
    pub project: Option<Arc<str>>,
    /// Which project that is.
    pub project_id: Option<Arc<str>>,
    /// It leads its project.
    pub leads: bool,
    /// The row that its computer has of it, whole: its team, its workspace, its plan, its quiet times, a move of its. **It tells three
    /// things apart:** without a row nobody has said anything, a member that isn't there means that the Fonso has none, and one that is
    /// named in [`left_out`](FleetRow::left_out) couldn't be read.
    pub row: Option<Arc<FleetRow>>,
    /// The pause as shown in lists, if nothing that needs the person takes its place.
    pub pause: Option<phone_views::PauseWords>,
    /// The model of the next message to it. **Only for the Fonso whose chat is open,** because only the chat says it, and `None` until that
    /// one has. As long as nothing about it has changed, it's the same piece.
    pub next_model: Option<Arc<NextModel>>,
    /// What the open chat knows about applying a change during the current turn.
    pub model_change: Option<Arc<ModelChangeState>>,
}

/// Facts from the chat, not a local record of a request to change models.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelChangeState {
    /// The turn that a new choice could affect.
    pub turn: model_change::Turn,
    /// An accepted choice that hasn't taken effect.
    pub pending: Option<model_change::ModelChange>,
}

// Causes contain only JSON values, whose numbers are finite.
impl Eq for ModelChangeState {}

/// The model that the next message to a Fonso would use, in the words of its chat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextModel {
    /// Who offers it, by its id.
    pub provider: Arc<str>,
    /// The model, by its id there.
    pub model: Arc<str>,
    /// The effort that was chosen, if one was.
    pub variant: Option<Arc<str>>,
    /// The effort that is sent when none was chosen. **It's nobody's choice,** so don't send it back as one.
    pub default_variant: Option<Arc<str>>,
    /// The speed. `None` when the chat doesn't say it.
    pub service_tier: Option<Arc<str>>,
    /// For now another model answers in its place.
    pub stands_in: Option<StandIn>,
}

/// One model answers for another one for a while. Both by the ids that `display.model_names` has names for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StandIn {
    /// The one that was chosen.
    pub requested: Arc<str>,
    /// The one that answers.
    pub answered: Arc<str>,
}

/// Which operations a computer offers this phone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Offers {
    known: Arc<BTreeSet<(&'static str, &'static str)>>,
    is_settled: bool,
    has_vault_operation: bool,
}

/// Whether a computer offers something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    /// It does.
    Yes,
    /// It doesn't. It can still come: with an update, or when a service begins.
    No,
    /// Nobody can say it yet: there's no session, or the services of the computer are still starting. **It's no reason to call a
    /// computer too old.**
    NotKnownYet,
}

impl Offers {
    /// These it offers for sure. What isn't among them it doesn't offer if the list `is_settled`, and otherwise it may still come.
    pub fn new(
        known: impl IntoIterator<Item = (&'static str, &'static str)>,
        is_settled: bool,
    ) -> Self {
        let known: BTreeSet<_> = known.into_iter().collect();
        let has_vault_operation = known.iter().any(|(service, _)| *service == CLAUSTRUM);
        Self {
            known: Arc::new(known),
            is_settled,
            has_vault_operation,
        }
    }

    /// The full catalog can offer vault operations that this app doesn't know how to call yet.
    pub fn with_vault_operation(mut self, is_offered: bool) -> Self {
        self.has_vault_operation |= is_offered;
        self
    }

    /// Whether it offers this operation of this service, in the kind in which this app calls it.
    pub fn of(&self, service: &str, operation: &str) -> Offer {
        let mut known = self.known.iter();
        match known.any(|its| *its == (service, operation)) {
            true => Offer::Yes,
            false if self.is_settled => Offer::No,
            false => Offer::NotKnownYet,
        }
    }

    /// Whether it offers any operation of this service that this app calls. Without one, the service isn't there for this phone, whether the
    /// computer doesn't have it or the person has switched all of it off.
    pub fn has_any_of(&self, service: &str) -> bool {
        self.known.iter().any(|(its, _)| *its == service)
    }

    /// Whether at least one operation of the vault is offered to the phone.
    pub fn has_vault_operation(&self) -> bool {
        self.has_vault_operation
    }

    /// Settling a catalog doesn't itself change what a computer offered.
    pub fn same_operations(&self, other: &Self) -> bool {
        self.known == other.known && self.has_vault_operation == other.has_vault_operation
    }

    /// The computer has said everything. What isn't in the list it doesn't offer.
    pub fn is_settled(&self) -> bool {
        self.is_settled
    }

    /// Whether it offers all of these. One that it surely doesn't is enough for [`Offer::No`].
    pub fn all_of(&self, needed: &[(&str, &str)]) -> Offer {
        let each = || (needed.iter()).map(|(service, operation)| self.of(service, operation));
        if each().any(|its| its == Offer::No) {
            Offer::No
        } else if each().all(|its| its == Offer::Yes) {
            Offer::Yes
        } else {
            Offer::NotKnownYet
        }
    }

    /// Only a whole list can establish that a way into the app is unavailable.
    pub fn missing_parts(&self) -> Vec<Part> {
        if !self.is_settled {
            return Vec::new();
        }
        PARTS
            .iter()
            .filter_map(|(part, needs)| {
                (!needs.is_met_by(|operation| self.known.contains(&operation))).then_some(*part)
            })
            .collect()
    }
}
