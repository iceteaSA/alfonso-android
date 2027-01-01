//! Permissions that another computer reports. They stand apart from those that the vault has checked. A request to end one names exactly
//! the report that the person has read, and the page never says that such a permission has ended.

use std::collections::BTreeMap;

use crate::{recorded::sample, support::*};

const REVOKES: &str = "secret.revoke_grant";

/// The computer in the recorded reports.
const RECORDED: &str = "fed-computer:3333cccc3333cccc3333cccc3333cccc";

/// A report about `github` by the computer with this number.
fn report(index: usize, digit: char, more: Value) -> Value {
    json!({
        "computer": vault(index), "name": "github", "can_revoke": true,
        "grant": with(grant(digit, "live"), more),
    })
}

/// `report` for version 2 of the automation `deploy`.
fn automation(digit: char, method: &str, install: &str) -> Value {
    let holder = json!({"kind": "flow", "flow_id": "deploy", "version": 2, "install_id": install});
    let more = json!({"holder": holder, "duration": "version", "methods": [method]});
    report(1, digit, more)
}

/// The list of a vault with its own `github` that nobody may use.
fn body(reports: Value) -> Vec<u8> {
    body_of(&[secret("github")], reports)
}

fn body_of(secrets: &[Value], reports: Value) -> Vec<u8> {
    let mut all: Value = serde_json::from_slice(&list(secrets, &[])).unwrap();
    all["result"]["shown_grants"] = reports;
    all.to_string().into_bytes()
}

fn ada() -> BTreeMap<FonsoId, std::sync::Arc<str>> {
    [("ada", "Ada"), ("bo", "Bo")]
        .map(|(id, name)| (FonsoId::from(id.to_owned()), name.into()))
        .into()
}

/// One computer whose vault has this list. The names are those of the partners that the holders in the reports stand for.
fn with_reports(body: &[u8]) -> Secrets {
    let mut all = opened(1, body);
    all.set_fonso_names(ada());
    all.set_account_members([(vault(1).into(), "laptop".into())].into());
    assert_eq!(all.orders(), []);
    all
}

fn reports(all: &Secrets) -> Vec<ReportedRow> {
    let sections = shown(all).reported.into_iter();
    let secrets = sections.flat_map(|one| one.secrets);
    secrets.flat_map(|one| one.rows).collect()
}

fn states(all: &Secrets) -> Vec<(ReportState, bool)> {
    let rows = reports(all).into_iter();
    rows.map(|row| (row.state, row.can_revoke)).collect()
}

fn question(all: &Secrets) -> ReportQuestion {
    match all.sheet() {
        Some(Sheet::RevokeReported(question)) => *question,
        other => panic!("no question: {other:?}"),
    }
}

/// The tap on the row at this place, and the yes.
fn revokes(all: &mut Secrets, at: usize) -> Call {
    let sheet = all.press_revoke_reported(&reports(all)[at].key);
    all.confirm(sheet.expect("it's offered"));
    assert_eq!(all.sheet(), None);
    let call = only_call(&all.orders(), REVOKES);
    assert!(all.may_dispatch(call.id));
    call
}

fn revoked() -> Vec<u8> {
    answer(json!({"outcome": "revoked"}))
}

// What the vault has recorded

#[test]
fn the_revocation_warning_stays_until_the_next_complete_list() {
    let routes = sample("shown-grants-v1/routes.json");
    let incomplete = routes["incomplete_kept_revocations"]["reply"].to_string();
    let complete = routes["phone_checked_revoke"]["confirmed_page"].to_string();
    let mut all = opened(1, incomplete.as_bytes());
    assert!(shown(&all).shown_grants_incomplete);
    assert_eq!(states(&all), [(ReportState::Reported, true)]);
    let id = reports(&all)[0].key.id.clone();
    assert_eq!(card(&all, "deploy-key").here.len(), 1);

    for end in [End::NotKnown, End::Refused("provider_unavailable")] {
        all.open(NOW);
        let orders = all.orders();
        for call in calls(&orders, "secret.home") {
            ends(&mut all, &call, &shared_home());
        }
        let reading = the_list_of_the_page(&all, &orders);
        all.ended(reading.id, end, clocks(NOW));
        assert!(all.page(NOW).trouble.is_some());
        assert!(shown(&all).shown_grants_incomplete);
        assert_eq!(states(&all), [(ReportState::Reported, false)]);
        assert_eq!(reports(&all)[0].key.id, id);
        assert!(ended(&all).is_empty());
    }

    looks_again(&mut all, complete.as_bytes());
    assert!(!shown(&all).shown_grants_incomplete);
    assert!(reports(&all).is_empty());
    assert!(ended(&all).is_empty());
}

