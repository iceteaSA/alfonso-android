//! A computer and an account service on this machine, for tests of everything that talks to real ones.
//!
//! They speak the real protocol: real handshakes, frames and signatures, built from `cortexkit-fed-core`, which has both
//! sides of it. What the services of the computer say is up to the test. Nothing here waits for a fixed time.
//!
//! - [`FakeComputer`] listens on `127.0.0.1`. It offers operations, answers calls, serves watches, and can restart, rotate,
//!   move, forget the phone or fall silent. It [shows a code](FakeComputer::shows_code) and pairs with the phone that has scanned
//!   it: the person [types the words](FakeComputer::types), declines, or does nothing. It [adds a phone](FakeComputer::adds) for
//!   which somebody has begun at another computer, and that one [compares the code](FakeComputer::confirms). With [`CAN_OFFER`] it
//!   [offers others](FakeComputer::offers_to_pair) to a phone that it's paired with.
//!   With [`CHATS`] and [`has_chats`](FakeComputer::has_chats) it takes messages with files.
//!   With [`READABLE`] and [`serves_chats`](FakeComputer::serves_chats) its chats can be read.
//! - [`FakeService`] is the account's service: signing in by each way, joining with and without the approval of another device,
//!   the signed list of devices, the grants for the relay and the relay itself, and the ends of an account.
//!   [`instead`](FakeService::instead) lets the next answer be any other one, or none. [New devices](FakeService::somebody_joins),
//!   removals and linked accounts wait there for the answer of a phone, and the notices about them for its receipt. A phone can
//!   take itself off the account, see [`has_left`](FakeService::has_left). [Somebody can delete the account](FakeService::somebody_deletes),
//!   and a phone can stop it.
//! - [`FakeHost`] is a host somewhere in the web, for what is sent to a given address. It answers as the test says.
//! - [`FakeLeaver`] stands in for the client library's call that tells a removed computer that the phone has left.
//! - [`FakePhone`] is the store of a phone that is signed in and paired, as the driver needs it, or of
//!   [an empty one](FakePhone::empty).
//!
//! # From an empty phone to a session
//!
//! 1. `FakePhone::empty(&service, folder)`, and a driver with its [`parts`](FakePhone::parts).
//! 2. Any way to sign in. The code in each mail is [`MAILED`]. [`returns_from`](FakeService::returns_from) is the person at GitHub's
//!    page, and [`google_token`](FakeService::google_token) what Google gives.
//! 3. `service.lists(&[Device::new(computer.key(), "studio")])`, for only a computer of the account can be paired.
//! 4. `phone.finds(&computer)`, because no code may name an address of this machine, and then the code from
//!    `computer.shows_code()`.
//! 5. `computer.types(&words)` with the words that the phone shows, and the person's yes on the phone.
//!
//! All of them run in the Tokio runtime whose handle they get. Their functions return at once and can be called from any
//! thread. Whoever wants to know what has happened waits with [`until`](FakeComputer::until) for a line in the log.

mod account;
mod chats;
mod comparing;
mod computer;
mod deleting;
mod departing;
mod devices;
mod host;
mod leaving;
mod offering;
mod pairing;
mod phone;
mod removing;
mod routes;
mod service;
mod signing_keys;
mod talks;
mod wire;

pub use account::{Instead, MAILED};
pub use chats::CHATS;
pub use computer::{Asked, FakeComputer, Offer, Reply, Seen};
pub use departing::{Dialed, FakeLeaver, LeaverSeen};
pub use devices::Waiting;
pub use host::{Arrived, FakeHost, HostSays};
pub use offering::{CAN_OFFER, Offered};
pub use pairing::Code;
pub use phone::{FakePhone, Folder};
pub use service::{ACCOUNT, Device, FakeService, ServiceSeen};
pub use signing_keys::{Certificate, KEY_LIST_ROUTE};
pub use talks::{BEHIND, READABLE};
