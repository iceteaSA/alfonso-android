//! Why something is so, by the word of a computer: beside exactly that, in the person's language, and only as long as it's true.

use phone_core::phone_feature::causes::{Leads, Trouble};
use phone_core::{AboutPermission, PermissionTrouble, Signal};
use serde_json::json;

use super::*;
use crate::truth::name_of;

/// Approvals can't use its database. The first reason names no module, because the one that has answered has it.
fn damaged() -> Value {
    json!([
        {"code": "approvals_unavailable", "group": "disk"},
        {"code": "database_damaged", "group": "disk", "module": "cortexkit-store", "values": {"module": {"id": "cingulate"}}},
    ])
}

fn unknown_modules() -> Value {
    json!([{"code": "modules_unknown", "group": "wait"}])
}

/// A module can't read what it keeps.
fn unreadable() -> Value {
    json!([{
        "code": "database_unavailable", "group": "disk", "module": "cortexkit-store", "values": {"module": {"id": "claustrum"}},
    }])
}

fn paused() -> Value {
    json!([{"code": "shared_permissions_paused", "group": "permission", "module": "cerebellum"}])
}

/// Everything that can't be a list of reasons.
fn no_reasons() -> [Value; 5] {
    [
        Value::Null,
        json!([]),
        json!("disk_full"),
        json!([7]),
        json!([{"group": "disk"}]),
    ]
}

fn says(trouble: &Trouble) -> String {
    sentences::text(&trouble.says)
}

fn list(at: At) -> AboutPermission {
    AboutPermission::List {
        computer: key_of(at).into(),
    }
}

impl World {
    fn troubles(&self) -> &[PermissionTrouble] {
        &self.permissions().troubles
    }

    /// What is said, each with what it's about.
    fn said_why(&self) -> Vec<(AboutPermission, String)> {
        let all = self.troubles().iter();
        all.map(|its| (its.about.clone(), says(&its.trouble)))
            .collect()
    }

    fn place(&self, at: At) -> AboutPermission {
        AboutPermission::Place {
            row: self.permission_rows()[0].key.clone(),
            computer: key_of(at).into(),
        }
    }

    /// The person ends the only permission on the first computer, and it ends like this.
    fn revokes(&mut self, id: &str) {
        self.press(id);
        self.run(SECOND);
        self.say_yes(Some(0));
        self.run(200);
    }
}

#[test]
fn each_computer_that_refuses_its_list_has_its_own_reason_until_it_answers() {
    let (mut world, _) = with_one(3);
    assert_eq!(world.said_why(), []);
    let refuses = &mut world.truth.allowed.refuses_its_list;
    refuses.insert(0, ("consent_unavailable", damaged()));
    refuses.insert(2, ("permissions_unavailable", unknown_modules()));
    world.run(MINUTE);
    let first = format!(
        "Nothing can be approved on {} at the moment. Your permissions stay as they are.",
        name_of(0)
    );
    let third = "Approvals couldn’t find out which parts of CortexKit are there.".to_owned();
    assert_eq!(
        world.said_why(),
        [(list(0), first), (list(2), third.clone())]
    );
    let behind = world.troubles()[0].trouble.reason.as_ref();
    let behind = behind.map(sentences::text);
    assert_eq!(
        behind.as_deref(),
        Some("The database of Approvals is damaged.")
    );
    assert!(!format!("{:?}", world.troubles()).contains("Approvals"));

    // Each form of the page has the reasons, and they stay while the next readings are refused in the same way.
    for form in [PermissionsForm::Holders, everything()] {
        world.on_permissions(OnPermissions::Look(form));
        world.run(0);
        assert_eq!(world.troubles().len(), 2);
    }
    world.forget_the_past();
    world.run(20 * SECOND);
    assert_eq!(world.troubles().len(), 2);

    world.truth.allowed.refuses_its_list.remove(&0);
    world.run(MINUTE);
    assert_eq!(world.said_why(), [(list(2), third)]);
    // Now it's away, and what it had said last isn't why.
    world.vanish(2, 0);
    world.run(MINUTE);
    assert!(matches!(world.page_notes()[..], [Note::Silent { .. }]));
    assert_eq!(world.said_why(), []);
}

