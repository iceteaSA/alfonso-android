//! Adding a computer to the phone's account, through the orders of `phone-add`.

mod adapter;
mod noticing;
mod said;
mod storage;

pub(crate) use adapter::Adding;
pub use adapter::{
    AddingOnce, AddingOrder, AddingReport, AddingRoster, AddingScope, AddingTicket,
    can_add_computers_by_code,
};
pub use said::{
    AddingButton, AddingFacts, AddingMark, AddingPage, AddingPrompt, BeforeAdding, Country,
    OnAdding, PendingAddRemoval,
};
pub(crate) use storage::{AdditionWish, StoreOrder, StoreReport};
