use phone_causes::{Language, filed};

use crate::support::*;

fn aft() -> Vec<Value> {
    let response: Value =
        serde_json::from_str(include_str!("../../fixtures/permission-rows-v1/aft.json")).unwrap();
    response["grants"].as_array().unwrap().clone()
}

fn one_aft() -> Value {
    aft().into_iter().next().unwrap()
}

fn with_aft(rows: &[Value]) -> Permissions {
    let mut list = paired(1);
    let mut on = computer(0);
    on.modules = [Module {
        id: "aft".into(),
        name: "Agent Foundational Toolkit".into(),
    }]
    .into();
    list.set_computers(vec![on]);
    hears(&mut list, 0, &answer("v1", &[module("aft", rows)]), NOW);
    list
}

fn scope(row: &Row) -> String {
    filed::plain(row.read.as_ref().unwrap().scope.as_ref().unwrap())
}

#[test]
fn recorded_permission_words_change_the_display_and_search_but_not_the_row_key() {
    let mut list = with_aft(&aft());
    let english = all_rows(&list);
    let index = english
        .iter()
        .position(|row| {
            row.sentence
                .as_ref()
                .is_some_and(|text| text.as_str() == "read files in /Users/example/garden")
        })
        .unwrap();
    let id = english[index].key.clone();
    assert_eq!(
        scope(&english[index]),
        "read files in /Users/example/garden"
    );
    assert!(!list.search("read files", NOW).is_empty());

    list.set_language(Language::German);
    let german = all_rows(&list);
    assert_eq!(
        english.iter().map(|row| &row.key).collect::<Vec<_>>(),
        german.iter().map(|row| &row.key).collect::<Vec<_>>()
    );
    assert_eq!(
        scope(&german[index]),
        "Dateien in /Users/example/garden lesen"
    );
    assert!(list.search("read files", NOW).is_empty());
    assert!(
        list.search("dateien lesen", NOW)
            .iter()
            .flat_map(|found| &found.rows)
            .any(|row| row.key == id)
    );
}

#[test]
fn recorded_permission_words_are_read_from_disk_in_the_current_language() {
    let list = with_aft(&[one_aft()]);
    let kept = list.to_keep(&key(0)).unwrap();
    let mut restarted = paired(1);
    restarted.set_language(Language::German);
    assert!(restarted.restore(&key(0), &kept));
    assert_eq!(
        scope(&only(&restarted)),
        "Dateien in /Users/example/garden lesen"
    );

    let old = one_with(&[row("a")]).to_keep(&key(0)).unwrap();
    let mut restarted = paired(1);
    restarted.set_language(Language::German);
    assert!(restarted.restore(&key(0), &old));
    assert!(only(&restarted).read.is_none());
}

#[test]
fn an_address_only_inside_permission_words_keeps_the_whole_row_off_disk() {
    let mut private = one_aft();
    private["words"]["scope_label"]["values"]["folder"] = json!("private@post.example");
    let list = with_aft(&[private]);
    assert_eq!(all_rows(&list).len(), 1);
    let kept = list.to_keep(&key(0)).unwrap();
    assert!(!String::from_utf8_lossy(&kept).contains("private@post.example"));
    let mut restarted = paired(1);
    assert!(restarted.restore(&key(0), &kept));
    assert!(all_rows(&restarted).is_empty());
}
