//! A toy world for a feature: a loop, computers and a person, all by chance from one seed.
//!
//! [`run`] lets a [`Toy`] live through many short lives. In each, computers answer late, twice, wrongly or not at all; they lose their
//! session, restart, refuse, are updated, or are unpaired; a Fonso moves; the app goes to the back or ends at any moment; and a person
//! opens the page, does something on it, leaves, and locks the phone. Other features take the places at a computer, the web answers late,
//! and some pictures never come. After each step the world looks whether the feature has kept each [`Promise`],
//! and at the end whether everything has come to rest and the page shows what the computers have.
//!
//! What a feature has to bring is its [`Toy`]: how its computers answer, what a person does on its page, and the promises that only
//! it has. The seed and the last steps stand in the message of a failure, and [`run_one`] lives the same life again.

mod dice;
mod hiring;
mod loops;
mod made;
mod owing;

use std::ops::Range;
use std::sync::Arc;

use phone_approval::{NotHere, SigningHere};
use phone_changes::{Call, Owed, Tap as KnownTap};
use phone_recovery::AskPasskey;
use phone_rooms::OpenRoom;
use phone_views::{ComputerKey, FonsoId, Now, QuestionId, RoomId, WhereNow};
use phone_wire::FleetRow;

use crate::events::{Fetched, PageNumber};
use crate::facts::{Facts, NextModel, OpenReview, Removable};
use crate::feature::Feature;
use crate::owed::SawNotices;
use crate::random::Random;

pub use dice::Dice;
use loops::World;
pub use made::{computer, fonso};

/// The steps of one life.
const STEPS: usize = 120;

type OpenOf<T> = <<T as Toy>::Feature as Feature>::Open;
type InputOf<T> = <<T as Toy>::Feature as Feature>::Input;
type PageOf<T> = <<T as Toy>::Feature as Feature>::Page;

/// What a computer says to a call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    /// It answers. The whole body.
    Body(Vec<u8>),
    /// It refuses with this code.
    Refused(&'static str),
    /// The same with everything that can belong to it.
    RefusedWith {
        /// The code.
        code: &'static str,
        /// As JSON.
        detail: Option<Vec<u8>>,
        /// The computer's sentence.
        message: Option<String>,
    },
}

/// A feature and the world around it. The computers in it have the state, by their keys.
pub trait Toy {
    /// The feature.
    type Feature: Feature;

    /// A new one, as at each start of the app.
    fn begins(&self, random: Random) -> Self::Feature {
        Self::Feature::new(random)
    }

    /// What the person opens the page with. `None` when there's nothing to open it with.
    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<OpenOf<Self>>;

    /// What the person does on the page that they see. `None` when they only look.
    fn does(&mut self, page: &PageOf<Self>, dice: &mut Dice) -> Option<InputOf<Self>>;

    /// What this computer answers to a question.
    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said;

    /// What a watch says about how things stand now. It's sent when the watch is opened, and again whenever it's something else than
    /// the last one. `None` when it says nothing.
    fn frame(&mut self, computer: &ComputerKey, call: &Call) -> Option<Vec<u8>>;

