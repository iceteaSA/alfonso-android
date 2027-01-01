//! Photos beside an answer and beside a question back.

use serde_json::json;

use crate::script::Folder;
use crate::talk::{file, paired, photo};
use crate::world::World;

#[test]
fn photos_go_with_a_question_back_and_with_an_answer() {
    let (world, folder) = Folder::with_world(World::new());
    world.has_a_question();
    let mut script = paired(&world, &folder);
    script.does("wait", json!({"until": {"questions": 1}}));
    let (one, first) = photo(&folder, 1, 200_000);
    let (two, second) = photo(&folder, 2, 1_000);
    let back = json!({"question": "ask_1", "text": "Do you mean this bed?", "photos": [two]});
    script.does("ask_back", back);
    assert_eq!(world.got_photos().1, std::slice::from_ref(&second));

    let text = file(&folder, "words.txt", b"no photo");
    let wrong = json!({"question": "ask_1", "option": "Garden", "photos": [one, text]});
    let (code, why) = script.fails("answer", wrong);
    assert_eq!((code.as_str(), &why["number"]), ("not_a_photo", &json!(1)));
    // Nothing of the first try goes along.
    let answer = json!({"question": "ask_1", "option": "Garden", "photos": [two, one]});
    assert_eq!(script.does("answer", answer)["end"], "answered");
    assert_eq!(world.was_answered().0, "Garden");
    assert_eq!(world.got_photos().0, [second, first]);
    let late = json!({"question": "ask_1", "text": "One more thing"});
    assert_eq!(script.fails("ask_back", late).0, "already_settled");
    script.ends();
}
