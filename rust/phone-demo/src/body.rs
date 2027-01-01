//! The files of a world, ready to be sent: where something is filled in is found once, when the world is loaded.

use std::collections::BTreeMap;

use phone_core::Millis;
use serde_json::Value;

/// A file of a world.
#[derive(Debug)]
pub(crate) enum Body {
    /// JSON, with places that are filled in.
    Filled(Template),
    /// Anything else, byte for byte.
    AsItIs(Vec<u8>),
}

/// JSON with its open places.
#[derive(Debug, Default)]
pub(crate) struct Template {
    pieces: Vec<Piece>,
}

#[derive(Debug)]
enum Piece {
    Text(String),
    Mark(Mark),
}

/// What stands for a value until it's sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Mark {
    /// `@count`: how often something has changed at the computer.
    Count,
    /// `@now`: the present moment of the world.
    Now,
    /// `@phone`: the fingerprint of the phone in this invented account.
    Phone,
    /// `@list.name`: a whole list.
    List(String),
    /// `@text` or `@answers.name`: a parameter, or a member of one. `@n` and `@id` are among them, because they have their own
    /// meaning only in a value that is being added to a list.
    Parameter(Vec<String>),
}

impl Mark {
    /// Reads a text. `None` for one that isn't a mark, such as `@juniper, look`.
    pub fn read(text: &str) -> Option<Self> {
        let names: Vec<&str> = text.strip_prefix('@')?.split('.').collect();
        let is_part = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-';
        let is_name = |name: &&str| !name.is_empty() && name.bytes().all(is_part);
        if !names.iter().all(is_name) {
            return None;
        }
        Some(match names.as_slice() {
            ["count"] => Self::Count,
            ["now"] => Self::Now,
            ["phone"] => Self::Phone,
            ["list", name @ ..] if !name.is_empty() => Self::List(name.join(".")),
            names => Self::Parameter(names.iter().map(|&name| name.to_owned()).collect()),
        })
    }

    fn is_only(&self, one: &str) -> bool {
        matches!(self, Self::Parameter(names) if names[..] == [one])
    }
}

/// A list of a computer. Its values were filled in when they were added, and never change again.
#[derive(Clone, Debug, Default)]
pub(crate) struct List {
    /// The values with commas between them.
    text: String,
    pub count: usize,
}

impl List {
    pub fn add(&mut self, value: &str) {
        if self.count > 0 {
            self.text.push(',');
        }
        self.text.push_str(value);
        self.count += 1;
    }
}

/// What the open places get.
pub(crate) struct Filling<'a> {
    pub count: u64,
    pub now: Millis,
    pub phone: Option<&'a str>,
    pub lists: &'a BTreeMap<String, List>,
    /// The parameters of the call that has made the change. Null when there are none.
    pub params: &'a Value,
    /// The place in the list and the new id of a value that is being added.
    pub added: Option<(usize, String)>,
}

impl Template {
    /// The JSON with its marks found.
    pub fn new(value: &Value) -> Self {
        let mut template = Self::default();
        template.write(value);
        template
    }

    /// All marks in it.
    pub fn marks(&self) -> impl Iterator<Item = &Mark> {
        self.pieces.iter().filter_map(|piece| match piece {
            Piece::Mark(mark) => Some(mark),
            Piece::Text(_) => None,
        })
    }

    /// Whether a value that is added needs a new id.
    pub fn wants_an_id(&self) -> bool {
        self.marks().any(|mark| mark.is_only("id"))
    }

    /// The finished JSON. What is filled in isn't looked at again.
    pub fn fill(&self, with: &Filling<'_>) -> String {
        let mut text = String::new();
        for piece in &self.pieces {
            let mark = match piece {
                Piece::Text(plain) => {
                    text.push_str(plain);
                    continue;
                }
                Piece::Mark(mark) => mark,
            };
            match (mark, &with.added) {
                (Mark::Count, _) => text.push_str(&with.count.to_string()),
                (Mark::Now, _) => text.push_str(&with.now.to_string()),
                (Mark::Phone, _) => text.push_str(&Value::from(with.phone).to_string()),
                (Mark::List(name), _) => {
                    text.push('[');
                    if let Some(list) = with.lists.get(name) {
                        text.push_str(&list.text);
                    }
                    text.push(']');
                }
                (mark, Some((place, _))) if mark.is_only("n") => text.push_str(&place.to_string()),
                (mark, Some((_, id))) if mark.is_only("id") => {
                    text.push_str(&Value::from(id.as_str()).to_string());
                }
                (Mark::Parameter(names), _) => {
                    let mut names = names.iter();
                    let value = names.try_fold(with.params, |value, name| value.get(name));
                    text.push_str(&value.unwrap_or(&Value::Null).to_string());
                }
            }
        }
        text
    }

    fn write(&mut self, value: &Value) {
        match value {
            Value::Array(values) => {
                self.plain("[");
                for (place, value) in values.iter().enumerate() {
                    if place > 0 {
                        self.plain(",");
                    }
                    self.write(value);
                }
                self.plain("]");
            }
            Value::Object(members) => {
                self.plain("{");
                for (place, (name, value)) in members.iter().enumerate() {
                    if place > 0 {
                        self.plain(",");
                    }
                    // A name is never a mark.
                    self.plain(&Value::from(name.as_str()).to_string());
                    self.plain(":");
                    self.write(value);
                }
                self.plain("}");
            }
            Value::String(text) => match Mark::read(text) {
                Some(mark) => self.pieces.push(Piece::Mark(mark)),
                None => self.plain(&value.to_string()),
            },
            value => self.plain(&value.to_string()),
        }
    }

    fn plain(&mut self, text: &str) {
        if let Some(Piece::Text(last)) = self.pieces.last_mut() {
            last.push_str(text);
        } else {
            self.pieces.push(Piece::Text(text.to_owned()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_is_a_whole_value_and_nothing_else() {
        let parameter = |names: &[&str]| {
            let names = names.iter().map(|&name| name.to_owned());
            Some(Mark::Parameter(names.collect()))
        };
        for (text, mark) in [
            ("@count", Some(Mark::Count)),
            ("@now", Some(Mark::Now)),
            ("@phone", Some(Mark::Phone)),
            ("@list.oak-1_b", Some(Mark::List("oak-1_b".into()))),
            ("@text", parameter(&["text"])),
            ("@answers.name", parameter(&["answers", "name"])),
            ("@n", parameter(&["n"])),
            ("@juniper, look", None),
            ("@", None),
            ("@.name", None),
            ("@answers.", None),
            ("@two..dots", None),
            ("somebody@example.test", None),
            ("@café", None),
        ] {
            assert_eq!(Mark::read(text), mark, "{text}");
        }
    }

    #[test]
    fn what_was_filled_in_is_not_looked_at_again() {
        let template = Template::new(
            &serde_json::json!({"@now": "@text", "phone": "@phone", "said": "a \"@count\""}),
        );
        let filled = template.fill(&Filling {
            count: 3,
            now: 5,
            phone: Some("fbb9909c372069e8fb2edcbd4ef1f17a"),
            lists: &BTreeMap::new(),
            params: &serde_json::json!({"text": "@now \"quoted\""}),
            added: None,
        });
        assert_eq!(
            filled,
            r#"{"@now":"@now \"quoted\"","phone":"fbb9909c372069e8fb2edcbd4ef1f17a","said":"a \"@count\""}"#
        );
    }
}
