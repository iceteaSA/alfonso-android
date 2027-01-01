//! The sign-ins and keys that a person's computers use, and ten changes to them.
//!
//! Each computer has a vault with sign-ins (ChatGPT, Claude) and keys (Exa, Cerebras). When one of them breaks, everything
//! that uses it stops. This crate makes one list out of the vaults of all paired computers, a page for each sign-in on each
//! computer, and the calls that change something there. Two mistakes would be bad: a change that goes to another computer or
//! another row than the one on the screen, and a word like "signed out" or "deleted" that no computer has said.
//!
//! The vault answers `connectors.list` and takes the changes, `manage.*`. The Model Catalog on the same computer answers
//! `plan.prices`. "The contract" in this crate is the vault's description of its calls, `docs/wire-contract-v1.md` of the
//! repository `claustrum`.
//!
//! The crate has no connection, clock, thread or file, and no sentences either: what comes out are codes, moments, names and
//! orders. There's one [`SignIns`] for the whole life of the app.
//!
//! ```
//! use phone_signins::*;
//!
//! let studio = ComputerKey::from("the key of studio");
//! let mut all = SignIns::new();
//! let offers = Offers::of(["connectors.list", "manage.logout"]);
//! let orders = all.set_computers(vec![Computer {
//!     key: studio.clone(), name: "studio".into(), vault: None, offers: Some(offers),
//! }]);
//! assert!(orders.asks.is_empty(), "nobody is looking yet");
//!
//! // The page opens: every computer is read.
//! let orders = all.open();
//! let row = |state| format!(r#"{{"rows": [{{"id": "oauth:anthropic:work", "incarnation": "7f", "kind": "account",
//!     "name": "Claude", "label": "work", "category": "ai_models", "status": {{"state": "{state}"}}}}]}}"#);
//! all.heard(orders.asks[0].id, Came::Answer(row("ok").as_bytes()), 5_000);
//! let page = all.page(5_000);
//! assert_eq!((page.groups[0].kind, &*page.groups[0].rows[0].names[0]), (GroupKind::AiModels, "Claude"));
//!
//! // A tap brings back what was on the screen, and one call goes out.
//! let place = page.groups[0].rows[0].place.clone();
//! let Shows::Row(shown) = all.sign_in(&place).shows else { panic!("a row") };
//! assert_eq!(shown.actions, [Action::SignOut]);
//! let orders = all.tap(&shown.seen, &Action::SignOut);
//! let call = &orders.calls[0];
//! assert_eq!((&call.computer, call.kind.operation()), (&studio, "manage.logout"));
//! assert_eq!(call.params, r#"{"id":"oauth:anthropic:work","incarnation":"7f"}"#);
//!
//! // The computer has done it. What stands on the row changes only with its list.
//! let heard = all.ended(call.id, End::Answer(br#"{"state_changed": true}"#));
//! assert_eq!(all.sign_in(&place).change.unwrap().state, ChangeState::Done);
//! all.heard(heard.orders.asks[0].id, Came::Answer(row("signed_out").as_bytes()), 6_000);
//! assert_eq!(all.page(6_000).groups[0].rows[0].standing, Standing::SignedOut);
//! ```
//!
//! # The rules in short
//!
//! - **An account is the same on two computers** if the vault that keeps it and its id are the same. **A key is the same** if
//!   its id and the set of its versions are, and if it's neither for one computer only nor in conflict. Anything else stays a
//!   row of its own, and two rows of one computer always do.
//! - **A row shows the worst state of its computers,** in this order: it works, it's signed out, the provider has stopped it,
//!   an unknown state, the key is refused, it needs a new sign-in, it's damaged.
//! - **Each change belongs to one computer.** So a row with several has a page for each, and a copy offers nothing.
//! - **A tap is about the row that was on the screen,** with everything that it said. If one thing on it is different now,
//!   nothing leaves.
//! - **A call leaves once.** After a lost answer a list that was asked for later decides, and until then nothing else can be
//!   changed there.
//! - **One change at a time** for each row, and for each permission, which can stand on several rows.
//! - **A key is kept on one computer only as that computer has it,** and never where it's damaged or where a version has to
//!   be chosen first, because the others delete their copies. Until they have heard of it, no copy of theirs can be kept or
//!   deleted.
//! - **A computer that doesn't answer keeps its rows,** and nothing can be changed there.
//! - **A plan is saved only while the plans on the sheet are still those that are served,** under the same trust.
//! - **What can't be read costs only itself.** A broken row is counted, and as long as there's one, no missing row is called
//!   gone.
//!
//! # What the caller has to do
//!
//! 1. Give the paired computers at the start and whenever one, its name or what it offers changes:
//!    [`SignIns::set_computers`].
//! 2. Say what the person does: [`open`](SignIns::open), [`visit`](SignIns::visit), [`leave`](SignIns::leave),
//!    [`close`](SignIns::close), a tap, a sheet and its choice. Say when the app [comes back](SignIns::comes_back) to the
//!    front, and when a computer is [there again](SignIns::connected).
//! 3. Make everything in the [`Orders`] that come back. Bring each [`Ask`] back exactly once with [`SignIns::heard_at`], also when
//!    nothing has come. A computer without a session is waited for like for every tap: 30 seconds.
//!    One that you give up when the page is closed goes to [`SignIns::forgets`] in its place.
//! 4. Make every [`Call`] once, and never again by itself. Its answer can take as long as [`ChangeKind::waits`] says, because
//!    the computer may ask who is there. After a doubt find out what became of it, and bring the end back with
//!    [`SignIns::ended`]. A refusal of the vault is brought as the whole answer.
//! 5. Say when a request of a computer for the person is open on this phone, and when it's over:
//!    [`SignIns::asks_person`]. This crate never answers one.
//! 6. Make the shown page, and [the sheet](SignIns::sheet), anew after each of these calls, and at [`Page::changes_at`].
//! 7. Keep rows, asks and calls out of every log: they hold mail addresses, and their `Debug` shows them. [`Unexpected`] is
//!    made for the record, and so is the code in [`NotDone::Refused`].
//! 8. Write nothing of it to the disk. The lists come anew with each start of the app.
//!
//! # The way through the crate
//!
//! `json` and `held` read a list, and `prices` the plans of a provider. `join` makes the rows of all computers, and `view` what
//! the screen shows of them. `taps`, `sheets` and `change` go from the tap to the end. `signins` holds everything, and
//! `limits` says how much is taken from outside.

mod change;
mod held;

/// Saved credentials by id and the label the person gave each in this vault's list.
pub fn saved_labels(
    body: &[u8],
) -> Option<std::collections::BTreeMap<std::sync::Arc<str>, std::sync::Arc<str>>> {
    let list = held::read_list(body).ok()?.ok()?;
    Some(
        list.rows
            .into_iter()
            .filter_map(|row| Some((row.id, row.label?)))
            .collect(),
    )
}
mod join;
mod json;
mod limits;
mod prices;
mod rows;
mod sheets;
mod signins;
mod taps;
mod view;
mod words;
mod work;

pub use change::ChangeKind;
pub use json::Unexpected;
pub use rows::*;
pub use signins::{
    Ask, AskId, Asked, Call, CallId, Came, Computer, Heard, Offers, Orders, SignIns,
};
pub use taps::End;
#[doc(hidden)]
pub use work::Work;

/// The types of the crate below that the rows are made of.
pub use phone_merge::{ComputerKey, Millis};
