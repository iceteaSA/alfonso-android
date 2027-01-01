//! A model with its effort and its speed, and what a tap takes.

use std::sync::Arc;

use phone_merge::FonsoId;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::models::Listed;

/// The speed of a model for which nobody has named one.
pub(crate) const STANDARD: &str = "standard";

/// A model as it's chosen for a Fonso, in the words of the computer.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Choice {
    /// Who offers it, by its id.
    pub provider: Arc<str>,
    /// The model, by its id there.
    pub model: Arc<str>,
    /// The effort. `None` when nobody has chosen one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<Arc<str>>,
    /// The speed. `None` when nobody has named one, which is the standard one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_tier: Option<Arc<str>>,
}

impl Choice {
    pub(crate) fn selection(&self) -> model_change::Selection {
        model_change::Selection {
            provider: self.provider.to_string(),
            model: self.model.to_string(),
            variant: self.variant.as_deref().map(str::to_owned),
            service_tier: self.service_tier.as_deref().map(str::to_owned),
        }
    }

    /// The word for its speed.
    pub(crate) fn speed(&self) -> &str {
        self.service_tier.as_deref().unwrap_or(STANDARD)
    }

    /// Whether it's this model, with whatever effort and speed.
    pub(crate) fn is_model(&self, provider: &str, model: &str) -> bool {
        *self.provider == *provider && *self.model == *model
    }

    /// Whether both mean the same.
    pub(crate) fn is(&self, other: &Self) -> bool {
        self.is_model(&other.provider, &other.model)
            && self.variant == other.variant
            && self.speed() == other.speed()
    }

    /// Whether the computer has what was wanted here. An effort that nobody has named can be any.
    pub(crate) fn is_met_by(&self, said: &Self) -> bool {
        self.is_model(&said.provider, &said.model)
            && (self.variant.is_none() || self.variant == said.variant)
            && self.speed() == said.speed()
    }
}

impl From<model_change::Selection> for Choice {
    fn from(its: model_change::Selection) -> Self {
        Self {
            provider: its.provider.into(),
            model: its.model.into(),
            variant: its.variant.map(Into::into),
            service_tier: its.service_tier.map(Into::into),
        }
    }
}

/// What the person takes with a tap on this model. What the tap doesn't name keeps its value if the model is the `current` one and has it.
/// Otherwise it's the effort that is sent when nobody chooses, and the standard speed or the first one that the model has.
pub(crate) fn taken(
    row: &Listed,
    effort: Option<Arc<str>>,
    speed: Option<Arc<str>>,
    current: Option<&Choice>,
) -> Choice {
    let same = current.filter(|its| its.is_model(&row.provider, &row.model));
    let keeps = |value: fn(&Choice) -> &Option<Arc<str>>, all: &[Arc<str>]| {
        let value = value(same?);
        let has_it = value.as_ref().is_none_or(|value| all.contains(value));
        has_it.then(|| value.clone())
    };
    let variant = match effort {
        Some(effort) => Some(effort),
        None => {
            keeps(|its| &its.variant, &row.variants).unwrap_or_else(|| row.default_variant.clone())
        }
    };
    let service_tier = match speed {
        Some(speed) => Some(speed),
        None => keeps(|its| &its.service_tier, &row.service_tiers).unwrap_or_else(|| {
            let mut all = row.service_tiers.iter();
            let standard = all.find(|its| ***its == *STANDARD);
            standard.or(row.service_tiers.first()).cloned()
        }),
    };
    Choice {
        provider: row.provider.clone(),
        model: row.model.clone(),
        variant,
        service_tier,
    }
}

/// What `runner_head.set_model` takes.
pub fn set_model(fonso: &FonsoId, choice: &Choice) -> String {
    json!({ "agent_id": fonso.as_str(), "model": choice }).to_string()
}

/// What `runner_head.set_model` takes when the choosing rules also name the moment or basis.
pub fn change_model(
    fonso: &FonsoId,
    choice: &Choice,
    model_from: Option<model_change::ModelFrom>,
    model_basis: Option<&str>,
) -> String {
    #[derive(Serialize)]
    struct Params<'a> {
        agent_id: &'a str,
        model: &'a Choice,
        #[serde(skip_serializing_if = "Option::is_none")]
        model_from: Option<model_change::ModelFrom>,
        #[serde(skip_serializing_if = "Option::is_none")]
        model_basis: Option<&'a str>,
    }
    json!(Params {
        agent_id: fonso.as_str(),
        model: choice,
        model_from,
        model_basis
    })
    .to_string()
}

/// What `agent.details` takes.
pub fn details_of(fonso: &FonsoId) -> String {
    json!({ "agentId": fonso.as_str() }).to_string()
}