#[test]
fn incomplete_revocations_can_be_reported_without_rows() {
    let routes = sample("shown-grants-v1/routes.json");
    let mut reply = routes["incomplete_kept_revocations"]["reply"].clone();
    reply["result"]
        .as_object_mut()
        .unwrap()
        .remove("shown_grants");
    let all = opened(1, reply.to_string().as_bytes());
    assert!(reports(&all).is_empty());
    assert!(shown(&all).shown_grants_incomplete);
}

#[test]
fn only_boolean_true_says_revocations_are_incomplete() {
    let routes = sample("shown-grants-v1/routes.json");
    let mut reply = routes["incomplete_kept_revocations"]["reply"].clone();
    for (flag, incomplete) in [
        (json!(true), true),
        (json!(false), false),
        (json!(null), false),
        (json!("true"), false),
        (json!(1), false),
        (json!([true]), false),
        (json!({"value": true}), false),
    ] {
        reply["result"]["shown_grants_incomplete"] = flag.clone();
        let all = opened(1, reply.to_string().as_bytes());
        assert_eq!(shown(&all).shown_grants_incomplete, incomplete, "{flag}");
        assert_eq!(all.page(NOW).trouble, None, "{flag}");
        assert_eq!(states(&all), [(ReportState::Reported, true)], "{flag}");
    }
}

#[test]
fn only_the_pages_vault_can_say_its_revocations_are_incomplete() {
    let routes = sample("shown-grants-v1/routes.json");
    let incomplete = routes["incomplete_kept_revocations"]["reply"].to_string();
    let complete = routes["phone_checked_revoke"]["confirmed_page"].to_string();
    let mut all = paired(2);
    all.open(NOW);
    for call in calls(&all.orders(), "secret.home") {
        ends(&mut all, &call, &shared_home());
    }
    let orders = all.orders();
    let primary = the_list_of_the_page(&all, &orders);
    let beside = calls(&orders, "secret.list")
        .into_iter()
        .find(|call| call.computer != primary.computer)
        .expect("the other vault is read");
    ends(&mut all, &primary, complete.as_bytes());
    ends(&mut all, &beside, incomplete.as_bytes());
    assert!(!shown(&all).shown_grants_incomplete);
    assert!(reports(&all).is_empty());

    looks_again(&mut all, incomplete.as_bytes());
    assert!(shown(&all).shown_grants_incomplete);
    assert_eq!(reports(&all)[0].key.vault, primary.computer);
}

#[test]
fn recorded_restart_still_shows_which_reported_permissions_are_revoking() {
    let routes = sample("shown-grants-v1/routes.json");
    let restart = routes["phone_checked_revoke"]["restarted_page"].to_string();
    let all = opened(1, restart.as_bytes());
    assert_eq!(states(&all), [(ReportState::Started, false); 3]);
    assert!(!shown(&all).shown_grants_incomplete);
    assert!(ended(&all).is_empty());
}

