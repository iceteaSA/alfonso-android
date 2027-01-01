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
        write!(to, "not an answer about connections: {}", self.0)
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

/// The answer as it came, bare or inside `{"result": ...}`.
pub(crate) fn raw_of_answer(body: &[u8]) -> Option<&RawValue> {
    if body.len() > limits::ANSWER {
        return None;
    }
    let whole: &RawValue = serde_json::from_slice(body).ok()?;
    match Members::of(whole)?.get("result") {
        Member::Value(result) => Some(result),
        Member::Absent => Some(whole),
        Member::Null | Member::Unclear => None,
    }
}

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

    fn read<T: Deserialize<'a>>(&self, name: &str) -> Option<T> {
        match self.get(name) {
            Member::Value(raw) => serde_json::from_str(raw.get()).ok(),
            _ => None,
        }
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

    /// A number that is never negative.
    pub(crate) fn number(&self, name: &str) -> Option<u64> {
        self.read(name)
    }

    /// A yes or no. `None` if the member isn't there or is something else.
    pub(crate) fn flag(&self, name: &str) -> Option<bool> {
        self.read(name)
    }

    /// The member as it came, for a comparison.
    pub(crate) fn raw(&self, name: &str) -> Option<Arc<str>> {
        match self.get(name) {
            Member::Value(raw) => Some(raw.get().into()),
            _ => None,
        }
    }

    pub(crate) fn list(&self, name: &str) -> Option<Vec<&'a RawValue>> {
        self.read(name)
    }

    pub(crate) fn reasons(&self) -> Option<phone_causes::Reasons> {
        phone_causes::Reasons::in_list(&self.read("causes")?)
    }

    /// The list `name` of a whole answer. Without it, or with more rows than anybody has, the answer is none.
    pub(crate) fn rows(&self, name: &str) -> Result<Vec<&'a RawValue>, Unexpected> {
        let rows = self.list(name).ok_or_else(|| {
            Unexpected::new(format!("the list `{name}` is missing or not a list"))
        })?;
        if rows.len() > limits::ROWS {
            return Err(Unexpected::new(format!("{} rows in `{name}`", rows.len())));
        }
        Ok(rows)
    }

    /// Texts of which each can be read, or `None`.
    pub(crate) fn texts(&self, name: &str) -> Option<Vec<String>> {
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
