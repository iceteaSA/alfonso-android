//! What stays in memory of a Fonso, and how far its change is.

use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId};

use crate::answers::NotChanged;
use crate::choice::Choice;
use crate::details::Details;
use crate::events::{ChangeFacts, ChangeId, NextModel, Stands};
use crate::page::{Below, Line, Shown, Speed};
use crate::rows::Names;

/// How far the last change is.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum Change {
    /// There's none, or it's done and the details say it.
    #[default]
    None,
    /// It has gone out.
    Out {
        id: ChangeId,
        wish: Choice,
        /// The newest choice since then. It goes out when this one has ended.
        waits: Option<Choice>,
    },
    /// The computer has done it, and the details have to say it.
    Done(Choice),
    /// Its answer was lost, and the details have to say what is so.
    Lost {
        wish: Choice,
        /// The person has read already that nobody knows it, and has opened the panel again to see.
        was_told: bool,
    },
    /// The details have said another model than this one, so nobody knows whether the change still comes.
    NotKnown(Choice),
    Failed(NotChanged),
}

/// A Fonso as it was known last.
#[derive(Debug)]
pub(crate) struct Held {
    pub fonso: FonsoId,
    pub stands: Stands,
    /// The computer that the details are from.
    pub on: Option<ComputerKey>,
    pub details: Option<Details>,
    pub next: Option<Arc<NextModel>>,
    pub change_facts: Option<Arc<ChangeFacts>>,
    pub change: Change,
}

impl Held {
    pub fn new(fonso: FonsoId) -> Self {
        Self {
            fonso,
            stands: Stands::default(),
            on: None,
            details: None,
            next: None,
            change_facts: None,
            change: Change::None,
        }
    }

    /// The model that its computer has named last.
    pub fn model(&self) -> Option<&Choice> {
        self.details.as_ref()?.model.as_ref()
    }

    /// The choice that is checked in the list: nothing moves until a change is sent.
    pub fn checked(&self) -> Option<&Choice> {
        match &self.change {
            Change::Out { wish, .. } => Some(wish),
            Change::Done(wish) | Change::Lost { wish, .. } => Some(wish),
            Change::None | Change::NotKnown(_) | Change::Failed(_) => self.model(),
        }
    }

    /// Takes what the computer says now. The question for it has left after the last change had ended.
    pub fn hears(&mut self, details: Details) {
        let met = |wish: &Choice| {
            let model = details.model.as_ref();
            model.is_some_and(|model| wish.is_met_by(model))
        };
        self.change = match std::mem::take(&mut self.change) {
            // Somebody else may have chosen another one since. The line says it.
            Change::Done(_) => Change::None,
            Change::Lost { wish, was_told } if !met(&wish) && !was_told => Change::NotKnown(wish),
            Change::Lost { .. } => Change::None,
            Change::NotKnown(wish) if met(&wish) => Change::None,
            change => change,
        };
        self.details = Some(details);
    }

    /// The person has seen the panel and closes it. What it has told isn't told again.
    pub fn is_closed(&mut self) {
        self.change = match std::mem::take(&mut self.change) {
            Change::Failed(_) => Change::None,
            Change::NotKnown(wish) => Change::Lost {
                wish,
                was_told: true,
            },
            change => change,
        };
    }

    pub fn line(&self, names: &Names) -> Line {
        let Some(details) = &self.details else {
            return Line::NotKnown;
        };
        let next = self.next.as_deref();
        let Some(model) = &details.model else {
            let shown = next.map(|next| shown(&next.model, next.default_variant.as_ref(), names));
            return Line::Fixed(shown);
        };
        // While another model is on its way, the chat can speak of either.
        let is_settled = !details.waits()
            && !matches!(
                self.change,
                Change::Out { .. } | Change::Done(_) | Change::Lost { .. }
            );
        let next = next
            .filter(|next| is_settled && model.is_model(&next.model.provider, &next.model.model));
        let sent = next.and_then(|next| next.default_variant.as_ref());
        Line::Chosen(shown(model, sent, names))
    }

    /// The quiet line, as far as it isn't about what tells the model apart.
    pub fn below(&self) -> Option<Below> {
        Some(match &self.change {
            Change::Out { .. } | Change::Done(_) => Below::Changing,
            Change::Lost { .. } => Below::Checking,
            Change::NotKnown(_) => Below::NotChanged(NotChanged::NotKnown),
            Change::Failed(why) => Below::NotChanged(*why),
            Change::None if self.details.as_ref().is_some_and(Details::waits) => {
                Below::FromTheNextMessage
            }
            Change::None => return None,
        })
    }
}

/// `sent` is the effort that is sent when none was chosen.
pub(crate) fn shown(model: &Choice, sent: Option<&Arc<str>>, names: &Names) -> Shown {
    let speed = Speed::of(model.speed());
    Shown {
        provider: model.provider.clone(),
        model: model.model.clone(),
        name: names.model(&model.provider, &model.model),
        effort: model.variant.as_ref().or(sent).cloned(),
        speed: Some(speed).filter(|speed| *speed != Speed::Standard),
    }
}
