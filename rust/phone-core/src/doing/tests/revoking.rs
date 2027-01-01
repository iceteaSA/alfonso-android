//! A revoke, from the person's yes on the page of the permissions to the end that goes back to that page.

use phone_permissions::{Asking, Call, Came, Computer, Permissions};

use super::*;
use crate::driver::{NotRun, UnknownCause};

/// The call that a yes of the person leads to. Only the rules of the page can make one.
fn call_to(computer: &str) -> Call {
    let mut rules = Permissions::new();
    rules.set_computers(vec![Computer {
        key: computer.into(),
        name: "Studio".into(),
        machine: None,
        modules: [].into(),
    }]);
    let list = json!({"version": "v1", "modules": [{"module": "vault", "status": "ok", "grants": [{
        "id": "g1", "module": "vault", "holder": {"kind": "operator"}, "subject_label": "a key",
        "scope": "api_key", "scope_label": "use it", "granted_at_ms": 1,
    }]}]});
    let list = list.to_string().into_bytes();
    let ask = rules.ask(&computer.into()).expect("it's paired");
    rules.heard(ask.id, Came::Answer(&list), 1);
    let holder = rules.page().holders[0].key.clone();
    let row = rules.holder(&holder, 1).rows[0].key.clone();
    for ask in rules.press(&row) {
        rules.heard(ask.id, Came::Answer(&list), 2);
    }
    let Some(Asking::Ask(question)) = rules.asking().cloned() else {
        panic!("a question");
    };
    rules.confirm(question.id, &question.choices[0]).remove(0)
}

#[test]
fn it_leaves_once_after_its_line_and_the_answer_goes_back_as_it_came() {
    let mut bench = Bench::new();
    bench.stores = false;
    bench.hear(Fact::Revoke(call_to(STUDIO)));
    assert_eq!(bench.said(), ["line permissions.revoke"]);
    bench.storage_says(&Ok(()));
    assert_eq!(bench.said(), ["change permissions.revoke"]);
    assert_eq!(bench.changes[0].2, json!({"module": "vault", "id": "g1"}));
    bench.change_ends(ran(&json!({"outcome": "a new word"})));
    let answer = r#"studio said {"result":{"outcome":"a new word"}}"#;
    assert_eq!(bench.said(), ["end of the line", answer]);
}

#[test]
fn acknowledging_a_restore_is_one_change_without_a_check_or_a_saved_line() {
    let mut bench = Bench::new();
    bench.stores = false;
    let seen = phone_permissions::SeenWentBack {
        computer: STUDIO.into(),
        noticed_at_ms: 17,
    };
    bench.hear(Fact::SeenWentBack(seen));
    assert_eq!(bench.said(), ["change permissions.went_back_seen"]);
    assert_eq!(bench.changes[0].2, json!({"noticed_at_ms": 17}));
    bench.change_ends(ChangeEnd::Unknown(UnknownCause::DeadlinePassed));
    assert_eq!(
        bench.said(),
        ["studio answered restore acknowledgement: false"]
    );
}

#[test]
fn each_end_is_told_once_and_after_a_doubt_nothing_is_sent_or_read_from_here() {
    let refused = Answer::Refused {
        code: "permissions_unavailable".into(),
        detail: None,
        message: None,
    };
    for (end, told) in [
        (
            ChangeEnd::Unknown(UnknownCause::DeadlinePassed),
            "nobody knows about studio",
        ),
        (
            ChangeEnd::Ran(refused),
            "studio refused: permissions_unavailable",
        ),
        (
            ChangeEnd::Ran(Answer::Refused {
                code: "store_error".into(),
                detail: Some(br#"{"causes": [{"code": "disk_full"}], "path": "/srv"}"#.to_vec()),
                message: Some("no space left on device".into()),
            }),
            r#"studio refused: store_error, because [{"code": "disk_full"}]"#,
        ),
        (
            ChangeEnd::DidNotRun(NotRun::NotOffered),
            "studio refused: unknown_method",
        ),
    ] {
        let mut bench = Bench::new();
        bench.hear(Fact::Revoke(call_to(STUDIO)));
        bench.said();
        bench.change_ends(end);
        assert_eq!(bench.said(), ["end of the line", told]);
        bench.hear(Fact::SessionDown(1));
        bench.hear(Fact::SessionUp(1));
        bench.waits(600 * SECOND);
        assert_eq!(bench.said(), ["tidy"]);
    }
}

#[test]
fn without_its_line_or_its_computer_nothing_leaves() {
    let mut bench = Bench::new();
    bench.stores = false;
    bench.hear(Fact::Revoke(call_to(STUDIO)));
    bench.said();
    bench.storage_says(&Err(phone_store::Error::Full));
    assert_eq!(bench.said(), ["nothing went to studio"]);

    let mut bench = Bench::new();
    bench.hear(Fact::Revoke(call_to("somebody else")));
    assert_eq!(bench.said(), ["nothing went to somebody else"]);

    let mut bench = Bench::with(Found::default());
    bench.hear(Fact::Revoke(call_to(STUDIO)));
    bench.waits(30 * SECOND);
    assert_eq!(bench.said(), ["nothing went to studio"]);
}

/// The next list says what became of it, so the person needn't hear that it may have run.
#[test]
fn after_a_start_nothing_is_sent_and_nothing_is_told() {
    let found = Found {
        lines: vec![phone_store::Unfinished {
            id: crate::replies::text_of(9),
            kind: "permissions.revoke".into(),
            computer: Some(STUDIO.into()),
            started_at: 1,
        }],
        ..Found::default()
    };
    let mut bench = Bench::with(found);
    bench.hear(Fact::SessionUp(1));
    bench.waits(60 * SECOND);
    assert_eq!(bench.said(), ["end of the line", "tidy"]);
    assert!(bench.doing.app.untold.is_empty());
}
