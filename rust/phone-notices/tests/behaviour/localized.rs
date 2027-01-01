use card_words::filed;
use phone_causes::Language;

use crate::support::*;

#[test]
fn a_recorded_notice_reads_its_words_again_while_it_stays_open() {
    let entries: Value =
        serde_json::from_str(include_str!("../../fixtures/notice-words-v1/app.json")).unwrap();
    let row = |name| {
        entries
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["case"] == name)
            .expect("a recorded case")["row"]
            .clone()
    };
    let old = row("old-row");
    let old_id = old["id"].as_i64().unwrap();
    let mut rows = vec![row("chat-module-gone"), old];
    let mut broken = rows[0].clone();
    broken["id"] = json!(91);
    broken["words"]["title"]["code"] = json!("a_code_from_the_future");
    rows.push(broken);
    rows.push(notice(92));
    let mut phone = Phone::with_pages(&[page(&rows, None)]);
    phone.does(Does::Open(one(0, 1)));
    let title = |row: &Row| filed::plain(row.read.as_ref().unwrap().title.as_ref().unwrap());
    let opened = |phone: &Phone| {
        let Some(Opened::Here(full)) = phone.page().open else {
            panic!("the notice is still open")
        };
        full
    };
    let english = opened(&phone);
    assert!(title(&english.row).contains("on Studio"));
    assert!(!title(&english.row).contains("this computer"));
    assert_eq!(english.row.key, one(0, 1));
    phone.notices.take_news();
    phone.notices.set_language(Language::German);
    assert!(phone.notices.take_news());
    let german = opened(&phone);
    assert_eq!(german.row.key, english.row.key);
    assert_eq!(german.row.title, english.row.title);
    assert!(title(&german.row).contains("wurde auf Studio ausgeschaltet"));
    assert!(
        filed::plain(german.row.read.as_ref().unwrap().body.as_ref().unwrap())
            .contains("Deine Chats")
    );
    let german = phone.page();
    for (id, english) in [(old_id, true), (91, true), (92, false)] {
        let row = german.rows.iter().find(|row| row.key.id == id).unwrap();
        assert!(row.read.is_none());
        assert_eq!(row.filed_in_english, english);
    }
}

/// The service's sentence for the end comes with words, too. An older one has none for it, and then the text stands there as it came.
#[test]
fn a_notice_that_is_over_says_how_it_ended_in_the_language() {
    let mut row = notice(93);
    row["title"] = json!("Room “Design review” holds messages back.");
    row["body"] = Value::Null;
    row["state"] = json!("resolved");
    row["resolution"] = json!("Messages are flowing again.");
    row["senderKind"] = json!("system");
    row["words"] = json!({
        "title": {"code": "room_holds_posts", "values": {"room": "Design review"}},
        "resolution": {"code": "room_flows_again"},
    });
    let mut older = row.clone();
    older["id"] = json!(94);
    older["words"].as_object_mut().unwrap().remove("resolution");
    let mut phone = Phone::with_pages(&[page(&[older, row], None)]);
    phone.notices.set_language(Language::German);
    let page = phone.page();
    for (id, ended) in [(93, Some("Die Nachrichten kommen wieder an.")), (94, None)] {
        let row = page.rows.iter().find(|row| row.key.id == id).unwrap();
        assert!(row.read.is_some(), "{id}");
        let resolved = row.resolved.as_ref().unwrap();
        let words = resolved.words.as_deref();
        assert_eq!(words, Some("Messages are flowing again."));
        assert_eq!(resolved.read.as_ref().map(filed::plain).as_deref(), ended);
    }
}