#[test]
fn a_reason_that_cannot_be_read_leaves_the_page_as_it_was() {
    for nothing in no_reasons() {
        let (mut world, id) = with_one(1);
        world.truth.allowed.reasons.insert(0, nothing.clone());
        world.truth.allowed.next.insert(0, "store_error");
        world.revokes(&id);
        let code = Some("store_error".into());
        let states = world.how_it_stands();
        assert!(
            matches!(&states[..], [PlaceState::NotRevoked(NotRevoked::Refused { code: its }, _)] if *its == code)
        );
        assert_eq!(world.said_why(), [], "{nothing}");

        let refused = ("consent_unavailable", nothing.clone());
        world.truth.allowed.refuses_its_list.insert(0, refused);
        world.run(MINUTE);
        assert!(matches!(world.page_notes()[..], [Note::Silent { .. }]));
        assert_eq!(world.said_why(), [], "{nothing}");
    }
}

#[test]
fn a_module_that_is_off_has_the_reason_of_its_own_computer() {
    let (mut world, _) = with_one(2);
    world.truth.allowed.is_off(1, "vault", true);
    world
        .truth
        .allowed
        .reasons_of_modules
        .insert(1, unreadable());
    world.run(MINUTE);
    let about = AboutPermission::Module {
        computer: key_of(1).into(),
        module: "vault".into(),
    };
    let why = "Credential Vault can’t open its database.".to_owned();
    assert_eq!(world.said_why(), [(about, why)]);
    world.truth.allowed.is_off(1, "vault", false);
    world.run(MINUTE);
    assert_eq!((world.page_notes(), world.said_why()), (vec![], vec![]));
}

/// The answer for this one permission has the reason, and so has a refusal of the whole call. The next try has none of it.
#[test]
fn a_revoke_that_was_refused_says_why_until_the_next_try() {
    let (mut world, id) = with_one(2);
    world.truth.allowed.next.insert(0, "store_error");
    world.truth.allowed.reasons.insert(0, unreadable());
    world.revokes(&id);
    let why = "Credential Vault can’t open its database.".to_owned();
    assert_eq!(world.said_why(), [(world.place(0), why)]);
    let trouble = &world.troubles()[0].trouble;
    assert_eq!((&trouble.details, &trouble.code), (&None, &None));

    world.press(&id);
    world.run(0);
    assert_eq!(world.said_why(), [], "a new try has begun");
    world.run(SECOND);
    assert!(world.question_of_the_revoke().is_some());
    assert_eq!(world.said_why(), [], "nothing stands beside a question");
    world.truth.allowed.refuses_calls = Some(("consent_unavailable", damaged()));
    world.say_yes(Some(0));
    world.run(200);
    let said = world.said_why();
    assert_eq!(
        said.iter().map(|(about, _)| about).collect::<Vec<_>>(),
        [&world.place(0)]
    );
    // Approvals itself has answered, and not the module that keeps the permission.
    assert!(said[0].1.starts_with("Nothing can be approved on"));
}

/// The module's own sentence is in the details, because the reason stands in its place.
#[test]
fn a_revoke_that_waits_says_why_in_place_of_the_module() {
    let (mut world, id) = with_one(1);
    world.truth.allowed.is_off(0, "vault", true);
    world.run(MINUTE);
    world.truth.allowed.reasons.insert(0, paused());
    world.revokes(&id);
    assert!(matches!(
        world.how_it_stands()[..],
        [PlaceState::Pending { .. }]
    ));
    let [its] = world.troubles() else {
        panic!("{:?}", world.said_why());
    };
    assert_eq!(its.about, world.place(0));
    assert_eq!(its.trouble.code, None);
    let details = its.trouble.details.as_deref().expect("something to copy");
    assert!(
        details.contains("Message: It waits for the module."),
        "{details}"
    );
}