    /// The code with which this computer refuses a watch, always and not by chance: for a feature that does without one that an older
    /// computer doesn't have.
    fn refuses(&self, computer: &ComputerKey, call: &Call) -> Option<&'static str> {
        let _ = (computer, call);
        None
    }

    /// Does what the person has tapped, once, and says what the computer answers. **A [hire](crate::Order::Hire) comes here, too, and comes
    /// again:** the same bytes, until an answer has reached the phone. The computer has to know its key, and to hire once.
    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said;

    /// The same for a tap that `phone-changes` knows by itself. Only a feature that gives one needs it.
    fn changes_what_is_known(&mut self, computer: &ComputerKey, tap: &KnownTap) -> Said {
        let _ = (computer, tap);
        Said::Refused("not_known")
    }

    /// The computer hears of something that it was [owed](crate::Order::Owes). It can come long after the person has done it, and it comes once.
    /// Only a feature that owes something needs it.
    fn hears_of(&mut self, computer: &ComputerKey, what: &Owed) -> Said {
        let _ = (computer, what);
        Said::Refused("not_known")
    }

    /// The feature has [said](crate::Order::SawNotices) what the list of this computer has. With a text the promise is broken: what is there
    /// isn't so. A notice whose alert goes by mistake is never read.
    fn saw_notices(&self, computer: &ComputerKey, saw: &SawNotices) -> Result<(), String> {
        let _ = (computer, saw);
        Ok(())
    }

    /// What the public catalog says to this path. Only a feature that asks it needs this.
    fn fetches(&mut self, path: &str) -> Fetched {
        let _ = path;
        Fetched {
            status: 404,
            body: Vec::new(),
        }
    }

    /// Whether the phone may sign for this computer in its session. Only a feature that has something signed needs it.
    fn may_sign(&self, computer: &ComputerKey) -> SigningHere {
        let _ = computer;
        SigningHere::Not(NotHere::Preparing)
    }

    /// The second key already registered for the current session, if the toy computer knows one.
    fn tap_key(
        &self,
        computer: &ComputerKey,
        session: crate::Session,
    ) -> Option<phone_approval::phone_signed::PublicKey> {
        let _ = (computer, session);
        None
    }

    /// Whether the phone may sign for this computer's vault in its session. Only a feature that has something signed for one needs it.
    fn may_sign_at_vault(&self, computer: &ComputerKey) -> SigningHere {
        let _ = computer;
        SigningHere::Not(NotHere::Preparing)
    }

    /// The vault of this computer is told the phone's keys once more. With a code it refuses them.
    fn registers(&mut self, computer: &ComputerKey) -> Result<(), &'static str> {
        let _ = computer;
        Ok(())
    }

    /// The private key with which the phone seals. Only the feature that [`SEALS`](Feature::SEALS) needs it.
    fn deposit_key(&self) -> Option<[u8; 32]> {
        None
    }

    /// Whether this call may leave a second time without a new touch, byte for byte. **For everybody else a tap is sent once.** This is for
    /// something sealed that a vault knows again by its id: after a lost answer the same bytes go once more in each new session, at a start
    /// of the app, and when the page opens. The vault then says that it has them already, and nothing happens twice. It's also for a call
    /// that a vault has refused without looking at it, because it didn't know the phone's keys: it goes once more when the vault has them.
    fn may_go_again(&self, call: &Call) -> bool {
        let _ = call;
        false
    }

    /// The approvals that wait at the computers, by the computer and the card. Only a feature whose answers name one needs it.
    fn waiting(&self) -> Vec<(ComputerKey, Arc<str>)> {
        Vec::new()
    }

    /// The questions that wait for the person, each with its Fonso. Only a feature that looks at them needs it.
    fn questions(&self) -> Vec<(FonsoId, QuestionId)> {
        Vec::new()
    }

    /// The review whose notes the person has on the screen, wherever they have opened it. Only a feature that wants to know what they have
    /// seen needs it.
    fn open_review(&self) -> Option<OpenReview> {
        None
    }

    /// The row that the computer of this Fonso has of it, while it's there. Only a feature that looks into the row needs it.
    fn row(&self, fonso: &FonsoId) -> Option<Arc<FleetRow>> {
        let _ = fonso;
        None
    }

    /// What the open chat of this Fonso says about its next message. Only a feature that looks at it needs it.
    fn next_model(&self, fonso: &FonsoId) -> Option<Arc<NextModel>> {
        let _ = fonso;
        None
    }

    /// Where this Fonso is by the computers that answer, and whether it's moving. `on` is the one that has it in this world, which moves a
    /// Fonso from one moment to the next. Only a feature that must not be wrong about it needs this.
    fn where_now(&self, fonso: &FonsoId, on: &ComputerKey) -> WhereNow {
        let _ = (fonso, on);
        WhereNow::default()
    }

    /// What the permissions of this computer say about its rules of Service Connections, as the core reads them for a page that
    /// [asks for them](crate::Order::ServiceRules). Only a feature that does needs it. How far a removal is, the world says itself.
    fn service_rules(&self, computer: &ComputerKey) -> Vec<(Arc<str>, Removable)> {
        let _ = computer;
        Vec::new()
    }

    /// The room whose page is open, as it was read last. Only a feature about a room needs it. It can lag behind what the computer has, as
    /// long as it catches up.
    fn open_room(&self) -> Option<Arc<OpenRoom>> {
        None
    }

    /// The feature wants the open room read [once more](crate::Order::ReadsRoom).
    fn reads_the_room(&mut self, room: &RoomId, mark: u64) {
        let _ = (room, mark);
    }

    /// The work whose card is open, as read by this phone.
    fn open_work(&self) -> Option<Arc<crate::OpenWork>> {
        None
    }

    /// The feature wants its work's card read again.
    fn reads_the_work(&mut self, fonso: &crate::FonsoId, work: &crate::WorkKey) {
        let _ = (fonso, work);
    }

    /// The person was led to the [question](crate::GoTo::Removal) about this rule and has said yes, and the computer removes it.
    fn removes(&mut self, computer: &ComputerKey, module: &str, id: &str) {
        let _ = (computer, module, id);
    }

    /// The person's signature under these bytes.
    fn signs(&mut self, bytes: &[u8]) -> Vec<u8> {
        let _ = bytes;
        vec![48; 70]
    }

    /// The second key signs these bytes, without asking the person to unlock it.
    fn signs_by_tap(&mut self, bytes: &[u8]) -> crate::SignEnd {
        let _ = bytes;
        crate::SignEnd::NotPossible(phone_approval::NoCheck::Other)
    }

    /// The passkey that answers to this question, by its id and with the value that it gives for the input. A question for a new one makes it.
    /// `None` when there's none that fits. Only a feature that asks for one needs it.
    fn has_a_passkey(&mut self, ask: &AskPasskey) -> Option<(Vec<u8>, Vec<u8>)> {
        let _ = ask;
        None
    }

    /// The person has saved this file. Only a feature that writes one needs it.
    fn saves_a_file(&mut self, name: &str, bytes: &[u8]) {
        let _ = (name, bytes);
    }

    /// The file that the person chooses, whole. `None` when they choose none.
    fn chooses_a_file(&mut self, dice: &mut Dice) -> Option<Vec<u8>> {
        let _ = dice;
        None
    }

    /// The code with which this computer ends a watch that stands. It's asked after each step for each open watch, and `None` lets it
    /// stand. For a service that ends its watches by itself.
    fn ends(&mut self, computer: &ComputerKey, call: &Call) -> Option<&'static str> {
        let _ = (computer, call);
        None
    }

    /// The time, once at the beginning and whenever it has gone on, for computers in which something begins or runs out. It's the time of
    /// the computers: both clocks say the same, and it always goes on, whatever happens to the clocks of the phone.
    fn is_now(&mut self, now: Now) {
        let _ = now;
    }

    /// Something has changed on a computer by itself.
    fn moves(&mut self, dice: &mut Dice);

    /// Whether it asks and watches also without an open page. Few features have to.
    fn works_alone(&self) -> bool {
        false
    }

    /// Its own promises, after each step. `page` is the one that the person sees, once there is one.
    fn holds(&self, page: Option<&PageOf<Self>>, facts: &Facts) -> Result<(), String> {
        let _ = (page, facts);
        Ok(())
    }

    /// Every computer that is paired has answered for a while, and nothing has changed since. So the page that was opened with `what` has
    /// to show how things are there. **An answer that was lost or too slow is no excuse:** the page asks again by itself, or it says that
    /// it couldn't be read, and only then may this let it pass.
    fn is_right(
        &self,
        what: &OpenOf<Self>,
        page: &PageOf<Self>,
        facts: &Facts,
    ) -> Result<(), String>;
}

