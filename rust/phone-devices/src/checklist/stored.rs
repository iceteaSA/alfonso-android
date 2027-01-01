use std::collections::BTreeMap;

use remove_computer::KeyList;
use serde_json::Value;

pub(super) type Lists = BTreeMap<String, KeyList>;

pub(super) fn is_device_id(id: &str) -> bool {
    id.len() == 64 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

pub(super) fn encode(lists: &Lists) -> serde_json::Result<Option<Vec<u8>>> {
    (!lists.is_empty())
        .then(|| serde_json::to_vec(lists))
        .transpose()
}

pub(super) fn decode(bytes: &[u8]) -> Option<Lists> {
    let lists: Lists = serde_json::from_slice(bytes).ok()?;
    // The slot has one writer. Exact equality also catches duplicates and fields Serde discards.
    if encode(&lists).ok()?.as_deref() != Some(bytes) || !lists.keys().all(|id| is_device_id(id)) {
        return None;
    }

    // Each typed row kind can come from KeyList::new, with either tick state. The
    // constructor also rejects empty lists and drops blank names, which Serde doesn't check.
    let value: Value = serde_json::from_slice(bytes).ok()?;
    for list in value.as_object()?.values() {
        let items = list.get("items")?.as_array()?;
        if items.is_empty()
            || !items.iter().all(|item| {
                item.get("name")
                    .and_then(Value::as_str)
                    .is_some_and(|name| !name.trim().is_empty())
            })
        {
            return None;
        }
    }
    Some(lists)
}

#[cfg(test)]
#[path = "../../tests/behaviour/checklist_codec.rs"]
mod checklist_codec;
