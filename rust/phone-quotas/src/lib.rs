//! How much of a person's subscriptions is left, over all their computers, and using a saved reset.
//!
//! On each computer a service called Usage Limits reads the providers and keeps what they say. The page asks all computers and shows one
//! list. **A number stands there only if a computer has reported it, one account stands there once, and one hold never uses two
//! resets.** What isn't known is said and never shown as zero.
//!
//! [`Quotas`] is a state machine without a connection, a clock, a thread or a file, and without sentences: what comes out are numbers,
//! moments, names and codes. There's one for the whole life of the app, so the page opens with what it knew last.
//!
//! ```
//! use phone_quotas::*;
//!
//! let now = Now { steady: 0, real: 1_800_000_000_000, lasting: 1_800_000_000_000 };
//! let mut quotas = Quotas::new(now);
//! let studio = Computer {
//!     key: "the key of studio".into(), number: ComputerId(1), is_here: true,
//!     offers: Some(Offers { reading: true, watch: true, reset: true }),
//! };
//! quotas.handle(Event::Computers(vec![studio]), now);
//! let orders = quotas.handle(Event::InFront(true), now);
//! // From now on a notice says when there is something new.
//! let [Order::Watch { .. }, Order::Read { id, .. }] = orders[..] else { panic!("it's watched and read") };
//!
//! let answer = br#"{"completeProviders": ["codex"], "result": [{"provider": "codex", "account": "a1", "personId": "p1",
//!     "accountInfo": {"email": "ada@example.com"}, "fetchedAt": "2027-01-15T08:00:00Z",
//!     "savedResets": {"availableCount": 2},
//!     "usage": {"primary": {"usedPercent": 100, "windowMinutes": 300, "resetsAt": "2027-01-15T10:00:00Z"}}}]}"#;
//! assert_eq!(quotas.handle(Event::Read(id, Came::Answer(answer.to_vec())), now), []);
//!
//! let page = quotas.page();
//! let row = &page.cards[0].accounts[0];
//! assert_eq!((row.limits[0].used_percent, row.limits[0].tone), (100.0, Tone::UsedUp));
//!
//! // The person opens the account and holds the button.
//! quotas.handle(Event::Open(row.key.clone()), now);
//! let resets = quotas.account().unwrap().resets.unwrap();
//! assert_eq!((resets.available, &resets.rows[0].button), (2, &Some(Button::Hold)));
//! let orders = quotas.handle(Event::Held { account: row.key.clone(), kind: None }, now);
//! // It goes to `phone-changes`, which writes it down before it leaves.
//! let [Order::UseReset { id, .. }] = orders[..] else { panic!("it goes") };
//! let end = HoldEnd::Answer(br#"{"result": {"outcome": "reset", "person_id": "p1"}}"#.to_vec());
//! let orders = quotas.handle(Event::HoldEnded { id, end, open: OpenResets::default() }, now);
//! assert!(matches!(orders[..], [Order::Read { .. }]), "the numbers are others now");
//! assert_eq!(quotas.account().unwrap().resets.unwrap().rows[0].outcome, Some(ResetOutcome::Reset));
//! ```
//!
//! # The rules in short
//!
//! - **One account stands there once.** `join` has the rules for when two rows are the same one, and which reading counts.
//! - **Nothing is put together from two readings of one account,** and no credit is added up.
//! - **Older numbers never take the place of newer ones** of the same computer, whether the answer was late or the computer was off.
//! - **Nothing jumps under a finger.** The list stays as it is until the finger has left. Only the state of a reset changes.
//! - **Unknown is never 0 or 100.** A pool that nobody measures has no number, and a word for its price that isn't known means that it
//!   costs money.
//! - **A button is only there if `phone-changes` would send it.** Both ask [`OpenResets::may_use`].
//! - **A lost answer can be asked about for one day.** After that the page says once that nobody knows, and the next hold is a new one.
//! - **Whether a hold has used one or an earlier one has, the answer says,** by the moment in it.
//! - **An open page follows its account by its identity.** When the computer names the people of an account otherwise, the page says that
//!   the person has to choose again, and offers nothing until then.
//!
//! # What the caller has to do
//!
//! 1. Say which computers there are, whether each is here, and what it offers: [`Event::Computers`].
//! 2. Give the lines of `phone-changes` at the start, and [`Event::Resets`] whenever they change. With the end of a hold they come in the
//!    same event.
//! 3. Do the [`Order`]s, and bring back exactly one end for each reading and each hold.
//! 4. Send [`Event::Tick`] at [`Quotas::wake_at`], after everything else that waits.
//! 5. Show the page anew after each event. It's made of what is held, and nothing is read for it.
//! 6. Keep pages, keys and orders out of every log: they hold names and addresses, and their `Debug` shows them.
//!
//! # The way through the crate
//!
//! `read` reads an answer, `lane` holds the last one of a computer and decides when it's asked again, and `join` makes one list of all.
//! `resets` goes from the button to what became of a hold. `quotas` joins them, `view` makes the pages, and `rows` has their types.
//! `limits` has every span of time.

mod events;
mod join;
mod lane;
mod limits;
mod names;
mod quotas;
mod read;
mod resets;
mod rows;
mod view;

pub use events::{Came, Computer, Event, HoldEnd, HoldId, Offers, Order, ReadId, WatchId};
pub use quotas::Quotas;
pub use rows::*;
pub use view::{CauseOf, SayTrouble};

/// The types of the crates below that the events and pages are made of.
pub use phone_changes::{
    ComputerId, Now, OpenReset, OpenResets, ResetState, SavedReset, UseSavedReset,
};
/// The same.
pub use phone_merge::{ComputerKey, Millis};
