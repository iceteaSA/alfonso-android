//! Android's catalog, transport and screen controls for the shared Mail rules.

mod catalog;
mod transport;
/// The page model and screen controls that cross into Android.
pub mod view;

pub use catalog::{Catalog, Computer};
pub use mail_page::{self as rules, Private};
pub use transport::{CHANGES, answer, call, tapped};
pub use view::{Control, Controls, MailPage, OnMail, SideEffect};