#[test]
fn every_recorded_report_is_shown_and_ended_by_its_exact_selector() {
    let routes = sample("shown-grants-v1/routes.json");
    let recorded = &routes["phone"];
    let body = |reply: &Value| reply.to_string().into_bytes();
    assert_eq!(recorded["list"]["request"]["params"], json!({}));
    let mut all = opened(1, &body(&recorded["list"]["phone"]));
    all.set_account_members([(RECORDED.into(), "laptop".into())].into());

    let page = shown(&all);
    assert_eq!((page.unreadable, page.is_empty), (0, false));
    // The key with the same name knows nothing of any permission.
    let own = card(&all, "deploy-key");
    assert!(own.here.is_empty() && own.others.is_empty() && page.elsewhere.is_empty());
    let [section] = &page.reported[..] else {
        panic!("{:#?}", page.reported);
    };
    assert_eq!(section.computer.member.id.as_ref(), RECORDED);
    assert_eq!(section.computer.member.paired, None);
    assert_eq!(section.computer.member.name.as_deref(), Some("laptop"));
    assert_eq!(section.computer.mark, None);
    let names: Vec<(&str, usize)> = (section.secrets.iter())
        .map(|one| (&*one.name, one.rows.len()))
        .collect();
    assert_eq!(names, [("deploy-key", 2), ("studio-login", 1)]);
    let rows = reports(&all);
    assert_eq!(
        rows[1].holder,
        Holder::Automation {
            id: "deploy".into(),
            version: 2
        }
    );
    assert_eq!(rows[1].scope.methods, [text("GET")]);
    assert!(rows[2].scope.sign_in);
    assert_eq!(rows[2].scope.ends_at, Some(3_000_000_000_000));
    // Nothing on the page needs the installation, so it isn't said.
    assert!(rows.iter().all(|row| row.scope.install.is_none()));

    let exchanges = recorded["revokes"].as_array().unwrap();
    assert_eq!(exchanges.len(), 3);
    for (at, row) in rows.iter().enumerate() {
        let exchange = (exchanges.iter())
            .find(|one| one["request"]["shown"]["grant_id"] == *row.key.id)
            .expect("each is recorded");
        all.press_revoke_reported(&reports(&all)[at].key).unwrap();
        let asked = question(&all);
        assert_eq!(asked.vault, at_studio());
        assert_eq!(asked.has_same_name, at < 2, "only deploy-key is here, too");
        assert_eq!(asked.scope, None, "nothing can be confused");
        let call = revokes(&mut all, at);
        assert_eq!(call.computer, key(0));
        assert_eq!(params(&call), exchange["request"]);
        assert_eq!(reports(&all)[at].state, ReportState::Asking);
        ends(&mut all, &call, &body(&exchange["reply"]));
        assert_eq!(states(&all)[at], (ReportState::Started, false));
        has_list(&mut all, &body(&recorded["list"]["phone"]));
    }

    let call = revokes(&mut all, 0);
    ends(&mut all, &call, &revoked());
    has_list(&mut all, &body(&recorded["removing"]));
    assert_eq!(states(&all), [(ReportState::Started, false); 3]);
    // The vault still reports the pending revocations offline and after restarting.
    for page in ["offline_page", "restarted_page"] {
        looks_again(&mut all, &body(&routes["phone_checked_revoke"][page]));
        assert_eq!(states(&all), [(ReportState::Started, false); 3]);
        assert_eq!(ended(&all), []);
    }
    looks_again(
        &mut all,
        &body(&routes["phone_checked_revoke"]["confirmed_page"]),
    );
    assert_eq!(reports(&all), []);
    assert_eq!(ended(&all), []);

    let before = sample("shown-grants-v1-before-0.9.0/routes.json");
    for page in ["offline_page", "restarted_page"] {
        looks_again(&mut all, &body(&recorded["removing"]));
        assert_eq!(states(&all), [(ReportState::Started, false); 3]);
        looks_again(&mut all, &body(&before["phone_checked_revoke"][page]));
        assert_eq!(reports(&all), []);
        assert_eq!(ended(&all), []);
    }
}

fn at_studio() -> At {
    crate::support::at(0)
}

#[test]
fn a_recorded_refusal_says_only_that_this_request_has_begun_nothing() {
    let recorded = &sample("shown-grants-v1/routes.json")["phone"];
    let body = |reply: &Value| reply.to_string().into_bytes();
    for case in ["stale_target", "transient"] {
        let mut all = opened(1, &body(&recorded["list"]["phone"]));
        let call = revokes(&mut all, 0);
        // The vault answers a request with only an id in the same way. The phone never sends that one for a report.
        assert!(params(&call).get("grant_id").is_none());
        assert_eq!(
            recorded["plain"]["reply"],
            recorded["stale_target"]["reply"]
        );
        let reply = match case {
            "transient" => &recorded["transient"]["phone_reply"],
            _ => &recorded["stale_target"]["reply"],
        };
        ends(&mut all, &call, &body(reply));
        assert_eq!(ended(&all), [Ended::RevocationNotStarted], "{case}");
        assert_eq!(states(&all)[0], (ReportState::Reported, false), "{case}");
        let orders = all.orders();
        assert_eq!(calls(&orders, REVOKES), [], "{case}");
        ends(
            &mut all,
            &only_call(&orders, "secret.list"),
            &body(&recorded["list"]["phone"]),
        );
        assert_eq!(states(&all)[0], (ReportState::Reported, true), "{case}");
    }
}

#[test]
fn a_permission_that_the_vault_can_check_by_now_takes_the_place_of_its_report() {
    let recorded = sample("shown-grants-v1/routes.json");
    let delivery = &recorded["ordinary_delivery"];
    let body = |reply: &Value| reply.to_string().into_bytes();
    let mut all = opened(1, &body(&delivery["shown_page"]));
    let sheet = all.press_revoke_reported(&reports(&all)[0].key).unwrap();
    looks_again(&mut all, &body(&delivery["checked_page"]));
    assert_eq!(all.sheet(), None);
    all.confirm(sheet);
    assert_eq!(calls(&all.orders(), REVOKES), []);
    assert_eq!(reports(&all), []);
    let row = only_row(&all);
    assert_eq!(
        (row.state, &*row.key.on),
        (RowState::NotConfirmed, RECORDED)
    );

    // A vault that can't read the other computers' reports leaves the member out. Its own secrets stay.
    looks_again(
        &mut all,
        &body(&recorded["phone"]["list"]["authenticated_operator"]["unavailable_reply"]),
    );
    assert_eq!(reports(&all), []);
    assert_eq!(shown(&all).cards.len(), 1);
    assert_eq!(shown(&all).unreadable, 0);
}

