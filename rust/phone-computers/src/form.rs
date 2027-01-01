//! Whether an answer says something else than the last one.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use serde_json::Value;

/// What is another value with each answer, also when nothing has happened on the computer: when it was read, when each part was asked for its
/// health last, and the memory and the processor of each.
const ALWAYS_OTHERS: [&str; 4] = ["read_at_ms", "checked_at_ms", "resources", "cpu_last_hour"];

/// The same number for two answers that differ only in measurements. It counts only inside of one process. `None` if it isn't JSON.
pub(crate) fn form(answer: &[u8]) -> Option<u64> {
    let value: Value = serde_json::from_slice(answer).ok()?;
    let mut hasher = DefaultHasher::new();
    add(&value, &mut hasher);
    Some(hasher.finish())
}

fn add(value: &Value, to: &mut DefaultHasher) {
    match value {
        Value::Null => 0u8.hash(to),
        Value::Bool(one) => (1u8, one).hash(to),
        // As it's written. The service writes a number that is the same in the same way.
        Value::Number(one) => (2u8, one.to_string()).hash(to),
        Value::String(one) => (3u8, one).hash(to),
        Value::Array(all) => {
            (4u8, all.len()).hash(to);
            all.iter().for_each(|one| add(one, to));
        }
        Value::Object(members) => {
            // The order of the members says nothing.
            let mut members: Vec<_> = members
                .iter()
                .filter(|(name, _)| !ALWAYS_OTHERS.contains(&name.as_str()))
                .collect();
            members.sort_by_key(|(name, _)| *name);
            (5u8, members.len()).hash(to);
            for (name, value) in members {
                name.hash(to);
                add(value, to);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::form;

    #[test]
    fn measurements_and_the_order_of_members_say_nothing() {
        let one = br#"{"computer": {"read_at_ms": 1, "parts": [{"module_id": "a", "resources": {"x": 1}, "health": "ok"}]}}"#;
        let same = br#"{"computer": {"parts": [{"health": "ok", "checked_at_ms": 7, "module_id": "a", "resources": {"x": 2}}], "read_at_ms": 2}}"#;
        let other = br#"{"computer": {"read_at_ms": 1, "parts": [{"module_id": "a", "health": "failing"}]}}"#;
        assert!(form(one).is_some());
        assert_eq!(form(one), form(same));
        assert_ne!(form(one), form(other));
        assert_eq!(form(b"nonsense"), None);
    }
}