/// The row and the module's sentence about it come from one answer, so the reason stands on the page once. It stays with the sentence,
/// because the row goes with the next list.
#[test]
fn a_sentence_after_a_revoke_has_the_reason_and_its_row_has_not() {
    let (mut world, id) = with_one(1);
    world.truth.allowed.next.insert(0, "stopping");
    world.truth.allowed.reasons.insert(0, paused());
    world.revokes(&id);
    assert!(matches!(
        world.how_it_stands()[..],
        [PlaceState::Revoked { stopping: true, .. }]
    ));
    let about = |world: &World| -> Vec<AboutPermission> {
        let all = world.troubles().iter();
        all.map(|its| its.about.clone()).collect()
    };
    let [AboutPermission::Said { id: said }] = about(&world)[..] else {
        panic!("{:?}", world.said_why());
    };
    let details = world.troubles()[0].trouble.details.clone();
    assert!(details.is_some_and(|its| its.contains("Message: One run is ending.")));
    world.run(MINUTE);
    assert_eq!(world.subjects(), BTreeSet::new());
    assert_eq!(about(&world), [AboutPermission::Said { id: said }]);
    world.on_permissions(OnPermissions::PutAway(said));
    world.run(0);
    assert_eq!(about(&world), []);
}

/// The computer may have done it all the same. Nobody gets a second try out of a reason.
#[test]
fn a_doubt_about_a_refused_revoke_stands_beside_the_reason() {
    let (mut world, id) = with_one(1);
    let mut unsure = unreadable();
    unsure[0]["started"] = "unknown".into();
    world.truth.allowed.next.insert(0, "store_error");
    world.truth.allowed.reasons.insert(0, unsure);
    world.revokes(&id);
    let trouble = &world.troubles()[0].trouble;
    let doubt = trouble.doubt.as_ref().map(sentences::text);
    assert_eq!(
        doubt.as_deref(),
        Some("It may have gone through. Look before you try again.")
    );
    assert!(!trouble.can_try_again);
}

#[test]
fn a_refused_preparation_says_why_and_what_can_be_signed_never_has_a_reason() {
    let (mut world, _) = with_a_record(Some(0));
    let too_large = json!([{"code": "permission_too_large", "group": "limit"}]);
    world.truth.allowed.refuses_calls = Some(("elicitation_request_too_large", too_large));
    world.presses_for_a_sheet();
    assert!(matches!(
        world.permissions().asking,
        Some(Asking::CantSign { .. })
    ));
    let why = "This permission can’t be confirmed. It’s too long, or it took the place of too many earlier ones.";
    assert_eq!(
        world.said_why(),
        [(AboutPermission::Question, why.to_owned())]
    );
    let step = &world.troubles()[0].trouble.step;
    assert_ne!(*step, Some(Leads::Permissions), "they are there already");

    world.on_permissions(OnPermissions::Dismiss);
    world.run(0);
    assert_eq!(world.said_why(), []);
    world.truth.allowed.refuses_calls = None;
    let refused = ("consent_unavailable", damaged());
    world.truth.allowed.refuses_its_list.insert(1, refused);
    world.run(MINUTE);
    world.presses_for_a_sheet();
    world.sheet();
    let about: Vec<_> = world.said_why().into_iter().map(|its| its.0).collect();
    assert_eq!(about, [list(1)], "only what stands below the sheet");
}

#[test]
fn a_reason_is_in_the_language_of_the_moment_and_nothing_is_read_for_that() {
    let (mut world, _) = with_one(1);
    let refused = ("permissions_unavailable", unknown_modules());
    world.truth.allowed.refuses_its_list.insert(0, refused);
    world.run(31 * SECOND);
    let english = world.said_why();
    assert_eq!(english.len(), 1);
    world.forget_the_past();
    world.signal(Signal::AppLanguage { code: "de".into() });
    world.run(0);
    let german = world.said_why();
    assert_eq!(german[0].0, english[0].0);
    assert_ne!(german[0].1, english[0].1);
    assert_eq!(world.lists_read(), 0);
}

/// With a code that this version doesn't know, the sentence is a general one, and the code stands beside it for somebody who helps.
#[test]
fn an_unknown_reason_has_its_code_and_the_details() {
    let (mut world, id) = with_one(1);
    let newer = json!([{"code": "newer_than_this_app", "group": "disk"}]);
    world.truth.allowed.next.insert(0, "store_error");
    world.truth.allowed.reasons.insert(0, newer);
    world.revokes(&id);
    let trouble = &world.troubles()[0].trouble;
    assert_eq!(trouble.code.as_deref(), Some("newer_than_this_app"));
    assert!(trouble.details.is_some());
}