// What became of a request

#[test]
fn a_lost_answer_says_neither_that_it_has_begun_nor_that_it_hasnt() {
    let page = body(json!([report(1, 'a', json!({}))]));
    let odd = answer(json!({"outcome": "of tomorrow"}));
    let unknown = refusal("of_tomorrow");
    for end in [
        End::NotKnown,
        End::Answer(b"{"),
        End::Answer(&odd),
        End::Answer(&unknown),
        End::Refused("of_tomorrow"),
        // The computer has waited for its vault in vain. The vault may still have begun.
        End::Refused("module_timeout"),
    ] {
        let mut all = with_reports(&page);
        let call = revokes(&mut all, 0);
        // A list that was asked for earlier knows nothing of it.
        all.open(NOW);
        let early = only_call(&all.orders(), "secret.list");
        all.ended(call.id, end, clocks(NOW));
        assert_eq!(states(&all), [(ReportState::NotKnown, false)], "{end:?}");
        assert_eq!(ended(&all), [], "{end:?}");
        let orders = all.orders();
        assert_eq!(calls(&orders, REVOKES), [], "it goes out once");
        ends(&mut all, &early, &page);
        assert_eq!(states(&all), [(ReportState::NotKnown, false)], "{end:?}");
        ends(&mut all, &only_call(&orders, "secret.list"), &page);
        assert_eq!(states(&all), [(ReportState::Reported, true)], "{end:?}");
    }
}

#[test]
fn a_transient_write_failure_does_not_prove_that_nothing_began() {
    let page = body(json!([report(1, 'a', json!({}))]));
    for result in [
        json!({"error":{"code":"store_error","class":"transient"}}),
        json!({"error":{"code":"phone_not_registered","class":"permanent","detail":{"causes":[{"started":"yes"}]}}}),
        json!({"error":{"code":"pairing_unavailable","class":"permanent"}}),
        json!({"error":{"code":"unknown","class":"transient"}}),
        json!({"error":{"code":"pairing_unavailable","class":"transient","detail":{"causes":[{"started":"unknown"}]}}}),
        json!({"error":{"code":"pairing_unavailable","class":"transient"},"outcome":"revoked"}),
        json!({"outcome":"not_found","causes":[{"started":"yes"}]}),
    ] {
        let mut all = with_reports(&page);
        let call = revokes(&mut all, 0);
        ends(&mut all, &call, &answer(result.clone()));
        assert_eq!(states(&all), [(ReportState::NotKnown, false)], "{result}");
        assert!(ended(&all).is_empty());
        assert!(calls(&all.orders(), REVOKES).is_empty());
    }
}

/// A report that is missing says nothing, whatever was known of the request before.
#[test]
fn a_report_that_is_gone_is_no_word_about_the_end() {
    let page = body(json!([report(1, 'a', json!({}))]));
    let began = revoked();
    for end in [End::Answer(&began), End::NotKnown] {
        for without in [body(json!([])), list(&[secret("github")], &[])] {
            let mut all = with_reports(&page);
            let call = revokes(&mut all, 0);
            all.ended(call.id, end, clocks(NOW));
            has_list(&mut all, &without);
            assert_eq!(reports(&all), [], "{end:?}");
            assert_eq!(ended(&all), [], "{end:?}");
            assert!(rows(&all, NOW).is_empty(), "{end:?}");
            // It's back, so it can be asked again. Nothing was remembered as ended.
            looks_again(&mut all, &page);
            assert_eq!(states(&all), [(ReportState::Reported, true)], "{end:?}");
        }
    }
}

#[test]
fn what_surely_never_left_is_said_so() {
    let page = body(json!([report(1, 'a', json!({}))]));
    for end in [
        End::NotSent,
        End::NotStored,
        End::Refused("provider_unavailable"),
        End::Refused("phone_not_attested"),
    ] {
        let mut all = with_reports(&page);
        let call = revokes(&mut all, 0);
        all.ended(call.id, end, clocks(NOW));
        assert_eq!(ended(&all), [Ended::RevocationNotStarted], "{end:?}");
        assert_eq!(states(&all), [(ReportState::Reported, false)], "{end:?}");
    }
}

/// A vault can refuse a change because it doesn't know the phone's keys yet. Most changes are sent once more after it was told them. This
/// one isn't, because the report can be another one by then.
#[test]
fn it_never_goes_again_by_itself() {
    let mut all = with_reports(&body(json!([report(1, 'a', json!({}))])));
    let call = revokes(&mut all, 0);
    ends(&mut all, &call, &refusal("phone_not_registered"));
    let orders = all.orders();
    assert!(orders.contains(&Order::Register(key(0))));
    all.registered(&key(0), Ok(()), clocks(NOW));
    assert_eq!(calls(&all.orders(), REVOKES), []);
    assert_eq!(ended(&all), [Ended::RevocationNotStarted]);
}

