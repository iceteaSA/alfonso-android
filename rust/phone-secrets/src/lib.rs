//! The saved secrets of a person, on all their computers: seeing them, taking a permission back, adding one, deleting one.
//!
//! A secret is something that a Fonso may use without ever seeing it: a key for a service, a login for a website, the password
//! for `sudo`. The Credential Vault of a computer keeps it, and this crate decides about the page for it. Two mistakes would be
//! bad: **a typed value is found anywhere but in the seal, and something is deleted or revoked that the person didn't have in
//! front of them.**
//!
//! The crate has no connection, clock, thread or storage, and no sentences either: what comes out are codes, moments, names
//! and numbers. **And it has no value.** It knows that a field is filled, how long its content is and what is wrong with it.
//! Only the functions of the module [`seal`] ever see one. They have no state, and they overwrite what they get.
//!
//! "The contract" in this crate is the description of the vault's calls, `docs/wire-contract-v1.md` in the repository
//! `claustrum`. There's one [`Secrets`] for the whole life of the app.
//!
//! ```
//! use phone_secrets::*;
//!
//! let studio = ComputerKey::from("the key of studio");
//! let mut secrets = Secrets::new();
//! secrets.set_computers(vec![Computer {
//!     key: studio.clone(), name: "studio".into(), vault: format!("fed-computer:{}", "1".repeat(32)).into(),
//!     keeps_secrets: Some(true), keeps_alone: Some(true), deletes_elsewhere: false, offers_revoke: true, edits_keys: None,
//! }], 0);
//!
//! // The page opens. First the computer is asked where the secrets are, and then for them.
//! secrets.open(1_000);
//! let Order::Ask(call) = secrets.orders().remove(0) else { panic!("a question") };
//! assert_eq!(call.operation, "secret.home");
//! secrets.ended(call.id, End::Answer(br#"{"home": true, "home_member_id": null, "mode": "fleet"}"#), Now { real: 2_000 });
//! let list = secrets.orders().into_iter().find_map(|order| match order {
//!     Order::Ask(call) if call.operation == "secret.list" => Some(call),
//!     _ => None,
//! }).unwrap();
//! let answer = br#"{"mode": "fleet", "catch_up": {"complete": true}, "secrets": [{
//!     "name": "weather-api", "kind": "agent_api_key", "incarnation": "0123456789abcdef0123456789abcdef", "state": "active",
//!     "host": "api.example.com", "location": "authorization_bearer", "grants": [], "flow_grants": [], "fleet_grants": []}]}"#;
//! secrets.ended(list.id, End::Answer(answer), Now { real: 3_000 });
//! assert_eq!(&*secrets.page(3_000).list.unwrap().cards[0].key.name, "weather-api");
//!
//! // Somebody pastes an address. When they leave the field, it shows what the vault takes.
//! let form = secrets.open_form().unwrap();
//! secrets.edit(form, Edit::Address(0, "https://Maps.example.com/v1/".into()));
//! secrets.edit(form, Edit::LeftAddress(0));
//! let Some(Sheet::Add(page)) = secrets.sheet() else { panic!("the form") };
//! assert_eq!((&*page.addresses[0].address.text, &*page.addresses[0].path.text), ("maps.example.com", "/v1"));
//!
//! // Of the key the form hears only this much.
//! let looked = seal::look(&seal::Typed::new(b"short".to_vec()), &Field::Key);
//! assert_eq!(looked.trouble, Some(ValueTrouble::TooShort { least: 16 }));
//! ```
//!
//! # The rules in short
//!
//! - **One vault at a time.** Computers that share their permissions all have the same list, and the page takes one and stays
//!   with it. Older ones have one home between them. When they contradict each other, nothing is read and nothing is changed.
//! - **What is kept on another computer only stands on the page, too,** as a card of its own that belongs to that computer with
//!   everything on it. So the lists of the others are read beside, and only that is taken from them.
//! - **A secret is kept on one computer as that computer has it.** The person names it. What goes out is the row of its own list,
//!   and only if it has the same versions as the row on the page. Until the others have heard of it, no copy of theirs can be
//!   kept or deleted.
//! - **A sheet is about the vault from whose list it was opened,** and ends when the page goes over to another one.
//! - **A yes is to what stood there.** When the words of a question change, it's another question, and a yes to the old one
//!   does nothing.
//! - **A "Revoke" goes out once.** For a permission on another computer it only begins the removal. An older vault doesn't say
//!   so, and then the phone remembers it until that computer has confirmed. [`RowState::Removed`] comes only from a list.
//! - **What another computer reports is no permission that this vault has checked.** It stands apart, never says that something has
//!   ended, and is ended only by naming the computer, the permission and its record together. A report that has changed, that came
//!   in an earlier session or that can't be told from another one offers nothing.
//! - **A signed delete goes out once.** What would be deleted is compared with the card first. After a lost answer the list
//!   decides, by the name and by which life of the name it is.
//! - **One saving has one seal.** The same bytes go again only when the person asks in the open form. They are never stored
//!   and go only to the vault they are for.
//! - **What a saved key's page does is decided by the shared rules in `key-edit`,** for all apps. `editing` brings them what has come,
//!   and does what they want: once for each press, and only while the page is open.
//! - **What isn't understood is counted and said,** and costs no other row.
//!
//! # What the caller has to do
//!
//! 1. Give the paired computers at the start and whenever they change, and then [restore](Secrets::restore) what is on the
//!    storage. Say when a session [begins or ends](Secrets::session).
//! 2. Say when the page [opens](Secrets::open), also when the app comes back to it, and when it [closes](Secrets::close).
//! 3. After each call into this crate, take the [orders](Secrets::orders) and do them **in their order.** Every call comes back
//!    in [`Secrets::ended`] once. For a change that is [`End::NotKnown`] whenever it may have arrived.
//! 4. **Hold the typed values in one place in memory,** and overwrite them at [`Order::Wipe`]. After the phone was locked, wipe
//!    them, too, and say so with [`Secrets::wiped`]. For each edit, [`look`](seal::look) at the field and hand in only what
//!    that has found.
//! 5. At [`Order::Seal`] seal what is there with fresh randomness, once. A second seal is another secret to the vault.
//! 6. At [`Order::Sign`] prepare the statement, ask the person who they are, and bring the finished parameters.
//! 7. Say when a request of a computer for the person is open on this phone, and when it's over: [`Secrets::asks_person`]. The vault
//!    asks before it keeps a secret on one computer or shares it again, and its answer can take five minutes.
//! 8. Show [`Secrets::page`] and [`Secrets::sheet`] after each call, and once more at [`Page::changes_at`].
//! 9. Say in what [language](Secrets::set_language) the shared rules speak. Only the page of a saved key has their sentences.
//! 10. Keep rows, sheets and orders out of every log. They hold no value, but the names and addresses in them are private.
//!     [`Unexpected`] is made for the record, and so is the code in [`Why::Other`].
//!
//! # The way through the crate
//!
//! `wire` and `list` read answers, `home` decides which vault it is, and `secrets` holds everything and leads every call to its
//! end. `beside` has the lists of the other computers. `reported` has what other computers say that they allowed. `revoke`, `delete`, `keep` and `saving` are the changes, `editing` is the page of a saved key, `service` is the key that an automation waits for. `form`,
//! `address` and `place` have the rules of the fields, and `deposit` makes the bytes that go to a vault, all but the sealed ones:
//! those come from `seal`. `view` is what the page shows, `rows` its types and `why` the reasons. `limits` has every number.

mod address;
mod beside;
mod delete;
mod deposit;
mod editing;
mod form;
mod home;
mod keep;
mod limits;
mod list;
mod orders;
mod place;
mod reported;
mod revoke;
mod rows;
mod saving;
pub mod seal;
mod secrets;
mod service;
mod view;
mod why;
mod wire;

pub use form::Edit;
pub use orders::{Call, CallId, End, NotSigned, Order, Params};
pub use rows::*;
pub use secrets::{Computer, Now, Secrets};
pub use wire::Unexpected;

/// The types of the crate below that the rows are made of.
pub use phone_merge::{ComputerKey, FonsoId, Millis};
