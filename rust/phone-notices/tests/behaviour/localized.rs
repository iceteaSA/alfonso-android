use phone_causes::{Language, filed};

use crate::support::*;

#[test]
fn a_recorded_notice_reads_its_words_again_while_it_stays_open() {
    let entries: Value =
        serde_json::from_str(include_str!("../../fixtures/notice-words-v1/app.json")).unwrap();
    let rows = entries.as_array().unwrap();
    let mut rows = vec![rows[1]["row"].clone(), rows[0]["row"].clone()];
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
    for (id, english) in [(30, true), (91, true), (92, false)] {
        let row = german.rows.iter().find(|row| row.key.id == id).unwrap();
        assert!(row.read.is_none());
        assert_eq!(row.filed_in_english, english);
    }
}