/// The vault of the first computer may have begun. The second one has the same report, and can't know that.
#[test]
fn a_lost_request_is_not_offered_again_at_another_vault() {
    let page = body(json!([report(2, 'a', json!({}))]));
    let mut all = opened(2, &page);
    let call = revokes(&mut all, 0);
    all.ended(call.id, End::NotKnown, clocks(NOW));
    let orders = all.orders();
    let list = the_list_of_the_page(&all, &orders);
    all.ended(list.id, End::NotSent, clocks(NOW));
    let orders = all.orders();
    assert!(matches!(&all.page(NOW).kept, Kept::At { computer, .. } if computer.key == key(1)));
    let list = the_list_of_the_page(&all, &orders);
    ends(&mut all, &list, &page);
    assert_eq!(states(&all), [(ReportState::NotKnown, false)]);
    assert_eq!(all.press_revoke_reported(&reports(&all)[0].key), None);
    assert_eq!(calls(&all.orders(), REVOKES), []);
}

// The question

/// Each of these happens between the tap and the yes, and between the yes and the moment at which it would leave.
#[test]
fn a_yes_counts_only_for_what_stood_there() {
    type Happens = fn(&mut Secrets);
    let cases: [(&str, Happens); 15] = [
        ("another record", |all| {
            let new = json!({"record_digest": "e".repeat(64)});
            looks_again(all, &body(json!([report(1, 'a', new)])));
        }),
        ("another computer", |all| {
            looks_again(all, &body(json!([report(2, 'a', json!({}))])));
        }),
        ("another id", |all| {
            looks_again(all, &body(json!([report(1, 'b', json!({}))])));
        }),
        ("another secret", |all| {
            let new = with(report(1, 'a', json!({})), json!({"name": "gitlab"}));
            looks_again(all, &body(json!([new])));
        }),
        ("other methods", |all| {
            looks_again(
                all,
                &body(json!([report(1, 'a', json!({"methods": ["GET"]}))])),
            );
        }),
        ("its workers, too", |all| {
            let new = json!({"holder": {"kind": "agent", "agent_id": "ada", "workers": true}});
            looks_again(all, &body(json!([report(1, 'a', new)])));
        }),
        ("not offered any more", |all| {
            let new = with(report(1, 'a', json!({})), json!({"can_revoke": false}));
            looks_again(all, &body(json!([new])));
        }),
        ("being removed", |all| {
            looks_again(
                all,
                &body(json!([report(1, 'a', json!({"removing": true}))])),
            );
        }),
        ("twice", |all| {
            let same = report(1, 'a', json!({}));
            looks_again(all, &body(json!([same, same])));
        }),
        ("one that reads the same", |all| {
            let two = json!([report(1, 'a', json!({})), report(1, 'b', json!({}))]);
            looks_again(all, &body(two));
        }),
        ("gone", |all| looks_again(all, &body(json!([])))),
        ("no evidence", |all| {
            looks_again(all, &list(&[secret("github")], &[]));
        }),
        ("a new session", |all| {
            all.session(&key(0), false, NOW);
            all.session(&key(0), true, NOW);
            // Even the same words in the new session are another reading.
            has_list(all, &body(json!([report(1, 'a', json!({}))])));
        }),
        ("no call for it", |all| {
            let old = Computer {
                offers_revoke: false,
                ..computer(0)
            };
            all.set_computers(vec![old], NOW);
        }),
        ("no list", |all| {
            all.open(NOW);
            let list = only_call(&all.orders(), "secret.list");
            all.ended(list.id, End::NotSent, clocks(NOW));
        }),
    ];
    for (what, happens) in cases {
        let page = body(json!([report(1, 'a', json!({}))]));
        let mut all = with_reports(&page);
        let old = reports(&all)[0].key.clone();
        let sheet = all.press_revoke_reported(&old).unwrap();
        happens(&mut all);
        assert_eq!(all.sheet(), None, "{what}");
        let _ = all.orders();
        all.confirm(sheet);
        assert_eq!(calls(&all.orders(), REVOKES), [], "{what}");
        // The old row, tapped a moment too late.
        assert_eq!(all.press_revoke_reported(&old), None, "{what}");

        let mut all = with_reports(&page);
        let call = revokes(&mut all, 0);
        happens(&mut all);
        assert!(!all.may_dispatch(call.id), "{what}");
    }

    // Nothing has changed, so the question stays, and so does the yes.
    let page = body(json!([report(1, 'a', json!({}))]));
    let mut all = with_reports(&page);
    let sheet = all.press_revoke_reported(&reports(&all)[0].key).unwrap();
    looks_again(&mut all, &page);
    assert_eq!(question(&all).id, sheet);
    all.confirm(sheet);
    let call = only_call(&all.orders(), REVOKES);
    looks_again(&mut all, &page);
    assert!(all.may_dispatch(call.id));
    all.confirm(sheet);
    assert_eq!(calls(&all.orders(), REVOKES), [], "one yes is one request");
}