/// What every feature owes, whatever it does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Promise {
    /// A number names one thing for ever.
    NumbersAreUsedOnce,
    /// Without an open page nothing is asked or watched, and what was is forgotten in the same moment.
    NothingIsAskedForAClosedPage,
    /// One thing that the person does leads to one tap or one hire at most, and nothing else leads to one.
    TapsAreSentOnce,
    /// After [`Wakes`](crate::Event::Wakes) it names a later moment or none.
    MomentsPass,
    /// Only the open page is shown and ended.
    ThePageIsTheOpenOne,
    /// Each call stands in the table of operations with the right kind, and each change in its list.
    CallsAreListed,
    /// It asks the web only if it [may](crate::Feature::FETCHES), and only for a path at the catalog.
    ItFetchesOnlyWhatItMay,
    /// No two of its rows in the bell have the same code, computer and moment.
    RowsAreDifferent,
    /// It hires only when it's known which hires the last start has left. Otherwise the same words could go out under a second key.
    ItHiresOnlyWhenTheLastOnesAreKnown,
    /// It takes the key for a seal only if it [may](crate::Feature::SEALS).
    ItSealsOnlyIfItMay,
    /// It [tells](crate::Order::Tells) the app only what it has [named](crate::Feature::TELLS).
    ItTellsOnlyWhatIsItsOwn,
    /// It [owes](crate::Order::Owes) a computer only what a feature may owe.
    ItOwesOnlyWhatItMay,
    /// It says that the person [sees](crate::Order::SawNotices) a list only while its page is open and the app is in front.
    OnlyWhatIsShownIsSeen,
    /// What lasts takes no more room than the feature has [named](crate::Feature::LASTS).
    LastingThingsAreSmall,
    /// One event doesn't lead to orders without an end, and a calm world isn't busy.
    ItComesToRest,
    /// When everything has calmed down, no question waits, and the open page is there.
    NothingWaitsInTheEnd,
    /// One of the toy's own, in its words.
    ItsOwn(String),
}

/// A promise that wasn't kept.
#[derive(Clone, Debug)]
pub struct Broken {
    /// Which one.
    pub promise: Promise,
    /// In which life.
    pub seed: u64,
    /// What has happened just before, the newest last.
    pub steps: Vec<String>,
}

/// Lives one life for each seed. **It panics with the first promise that is broken.**
pub fn run<T: Toy>(toy: impl Fn(&mut Dice) -> T, seeds: Range<u64>) {
    for seed in seeds {
        if let Err(broken) = run_one(&toy, seed) {
            let steps = broken.steps.join("\n  ");
            panic!(
                "life {seed} has broken a promise: {:?}\n  {steps}",
                broken.promise
            );
        }
    }
}

/// Lives one life.
pub fn run_one<T: Toy>(toy: impl Fn(&mut Dice) -> T, seed: u64) -> Result<(), Broken> {
    let mut dice = Dice::new(seed);
    let toy = toy(&mut dice);
    let mut world = World::new(toy, dice);
    let ended = world.lives(STEPS);
    ended.map_err(|promise| Broken {
        promise,
        seed,
        steps: world.steps.into(),
    })
}

/// The page as the person has it.
struct Page<T: Toy> {
    number: PageNumber,
    what: OpenOf<T>,
    shown: Option<PageOf<T>>,
    is_on_top: bool,
}
