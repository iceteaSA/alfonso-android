use serde_json::{Value, json};

use super::{KeyList, Lists, decode, encode};

fn names(count: usize) -> KeyList {
    let items: Vec<_> = (0..count)
        .map(
            |i| json!({"domain": "secret", "kind": "agent_api_key", "name": format!("key-{i:03}")}),
        )
        .collect();
    KeyList::new("", &json!({"items": items})).expect("the synthetic reply has names")
}

#[test]
fn canonical_round_trip_at_each_size() {
    let reply: Value = serde_json::from_str(include_str!("checklist-names.json")).unwrap();
    let four = KeyList::new("Removed computer", &reply).unwrap();
    let mut one = names(1);
    one.press(0);
    assert!(one.is_done());

    let lists = Lists::from([
        ("a".repeat(64), one),
        ("b".repeat(64), four),
        ("c".repeat(64), names(5)),
        ("d".repeat(64), names(200)),
    ]);
    let bytes = encode(&lists).unwrap().unwrap();
    assert_eq!(decode(&bytes), Some(lists));

    let value: Value = serde_json::from_slice(&bytes).unwrap();
    for (device, count) in [('a', 1), ('b', 4), ('c', 5), ('d', 200)] {
        assert_eq!(
            value[device.to_string().repeat(64)]["items"]
                .as_array()
                .unwrap()
                .len(),
            count
        );
    }
    let expected_four = concat!(
        r#"{"computer":"Removed computer","items":["#,
        r#"{"name":"Claude","kind":"sign_in","changed":false},"#,
        r#"{"name":"OpenAI","kind":"api_key","changed":false},"#,
        r#"{"name":"build-key","kind":"fonso_key","changed":false},"#,
        r#"{"name":"sudo","kind":{"password":{"computer":"Studio"}},"changed":false}]}"#,
    );
    assert_eq!(
        serde_json::to_string(&value["b".repeat(64)]).unwrap(),
        expected_four
    );
    let text = std::str::from_utf8(&bytes).unwrap();
    assert!(!text.contains("oauth:anthropic"));
    assert!(!text.contains("apikey:openai:build"));
    assert!(!text.contains("provider"));
    assert!(!text.contains("domain"));
    assert!(!text.contains("more"));
    assert_eq!(encode(&Lists::new()).unwrap(), None);
}

#[test]
fn duplicate_device_key_is_not_a_valid_last_value() {
    let device = "b".repeat(64);
    let last = Lists::from([(device.clone(), names(5))]);
    let valid = String::from_utf8(encode(&last).unwrap().unwrap()).unwrap();
    let first = serde_json::to_string(&names(1)).unwrap();
    let duplicate = format!("{{\"{device}\":{first},{}", &valid[1..]);

    assert_eq!(serde_json::from_str::<Lists>(&duplicate).unwrap(), last);
    assert_eq!(decode(duplicate.as_bytes()), None);
}

#[test]
fn rejects_noncanonical_or_impossible_lists() {
    let device = "a".repeat(64);
    let canonical = String::from_utf8(
        encode(&Lists::from([(device.clone(), names(1))]))
            .unwrap()
            .unwrap(),
    )
    .unwrap();
    let cases = [
        "{}".to_owned(),
        format!("{canonical} null"),
        format!("{canonical}\n"),
        canonical.replacen("\"computer\":\"\"", "\"extra\":true,\"computer\":\"\"", 1),
        canonical.replacen("\"changed\":false", "\"changed\":true,\"changed\":false", 1),
        canonical.replacen(&device, &"a".repeat(63), 1),
        canonical.replacen(&device, &"A".repeat(64), 1),
        canonical.replacen(&device, &"g".repeat(64), 1),
        canonical.replacen("key-000", r" \t ", 1),
        canonical.replacen("\"fonso_key\"", "\"unknown_kind\"", 1),
        canonical.replacen("\"fonso_key\"", r#"{"password":{}}"#, 1),
        format!(r#"{{"{device}":{{"items":[],"computer":""}}}}"#),
        format!(r#"{{"{device}":{{"computer":"","items":[]}}}}"#),
    ];
    for bytes in cases {
        assert_eq!(decode(bytes.as_bytes()), None, "accepted {bytes}");
    }

    let value = serde_json::to_string(&names(1)).unwrap();
    let later = "b".repeat(64);
    let unsorted = format!(r#"{{"{later}":{value},"{device}":{value}}}"#);
    assert_eq!(serde_json::from_str::<Lists>(&unsorted).unwrap().len(), 2);
    assert_eq!(decode(unsorted.as_bytes()), None);
}
