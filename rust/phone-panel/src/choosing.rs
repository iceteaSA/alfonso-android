//! Connects one model decision to the panel's readings and what the person saw.

use model_change::{Around, ButtonId, Choosing, Facts, Model, Pays};
use phone_causes::{Language, Of, Piece, Sentence};
use phone_merge::Millis;

use crate::choice::{Choice, STANDARD};
use crate::events::AskId;
use crate::page::{ChangeButton, ChangeLine, ChangeLineKind, ChangeSheet, DecisionId};
use crate::rows::Names;

#[derive(Debug)]
pub(crate) struct ChoosingModel {
    pub rules: Choosing,
    pub facts: Facts,
    pub picked: Choice,
    pub waiting: Option<model_change::ModelChange>,
    pub seen: DecisionId,
    pub asked: Option<(AskId, model_change::AskId)>,
    pub slow_at: Option<Millis>,
}

impl ChoosingModel {
    pub fn sheet(&self, around: &Around<'_>) -> Option<ChangeSheet> {
        use model_change::LineKind;
        let sheet = self.rules.sheet(around)?;
        Some(ChangeSheet {
            seen: self.seen,
            title: sheet.title,
            lines: sheet
                .lines
                .into_iter()
                .map(|line| ChangeLine {
                    says: line.says,
                    kind: match line.kind {
                        LineKind::Reading => ChangeLineKind::Reading,
                        LineKind::Holds => ChangeLineKind::Holds,
                        LineKind::Problem => ChangeLineKind::Problem,
                        LineKind::Cost => ChangeLineKind::Cost,
                    },
                })
                .collect(),
            buttons: sheet
                .buttons
                .into_iter()
                .map(|button| ChangeButton {
                    id: button.id.as_str().into(),
                    title: button.title,
                    below: button.below,
                    filled: button.filled,
                })
                .collect(),
        })
    }
}

pub(crate) fn button(word: &str) -> Option<ButtonId> {
    [
        ButtonId::Now,
        ButtonId::AfterTurn,
        ButtonId::Change,
        ButtonId::Keep,
        ButtonId::TryAgain,
        ButtonId::Cancel,
        ButtonId::Close,
    ]
    .into_iter()
    .find(|id| id.as_str() == word)
}

pub(crate) fn named(
    names: &Names,
    choice: &Choice,
    default_effort: Option<&str>,
    language: Language,
) -> Model {
    let name = names.model(&choice.provider, &choice.model).to_string();
    let mut pieces = vec![Piece::Name {
        text: name.clone(),
        of: Of::Model,
        id: Some(choice.model.to_string()),
    }];
    let effort = choice.variant.as_deref().or(default_effort);
    let speed = Some(choice.speed()).filter(|speed| *speed != STANDARD);
    for text in effort.into_iter().chain(speed) {
        pieces.push(Piece::Words(" · ".to_owned()));
        pieces.push(Piece::Name {
            text: text.to_owned(),
            of: Of::Other,
            id: None,
        });
    }
    Model {
        selection: choice.selection(),
        name,
        full: Sentence { language, pieces },
    }
}

pub(crate) fn pays(per_token: Option<bool>) -> Pays {
    match per_token {
        Some(true) => Pays::ByUse(None),
        Some(false) => Pays::Plan(None),
        None => Pays::Unknown,
    }
}

pub(crate) struct Unnamed;

impl model_change::Names for Unnamed {
    fn name(&self, _: Of, _: &str) -> Option<String> {
        None
    }
}
