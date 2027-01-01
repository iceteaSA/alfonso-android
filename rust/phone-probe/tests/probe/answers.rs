//! Answering a question and an approval, with the taps that a person makes.

use serde_json::json;

use crate::script::{Folder, Script};
use crate::world::World;

/// A phone that is paired, with this answer of Android's check of the person.
fn paired(world: &World, folder: &Folder, check: &str) -> Script {
    let mut script = Script::starts(folder);
    script.does("open", json!({"folder": folder.path(), "check": check}));
    script.does("join", world.sign_in());
    world.pairs(&mut script);
    script
}

#[test]
fn a_question_is_answered_with_an_option_or_in_own_words_or_dismissed() {
    let ways = [
        ("answer", json!({"option": "Garden"}), json!("Garden")),
        (
            "answer",
            json!({"text": "On the roof"}),
            json!("On the roof"),
        ),
        ("decline", json!({}), json!(null)),
    ];
    for (op, mut members, answer) in ways {
        let (world, folder) = Folder::with_world(World::new());
        world.has_a_question();
        let mut script = paired(&world, &folder, "yes");
        script.does("wait", json!({"until": {"questions": 1}}));
        if op == "answer" {
            let wrong = json!({"question": "ask_1", "option": "Attic"});
            assert_eq!(script.fails("answer", wrong).0, "no_such_option");
        }
        members["question"] = "ask_1".into();
        let end = script.does(op, members.clone());
        let word = if op == "answer" {
            "answered"
        } else {
            "dismissed"
        };
        assert_eq!(end["end"], word);
        assert_eq!(world.was_answered().0, answer);
        let (code, _) = script.fails(op, members);
        assert_eq!(code, "already_settled");
        script.ends();
    }
}

#[test]
fn an_approval_needs_the_person_and_a_no_doesnt() {
    for check in ["no", "cancelled", "yes"] {
        let (world, folder) = Folder::with_world(World::new());
        world.has_an_approval();
        let mut script = paired(&world, &folder, check);
        script.does("wait", json!({"until": {"approvals": 1}}));
        let allow = json!({"approval": "el_1", "computer": "studio", "option": "allow"});
        if check == "yes" {
            assert_eq!(script.does("answer", allow)["end"], "allowed");
            assert_eq!(world.was_answered().1, "allow");
        } else {
            let (code, _) = script.fails("answer", allow);
            let line = if check == "no" {
                "no_check"
            } else {
                "nothing_approved"
            };
            assert_eq!(code, line);
            assert_eq!(world.was_answered().1, json!(null));
            assert_eq!(
                script.does("decline", json!({"approval": "el_1"}))["end"],
                "declined"
            );
            assert_eq!(world.was_answered().1, "deny");
        }
        script.ends();
    }
}

/// Without it, a phone whose proof fails would leave the card open, and a Fonso waiting for it.
#[test]
fn a_no_goes_also_after_the_computer_has_refused_the_yes_of_this_phone() {
    let (world, folder) = Folder::with_world(World::new());
    world.has_an_approval();
    world.takes_only_a_no();
    let mut script = paired(&world, &folder, "yes");
    script.does("wait", json!({"until": {"approvals": 1}}));
    let allow = json!({"approval": "el_1", "option": "allow"});
    for _ in 0..2 {
        let (code, _) = script.fails("answer", allow.clone());
        assert_eq!(code, "yes_not_accepted");
    }
    assert_eq!(world.was_answered().1, json!(null));
    assert_eq!(
        script.does("decline", json!({"approval": "el_1"}))["end"],
        "declined"
    );
    assert_eq!(world.was_answered().1, "deny");
    script.ends();
}

/// The program does what a person does: it opens the text and gets to its end. Whoever reads its lines or its log learns nothing of it.
#[test]
fn an_approval_with_a_text_is_allowed_after_its_end() {
    let text = "To: Zoe\n\nThe orchard is in flower.";
    let (world, folder) = Folder::with_world(World::new());
    world.has_an_approval();
    world.has_a_text(text.len(), Some(text));
    let mut script = paired(&world, &folder, "yes");
    script.does("wait", json!({"until": {"approvals": 1}}));
    let page = script.does("show", json!({"page": "approval", "approval": "el_1"}));
    assert!(page["text"].is_string(), "{page}");
    let allow = json!({"approval": "el_1", "option": "allow"});
    let end = script.does("answer", allow);
    assert_eq!(end["end"], "allowed");
    assert_eq!(world.was_answered().1, "allow");
    let said = script.transcript();
    script.ends();
    let log = std::fs::read_to_string(folder.log()).unwrap_or_default();
    for word in ["orchard", "word-of-the-text"] {
        assert!(!log.contains(word) && !said.contains(word));
    }
}

#[test]
fn a_text_that_the_computer_does_not_open_leaves_the_no() {
    let (world, folder) = Folder::with_world(World::new());
    world.has_an_approval();
    world.has_a_text(5, None);
    let mut script = paired(&world, &folder, "yes");
    script.does("wait", json!({"until": {"approvals": 1}}));
    let allow = json!({"approval": "el_1", "option": "allow"});
    assert_eq!(script.fails("answer", allow).0, "text_not_opened");
    let end = script.does("decline", json!({"approval": "el_1"}));
    assert_eq!(end["end"], "declined");
    script.ends();
}