#[test]
fn a_change_to_the_reviewed_question_stops_a_queued_revocation() {
    let page = body(json!([report(1, 'a', json!({}))]));
    for change in ["computer name", "Fonso name", "local key", "scope"] {
        let mut all = with_reports(&page);
        let call = revokes(&mut all, 0);
        match change {
            "computer name" => all.set_account_members([(vault(1).into(), "attic".into())].into()),
            "Fonso name" => all.set_fonso_names(BTreeMap::new()),
            "local key" => looks_again(&mut all, &body_of(&[], json!([report(1, 'a', json!({}))]))),
            _ => looks_again(
                &mut all,
                &body(json!([
                    report(1, 'a', json!({})),
                    report(1, 'b', json!({"methods":["GET"]}))
                ])),
            ),
        }
        assert!(!all.may_dispatch(call.id), "{change}");
    }
}

/// The words of the question can change without the report.
#[test]
fn a_question_with_other_words_ends_and_the_list_is_read_again() {
    type Happens = fn(&mut Secrets);
    let cases: [(&str, Happens); 3] = [
        ("the Fonso", |all| all.set_fonso_names(BTreeMap::new())),
        ("the computer", |all| {
            all.set_account_members([(vault(1).into(), "attic".into())].into());
        }),
        ("the key with the same name", |all| {
            looks_again(all, &body_of(&[], json!([report(1, 'a', json!({}))])));
        }),
    ];
    for (what, happens) in cases {
        // Without their names the two holders read alike.
        let bo = json!({"holder": {"kind": "agent", "agent_id": "bo", "workers": false}});
        let two = json!([report(1, 'a', json!({})), report(1, 'b', bo)]);
        let mut all = with_reports(&body(two));
        let sheet = all.press_revoke_reported(&reports(&all)[0].key).unwrap();
        assert!(question(&all).has_same_name);
        happens(&mut all);
        assert_eq!(all.sheet(), None, "{what}");
        if what != "the key with the same name" {
            let _ = only_call(&all.orders(), "secret.list");
        }
        all.confirm(sheet);
        assert_eq!(calls(&all.orders(), REVOKES), [], "{what}");
    }
}

#[test]
fn the_question_says_what_tells_two_reports_apart() {
    let asked = |all: &mut Secrets, at: usize| {
        let row = reports(all)[at].clone();
        assert!(row.can_revoke);
        all.press_revoke_reported(&row.key).unwrap();
        let scope = question(all).scope;
        // It's the same on both, or the person couldn't find the row again.
        assert!(scope.is_none() || scope.as_ref() == Some(&row.scope));
        scope
    };
    // One holder with two methods.
    let two = json!([
        automation('a', "GET", "one"),
        automation('b', "POST", "one")
    ]);
    let mut all = with_reports(&body(two));
    let scope = asked(&mut all, 1).expect("they can be confused");
    assert_eq!((scope.methods, scope.install), (vec![text("POST")], None));
    let call = revokes(&mut all, 1);
    assert_eq!(params(&call)["shown"]["grant_id"], "b".repeat(32));

    // Only the installation is another one.
    let two = json!([automation('a', "GET", "one"), automation('b', "GET", "two")]);
    let mut all = with_reports(&body(two));
    assert_eq!(asked(&mut all, 0).unwrap().install, Some(text("one")));
    assert_eq!(asked(&mut all, 1).unwrap().install, Some(text("two")));

    // Two holders, two secrets or two computers are told apart by the names in the sentence.
    let bo = json!({"holder": {"kind": "agent", "agent_id": "bo", "workers": false}});
    let gitlab = with(report(1, 'c', json!({})), json!({"name": "gitlab"}));
    let all_four = json!([
        report(1, 'a', json!({})),
        report(1, 'b', bo),
        gitlab,
        report(2, 'a', json!({}))
    ]);
    let mut all = with_reports(&body(all_four));
    for at in 0..4 {
        assert_eq!(asked(&mut all, at), None);
    }
}

