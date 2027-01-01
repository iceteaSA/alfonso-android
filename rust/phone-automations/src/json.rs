//! Reading JSON member by member, so that one broken member doesn't cost its neighbours.

use std::{fmt, sync::Arc};

use serde::{
    Deserialize, Deserializer,
    de::{MapAccess, Visitor},
};
use serde_json::value::RawValue;

use crate::limits;

/// Why a whole answer can't be read.
///
/// Its text names members and positions and never quotes the answer, so it can go to a log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unexpected(String);

impl Unexpected {
    pub(crate) fn new(reason: impl Into<String>) -> Self {
        Self(reason.into())
    }

    /// What is wrong, in one line.
    pub fn reason(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Unexpected {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "not an answer about automations: {}", self.0)
    }
}

impl std::error::Error for Unexpected {}

/// What stands under one name in an object.
pub(crate) enum Member<'a> {
    /// The name isn't there.
    Absent,
    /// The name is there with `null`.
    Null,
    /// The name is there more than once, and nobody can say which of them counts.
    Unclear,
    /// One value, still unread.
    Value(&'a RawValue),
}

/// An object's members, each still unread.
pub(crate) struct Members<'a>(Vec<(String, &'a RawValue)>);

impl<'a> Members<'a> {
    /// The whole answer. It may be bare or stand inside `{"result": ...}`.
    pub(crate) fn of_answer(body: &'a [u8]) -> Result<Self, Unexpected> {
        if body.len() > limits::ANSWER {
            return Err(Unexpected::new(format!("{} bytes long", body.len())));
        }
        let raw: &RawValue = serde_json::from_slice(body).map_err(|error| {
            let (line, column) = (error.line(), error.column());
            Unexpected::new(format!("broken JSON (line {line}, column {column})"))
        })?;
        let not_an_object = || Unexpected::new("not an object");
        let members = Self::of(raw).ok_or_else(not_an_object)?;
        match members.get("result") {
            Member::Value(result) => Self::of(result).ok_or_else(not_an_object),
            _ => Ok(members),
        }
    }

    /// `None` if it isn't an object.
    pub(crate) fn of(raw: &'a RawValue) -> Option<Self> {
        serde_json::from_str(raw.get()).ok()
    }

    pub(crate) fn get(&self, name: &str) -> Member<'a> {
        let mut found = self.0.iter().filter(|(member, _)| member == name);
        match (found.next(), found.next()) {
            (None, _) => Member::Absent,
            (Some(_), Some(_)) => Member::Unclear,
            (Some((_, raw)), None) if raw.get() == "null" => Member::Null,
            (Some((_, raw)), None) => Member::Value(raw),
        }
    }

    pub(crate) fn has(&self, name: &str) -> bool {
        self.0.iter().any(|(member, _)| member == name)
    }

    pub(crate) fn read<T: Deserialize<'a>>(&self, name: &str) -> Option<T> {
        match self.get(name) {
            Member::Value(raw) => serde_json::from_str(raw.get()).ok(),
            _ => None,
        }
    }

    pub(crate) fn reasons(&self) -> Option<phone_causes::Reasons> {
        phone_causes::Reasons::in_list(&self.read("causes")?)
    }

    /// A text as it came, also an empty one.
    pub(crate) fn text(&self, name: &str) -> Option<String> {
        self.read(name)
    }

    /// Something that is only compared and sent back. It's never changed: one that is too long is none.
    pub(crate) fn id(&self, name: &str) -> Option<Arc<str>> {
        let id = self.text(name)?;
        (!id.trim().is_empty() && id.len() <= limits::ID).then(|| id.into())
    }

    pub(crate) fn number(&self, name: &str) -> Option<i64> {
        self.read(name)
    }

    pub(crate) fn is_true(&self, name: &str) -> bool {
        self.read(name) == Some(true)
    }

    pub(crate) fn is_false(&self, name: &str) -> bool {
        self.read(name) == Some(false)
    }

    pub(crate) fn list(&self, name: &str) -> Option<Vec<&'a RawValue>> {
        self.read(name)
    }

    pub(crate) fn object(&self, name: &str) -> Option<Self> {
        match self.get(name) {
            Member::Value(raw) => Self::of(raw),
            _ => None,
        }
    }
}

impl<'de> Deserialize<'de> for Members<'de> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        struct Each;

        impl<'de> Visitor<'de> for Each {
            type Value = Members<'de>;

            fn expecting(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
                to.write_str("an object")
            }

            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
                let mut members = Vec::new();
                while let Some(member) = map.next_entry()? {
                    members.push(member);
                }
                Ok(Members(members))
            }
        }

        from.deserialize_map(Each)
    }
}
