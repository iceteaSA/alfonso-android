//! What the panel hears, and what it can order.

use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId};

use crate::choice::Choice;
use crate::json::Unexpected;
use crate::models::Models;
use crate::page::{DecisionId, Speed};

/// A reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AskId(pub u64);

/// A change that has gone out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChangeId(pub u64);

/// Something that has happened.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// The panel of this Fonso opens. One that was open has got its [`Closes`](Self::Closes) before.
    Opens(FonsoId),
    /// The panel closes.
    Closes,
    /// Where this Fonso is, and whether its computer is there.
    Stands(FonsoId, Stands),
    /// Its computer says something else in the row of this Fonso than before. What the panel shows can have changed with it.
    RowChanged(FonsoId),
    /// What the open chat of this Fonso says about its next message.
    NextModel(FonsoId, Arc<NextModel>),
    /// What the open chat knows about taking another model, and who the question names.
    ChangeFacts(FonsoId, Arc<ChangeFacts>),
    /// Whether the app is in front. It is at first.
    InFront(bool),
    /// What the catalog calls some models.
    Names(Vec<Name>),
    /// The end of [`Order::ReadDetails`]: the body, or `None` when there's none, for whatever reason.
    Read(AskId, Option<Vec<u8>>),
    /// The end of [`Order::ReadModels`]: the list, or `None` when there's none.
    Models(AskId, Option<Models>),
    /// The end of a read of model change costs.
    Costs(AskId, CostRead),
    /// The end of [`Order::Change`].
    Ended(ChangeId, End),
    /// The person does something.
    Does(OnPanel),
    /// The moment has come that [`Panel::wake_at`](crate::Panel::wake_at) has named.
    Tick,
}

/// Where a Fonso is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stands {
    /// The computer that it's on. `None` when nobody knows it.
    pub computer: Option<ComputerKey>,
    /// The session with that one, by a number that no other session has.
    pub session: Option<u64>,
    /// Whether that computer offers the details of a Fonso.
    pub details: Offered,
    /// Whether it offers the list of models.
    pub models: Offered,
    /// Whether it offers a reading of the costs of a model change.
    pub costs: Offered,
}

/// A report from the chat and the app for the model decision.
#[derive(Clone, Debug, PartialEq)]
pub struct ChangeFacts {
    /// The language of the app.
    pub language: model_change::Language,
    /// Whose chat it is, by its displayed name.
    pub about: model_change::About,
    /// The turn that a new choice could affect.
    pub turn: model_change::Turn,
    /// An accepted choice that hasn't taken effect.
    pub pending: Option<model_change::ModelChange>,
}

/// What returned from a read of model change costs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CostRead {
    /// The body of the answer, bare or in its `{"result": ...}`.
    Answered(Vec<u8>),
    /// The read was refused or failed.
    Lost,
    /// This computer does not offer this read.
    NotOffered,
}

/// Whether a computer offers something.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Offered {
    /// It does.
    Yes,
    /// It doesn't.
    No,
    /// Nobody can say it yet.
    #[default]
    NotKnownYet,
}

/// The model that the next message to a Fonso would use, as its chat says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextModel {
    /// The model, with the effort and the speed if any was chosen.
    pub model: Choice,
    /// The effort that is sent when none was chosen.
    pub default_variant: Option<Arc<str>>,
    /// For now another model answers in place of the chosen one.
    pub stands_in: Option<StandIn>,
}

/// One model answers for another one, both by the ids that the catalog has for them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StandIn {
    /// The one that was chosen.
    pub requested: Arc<str>,
    /// The one that answers.
    pub answered: Arc<str>,
}

/// What the catalog calls a model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    /// Its id: who offers it and its word there, as `provider/model`.
    pub id: Arc<str>,
    /// Its name.
    pub name: Arc<str>,
    /// What the one who offers it is called.
    pub provider: Option<Arc<str>>,
    /// The effort that the id names, if it names one.
    pub variant: Option<Arc<str>>,
}