#[test]
fn what_nobody_can_tell_apart_offers_nothing() {
    let can = |all: &Secrets| states(all).iter().map(|one| one.1).collect::<Vec<_>>();
    // Everything that the page says is the same. Two moments at which they end read alike, too.
    let ends = |at: i64| json!({"duration": "hour", "expires_at_ms": NOW + at});
    let two = json!([
        report(1, 'a', ends(MINUTE)),
        report(1, 'b', ends(MINUTE + 1))
    ]);
    assert_eq!(can(&with_reports(&body(two))), [false, false]);
    let two = json!([automation('a', "GET", "one"), automation('b', "GET", "one")]);
    assert_eq!(can(&with_reports(&body(two))), [false, false]);
    // Two holders with one name.
    let bo = json!({"holder": {"kind": "agent", "agent_id": "bo", "workers": false}});
    let mut all = with_reports(&body(json!([
        report(1, 'a', json!({})),
        report(1, 'b', bo)
    ])));
    assert_eq!(can(&all), [true, true]);
    all.set_fonso_names(ada().into_keys().map(|id| (id, "Ada".into())).collect());
    assert_eq!(can(&all), [false, false]);
    // A holder that this version doesn't know.
    let other = report(1, 'a', json!({"holder": {"kind": "of tomorrow"}}));
    assert_eq!(can(&with_reports(&body(json!([other])))), [false]);
    // The vault doesn't report about itself.
    assert_eq!(
        can(&with_reports(&body(json!([report(0, 'a', json!({}))])))),
        [false]
    );
}

#[test]
fn two_computers_with_one_name_have_a_mark() {
    let two = body(json!([
        report(1, 'a', json!({})),
        report(2, 'a', json!({}))
    ]));
    let mut all = with_reports(&two);
    let computers = |all: &Secrets| -> Vec<(Option<String>, Option<String>)> {
        (shown(all).reported.iter())
            .map(|one| {
                let ReportedComputer { member, mark } = &one.computer;
                let text = |text: &std::sync::Arc<str>| text.to_string();
                (member.name.as_ref().map(text), mark.as_ref().map(text))
            })
            .collect()
    };
    let (third, fourth) = ("3".repeat(8), "4".repeat(8));
    // One has no name, so its mark is all that it has.
    let unnamed = (None, Some(fourth.clone()));
    assert_eq!(computers(&all), [(Some("laptop".into()), None), unnamed]);
    let same = [
        (vault(1).into(), "Laptop".into()),
        (vault(2).into(), "laptop".into()),
    ];
    all.set_account_members(same.into());
    let mut both = computers(&all);
    both.sort();
    let named = |name: &str, mark: &String| (Some(name.to_owned()), Some(mark.clone()));
    assert_eq!(both, [named("Laptop", &third), named("laptop", &fourth)]);
    assert_eq!(states(&all), [(ReportState::Reported, true); 2]);
    // The paired computer has the name of the one that reports.
    all.set_account_members(
        [
            (vault(1).into(), "studio".into()),
            (vault(2).into(), "attic".into()),
        ]
        .into(),
    );
    assert!(computers(&all).contains(&named("studio", &third)));
    // The pairing's name goes before the one of the account.
    let laptop = Computer {
        name: "my laptop".into(),
        ..computer(1)
    };
    all.set_computers(vec![computer(0), laptop], NOW);
    assert!(computers(&all).contains(&(Some("my laptop".into()), None)));
}

// The list

#[test]
fn a_report_that_cant_be_read_costs_nothing_else() {
    let good = report(1, 'a', json!({}));
    let bad = [
        json!(3),
        with(good.clone(), json!({"computer": "laptop"})),
        with(good.clone(), json!({"name": "a b"})),
        with(good.clone(), json!({"can_revoke": "yes"})),
        report(1, 'b', json!({"record_digest": null})),
        report(1, 'b', json!({"record_digest": "b"})),
        report(1, 'b', json!({"grant_id": "short"})),
        report(1, 'b', json!({"state": "removed"})),
        report(1, 'b', json!({"state": "of tomorrow"})),
        report(1, 'b', json!({"removing": "yes"})),
        report(1, 'b', json!({"methods": []})),
        report(
            1,
            'b',
            json!({"holder": {"kind": "agent", "workers": false}}),
        ),
        report(
            1,
            'b',
            json!({"holder": {"kind": "agent", "agent_id": "ada"}}),
        ),
        report(
            1,
            'b',
            json!({"holder": {"kind": "flow", "flow_id": "deploy", "version": 2}}),
        ),
    ];
    let count = u32::try_from(bad.len()).unwrap();
    let mut rows = bad.to_vec();
    rows.push(good);
    let all = with_reports(&body(json!(rows)));
    assert_eq!(states(&all), [(ReportState::Reported, true)]);
    assert_eq!(shown(&all).unreadable, count);
    assert_eq!(shown(&all).cards.len(), 1);
    for broken in [json!(null), json!({}), json!("reports")] {
        let all = with_reports(&body(broken));
        assert_eq!((reports(&all), shown(&all).unreadable), (vec![], 1));
        assert_eq!(shown(&all).cards.len(), 1);
        assert!(all.page(NOW).can_add);
    }

    // A "Revoke" of a permission of this vault still ends by its own list, whatever stands among the reports.
    let mut own = secret("github");
    own["fleet_grants"] = json!([grant('c', "live")]);
    let mut all = opened(1, &body_of(&[own], json!([3])));
    let sheet = all.press_revoke(&only_row(&all).key, NOW).unwrap();
    all.confirm(sheet);
    let call = only_call(&all.orders(), REVOKES);
    assert_eq!(params(&call), json!({"grant_id": "c".repeat(32)}));
    assert!(all.may_dispatch(call.id));
    ends(&mut all, &call, &revoked());
    has_list(&mut all, &body(json!([3])));
    assert!(rows_of(&all).is_empty());
}

