//! For the tests of the crates that read recorded refusals.

use serde_json::Value;

/// The same recording as a computer sent it before it said its causes. Whatever else came with them stays, but a detail that had nothing else
/// goes with them.
pub fn without_causes(recorded: &Value) -> Value {
    match recorded {
        Value::Object(members) => {
            let others = members.iter().filter(|(name, _)| *name != "causes");
            let others = others.map(|(name, value)| (name.clone(), without_causes(value)));
            let is_left = |(name, value): &(String, Value)| {
                name != "detail" || value.as_object().is_none_or(|its| !its.is_empty())
            };
            Value::Object(others.filter(is_left).collect())
        }
        Value::Array(items) => Value::Array(items.iter().map(without_causes).collect()),
        other => other.clone(),
    }
}