/// What the person does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnPanel {
    /// They tap the line of the model, and the list opens.
    OpensList,
    /// They go back to the panel.
    ClosesList,
    /// What stands in the search field now, all of it.
    Searches(Arc<str>),
    /// They tap the row of a model. That closes the list.
    TapsRow {
        /// See [`Listed::provider`](crate::Listed::provider).
        provider: Arc<str>,
        /// See [`Listed::model`](crate::Listed::model).
        model: Arc<str>,
    },
    /// They tap one of its efforts. The list stays, for a second tap.
    TapsEffort {
        /// See [`Listed::provider`](crate::Listed::provider).
        provider: Arc<str>,
        /// See [`Listed::model`](crate::Listed::model).
        model: Arc<str>,
        /// The effort of the chip.
        effort: Arc<str>,
    },
    /// They tap one of its speeds. The list stays.
    TapsSpeed {
        /// See [`Listed::provider`](crate::Listed::provider).
        provider: Arc<str>,
        /// See [`Listed::model`](crate::Listed::model).
        model: Arc<str>,
        /// The speed of the chip.
        speed: Speed,
    },
    /// "Try again", below a list that couldn't be read.
    TriesAgain,
    /// Opens the sheet for the waiting change that was shown.
    OpensChange(DecisionId),
    /// Takes back the waiting change that was shown, from its accessibility action.
    KeepsModel(DecisionId),
    /// Presses a button on exactly the sheet that was shown.
    PressesChange {
        /// Identifies the sheet and the costs that were shown on it.
        seen: DecisionId,
        /// The id of the button, as [`ChangeButton`](crate::ChangeButton) has it. It's the same in every language.
        button: Arc<str>,
    },
    /// Dismisses the sheet, or a read that has not opened it yet.
    ClosesChange,
}

/// How a change has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// The computer has answered. The whole body.
    Answered(Vec<u8>),
    /// It has refused.
    Refused {
        /// The code.
        code: String,
        /// What belongs to it, as JSON.
        detail: Option<Vec<u8>>,
    },
    /// Surely nothing has happened.
    NotSent,
    /// The same, because the phone couldn't write it down.
    NotStored {
        /// The phone's storage is full.
        is_full: bool,
    },
    /// Nobody knows whether it was done.
    MayHaveRun,
}

/// Something to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    /// Ask with `agent.details`. The params are [`details_of`](crate::details_of).
    ReadDetails {
        /// For the end.
        id: AskId,
        /// About whom.
        fonso: FonsoId,
        /// In which session.
        session: u64,
    },
    /// Ask with `route.head_choices`.
    ReadModels {
        /// For the end.
        id: AskId,
        /// In which session.
        session: u64,
        /// The service that runs the Fonso.
        module: Arc<str>,
        /// The program, if the service has several.
        harness: Option<Arc<str>>,
    },
    /// Read what a pick would cost with `runner_head.model_change_costs`.
    ReadCosts {
        /// The phone's id for this reading, across all picks.
        id: AskId,
        /// In which session.
        session: u64,
        /// About whom.
        fonso: FonsoId,
        /// What was picked.
        choice: Choice,
    },
    /// Nobody waits for this reading any more.
    Forget(AskId),
    /// Choose this model with `runner_head.set_model`, **once and never again by itself.** The params are
    /// [`set_model`](crate::set_model). No two are out for the same Fonso.
    Change {
        /// For the end, which counts also after the panel was closed.
        id: ChangeId,
        /// For whom.
        fonso: FonsoId,
        /// The computer.
        computer: ComputerKey,
        /// What.
        choice: Choice,
        /// When the choice counts. `None` as long as nobody knows if the computer takes `model_from`; then it counts from the next turn.
        model_from: Option<model_change::ModelFrom>,
        /// The opaque basis of the costs that were accepted, if any.
        model_basis: Option<String>,
    },
    /// Details couldn't be read, for the record.
    Unreadable(Unexpected),
}