fn rows_of(all: &Secrets) -> Vec<Row> {
    rows(all, NOW)
}

#[test]
fn reports_come_only_with_a_whole_list_of_the_pages_vault() {
    let one = json!([report(2, 'a', json!({}))]);
    let mut value: Value = serde_json::from_slice(&body(one.clone())).unwrap();
    value["result"]["catch_up"]["complete"] = false.into();
    let all = with_reports(value.to_string().as_bytes());
    assert_eq!((reports(&all), shown(&all).unreadable), (vec![], 0));
    value["result"].as_object_mut().unwrap().remove("mode");
    let all = with_reports(value.to_string().as_bytes());
    assert_eq!(reports(&all), []);

    // Another computer is read beside the page, for what it keeps alone.
    let mut all = paired(2);
    all.open(NOW);
    for call in calls(&all.orders(), "secret.home") {
        ends(&mut all, &call, &shared_home());
    }
    let Kept::At { computer, .. } = all.page(NOW).kept else {
        panic!("a computer has them");
    };
    for call in calls(&all.orders(), "secret.list") {
        let is_the_page = call.computer == computer.key;
        ends(
            &mut all,
            &call,
            &body(if is_the_page { json!([]) } else { one.clone() }),
        );
    }
    assert_eq!((reports(&all), shown(&all).unreadable), (vec![], 0));
}

/// The page has it already, checked by the vault. Only the very same record is the same.
#[test]
fn a_permission_that_the_page_shows_itself_is_not_reported_again() {
    let mut value: Value =
        serde_json::from_slice(&github(&[], &[(1, vec![grant('a', "live")])])).unwrap();
    let new = json!({"record_digest": "e".repeat(64)});
    value["result"]["shown_grants"] = json!([
        report(1, 'a', json!({})),
        report(2, 'a', json!({})),
        report(1, 'a', new),
        report(1, 'b', json!({"methods": ["GET"]})),
    ]);
    let all = with_reports(value.to_string().as_bytes());
    assert_eq!(rows(&all, NOW).len(), 1);
    let left = reports(&all).into_iter();
    let left: Vec<_> = left.map(|row| (row.key.computer, row.key.digest)).collect();
    assert_eq!(left.len(), 3);
    assert!(!left.contains(&(vault(1).into(), "a".repeat(64).into())));
}

#[test]
fn a_search_looks_for_the_computer_the_holder_and_the_key() {
    let bo = json!({"holder": {"kind": "agent", "agent_id": "bo", "workers": false}});
    let gitlab = with(report(2, 'b', bo), json!({"name": "gitlab"}));
    let one = automation('c', "GET", "one");
    let mut all = with_reports(&body(json!([report(1, 'a', json!({})), gitlab, one])));
    for (search, found) in [
        ("", 3),
        ("laptop", 2),
        ("ada", 1),
        ("BO", 1),
        ("deploy", 1),
        ("gitlab", 1),
        ("laptop ada github", 1),
        ("laptop bo", 0),
        ("44444444", 1),
        ("tides", 0),
    ] {
        all.search(search);
        assert_eq!(reports(&all).len(), found, "{search}");
        // Nothing becomes unique because the other one is out of sight.
        assert!(states(&all).iter().all(|one| one.1), "{search}");
    }
    // The search hides one of two that read the same, and the other one still can't be told from it.
    let mut all = with_reports(&body(json!([
        report(1, 'a', json!({})),
        report(1, 'b', json!({}))
    ])));
    all.search("github");
    assert_eq!(states(&all), [(ReportState::Reported, false); 2]);

    // Only reports: the page isn't empty, so there's something to look through.
    let all = with_reports(&body_of(&[], json!([report(1, 'a', json!({}))])));
    assert!(!shown(&all).is_empty);
}
