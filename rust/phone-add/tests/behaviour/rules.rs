use super::{fakes::*, *};

fn question(recipients: bool) -> World {
    let mut world = World::new(false, recipients);
    world.enter();
    world.settle();
    assert_eq!(world.adder.page().title, page::Title::Add);
    world
}

fn press(world: &mut World) {
    assert!(world.press(page::Press::Add));
}

fn far_press(world: &mut World) {
    assert!(world.press(page::Press::AddAnyway));
    world.tick(500);
    assert!(world.press(page::Press::PressAgainToAdd));
}

fn decision_write(work: &Work) -> bool {
    matches!(
        work,
        Work::Write(Write {
            value: Some((Phase::Deciding, _)),
            ..
        })
    )
}

fn receipt_write(work: &Work) -> bool {
    matches!(
        work,
        Work::Write(Write {
            value: Some((Phase::Approving, _)),
            ..
        })
    )
}

#[test]
fn look_up_sends_only_the_finder_and_ignores_a_stale_take_reply() {
    let mut world = World::new(false, false);
    world.enter();
    let take = world.orders.pop_front().unwrap();
    assert!(matches!(take.work, Work::Take { .. }));
    let number = take.number;
    let answer = world.execute(take).unwrap();
    world.answer(number + 42, answer);
    assert!(world.orders.is_empty());
    assert!(world.runs.is_empty());
}

#[test]
fn typing_another_code_does_not_reuse_the_first_computers_check() {
    let mut first = question(false);
    press(&mut first);
    first.until(|work| matches!(work, Work::Sign { .. }));
    let order = first.orders.pop_front().unwrap();
    let number = order.number;
    let answer = first.execute(order).unwrap();
    first.tick(601_000);
    first.settle();
    assert!(first.press(page::Press::TypeAgain));

    let mut second = World::new(false, false);
    second.now.steady = first.now.steady;
    second.target.device_key = binding(99, false).computer.device_key;
    second.adder = first.adder;
    second.enter();
    second.settle();
    press(&mut second);
    second.until(|work| matches!(work, Work::Sign { .. }));
    let second_number = second.orders.front().unwrap().number;
    second.answer(number, answer);
    assert!(second.adder.waits_for(second_number));
    assert!(second.record.is_none());
    assert!(second.m3.is_none());
    second.settle();
    assert!(second.gets_paired);
    assert_eq!(second.signs.len(), 1);
}

#[test]
fn exchange_counts_once_before_message_one_and_finishes_after_authenticated_two() {
    let mut world = World::new(false, false);
    world.enter();
    world.until(|work| matches!(work, Work::BeginRun { .. }));
    assert_eq!(world.sent_one, 0);
    assert!(world.step());
    world.settle();
    assert_eq!(world.sent_one, 1);
    assert_eq!(world.run_finished, [RunOutcome::Good]);
}

#[test]
fn guess_limit_blocks_the_exchange_without_sending_message_one() {
    let mut world = World::new(false, false);
    world.enter();
    world.until(|work| matches!(work, Work::BeginRun { .. }));
    let begin = world.orders.pop_front().unwrap();
    world.answer(begin.number, Answer::RunStarted(RunStart::Limited(9000)));
    world.settle();
    assert_eq!(world.sent_one, 0);
    assert!(world.declined);
}

#[test]
fn failed_guess_and_an_old_second_message_never_create_a_question() {
    let mut first = question(false);
    let mut world = World::new(false, false);
    let mut wrong = world.code.as_str().to_owned();
    let final_digit = wrong.pop().unwrap();
    wrong.push(if final_digit == '0' { '1' } else { '0' });
    world.event(Event::Typed(wrong.into()));
    world.until(|work| matches!(work, Work::ReadMessages { after: 1, .. }));
    assert_eq!(world.sent_one, 1);
    assert!(world.m2.is_none());
    let replay = first.m2.take().unwrap();
    let read = world.orders.pop_front().unwrap();
    world.answer(
        read.number,
        Answer::Messages(Ok(Messages {
            request: REQUEST.into(),
            state: ExchangeState::Taken,
            expires_at_ms: WALL + 60_000,
            messages: vec![(2, replay)],
            network: Some(Network::Same),
        })),
    );
    world.settle();
    assert_ne!(world.adder.page().title, page::Title::Add);
    assert_eq!(world.run_finished, [RunOutcome::WithoutResult]);
    assert!(world.declined);
}

#[test]
fn cross_kind_replay_cannot_start_the_same_run() {
    let mut world = World::new(false, false);
    world.enter();
    world.until(|work| matches!(work, Work::BeginRun { .. }));
    let begin = world.orders.pop_front().unwrap();
    assert!(
        world
            .execute(Order {
                number: begin.number,
                work: begin.work
            })
            .is_some()
    );
    world.restart();
    world.adder = Adder::new(On {
        camera: true,
        ..on()
    });
    world.event(Event::Identity(world.identity.clone()));
    world.event(Event::Scanned(world.scan_code.as_str().to_owned().into()));
    world.settle();
    assert_eq!(world.runs.len(), 1);
    assert_eq!(world.sent_one, 0);
    assert!(world.declined);
}

#[test]
fn challenge_mismatch_in_name_key_request_or_network_never_reaches_the_person() {
    for tamper in [Tamper::Name, Tamper::Key, Tamper::Id, Tamper::Far] {
        let mut world = World::new(false, true);
        world.tamper = tamper;
        world.enter();
        world.settle();
        assert_ne!(world.adder.page().title, page::Title::Add);
        assert!(world.signs.is_empty());
        assert!(world.declined);
    }
}

#[test]
fn check_accepts_high_s_and_uses_one_signature_for_the_account_and_statement() {
    let mut world = question(true);
    world.high_s = true;
    press(&mut world);
    world.settle();
    assert_eq!(world.signs.len(), 1);
    assert!(
        world.signs[0]
            .expose()
            .starts_with(b"ck-phone-device-add-both-v1|")
    );
    assert!(world.approved.is_some());
    assert!(world.left.is_some());
    assert_eq!(world.destination_deliveries.len(), 1);
}

#[test]
fn the_add_prompt_names_the_authenticated_computer_and_the_network_being_signed() {
    let mut world = question(true);
    world.network = Network::Other(page::Place::default());
    world.event(Event::Network {
        request: REQUEST.into(),
        network: world.network.clone(),
    });
    let shown = world.adder.page().name.unwrap();
    far_press(&mut world);
    world.until(|work| matches!(work, Work::Sign { .. }));
    let order = world.orders.pop_front().unwrap();
    let Work::Sign {
        prompt: phone_add::SignFor::Consent(prompt),
        ..
    } = &order.work
    else {
        panic!("the addition did not ask for its own prompt");
    };
    assert_eq!(prompt.name, shown);
    assert!(prompt.from_other_network);
    assert!(!prompt.only_connects);
    let number = order.number;
    let answer = world.execute(order).unwrap();
    world.answer(number, answer);
    world.settle();
    assert_eq!(world.approval.as_ref().unwrap().effective_after_ms, 600_000);
}

#[test]
fn signatures_for_another_number_text_or_key_do_not_count() {
    let mut world = question(true);
    press(&mut world);
    world.until(|work| matches!(work, Work::Sign { .. }));
    let sign_order = world.orders.pop_front().unwrap();
    let number = sign_order.number;
    let signed = world.execute(sign_order).unwrap();
    world.answer(number + 1, signed);
    assert!(world.orders.is_empty());
    let wrong = sign(
        &Bytes::new(b"different locally checked text".to_vec()),
        false,
    );
    world.answer(number, Answer::Checked(Checked::Passed(Some(wrong))));
    world.settle();
    assert!(world.declined);
    assert!(world.approved.is_none());
    assert!(world.record.is_none());
}

#[test]
fn a_network_change_during_the_check_discards_the_old_yes_and_prepares_far() {
    let mut world = question(true);
    press(&mut world);
    world.until(|work| matches!(work, Work::Sign { .. }));
    let old = world.orders.pop_front().unwrap();
    let number = old.number;
    let reply = world.execute(old).unwrap();
    world.network = Network::Other(page::Place::default());
    world.event(Event::Network {
        request: REQUEST.into(),
        network: world.network.clone(),
    });
    world.answer(number, reply);
    assert!(world.orders.is_empty());
    far_press(&mut world);
    world.settle();
    assert_eq!(world.approval.as_ref().unwrap().effective_after_ms, 600_000);
}

#[test]
fn replacing_a_pairing_during_the_check_does_not_authorize_its_new_id() {
    for changed_locally in [false, true] {
        let mut world = question(true);
        press(&mut world);
        world.until(|work| matches!(work, Work::Sign { .. }));
        let old = world.orders.pop_front().unwrap();
        let number = old.number;
        let reply = world.execute(old).unwrap();
        if changed_locally {
            world.bindings[0].local_pairing += 1;
        } else {
            world.bindings[0].pairing_id = "a-new-pairing".into();
        }
        world.event(Event::Paired(world.bindings.clone()));
        world.answer(number, reply);
        assert!(world.orders.is_empty());
        press(&mut world);
        world.settle();
        assert_eq!(world.approval.as_ref().unwrap().computers.len(), 1);
        assert!(world.destination_deliveries.is_empty());
    }
}

#[test]
fn store_puts_the_yes_and_prepared_signature_in_one_deciding_write() {
    let mut world = question(true);
    press(&mut world);
    world.until(decision_write);
    assert!(world.m3.is_none());
    assert!(world.approved.is_none());
    assert!(world.step());
    assert_eq!(world.record.as_ref().unwrap().phase, Phase::Deciding as u32);
    let row = world.row_json().unwrap();
    assert!(row["decision"]["statement"]["der"].is_string());
    assert!(row["decision"]["message"].is_string());
    assert!(row["decision"]["approval"].is_string());
    assert!(row["ready"].is_null());
    assert!(matches!(
        world.orders.front().unwrap().work,
        Work::SendMessage { .. }
    ));
}

#[test]
fn message_three_uses_the_stored_bytes_and_full_disk_never_sends_it() {
    let mut world = question(true);
    press(&mut world);
    world.until(decision_write);
    world.db = Disk::Full;
    world.settle();
    assert!(world.m3.is_none());
    assert!(world.approved.is_none());
    assert!(world.declined);
}

#[test]
fn receipt_is_not_used_after_sleep_or_on_another_boot() {
    for reboot in [false, true] {
        let mut world = question(false);
        press(&mut world);
        world.until(|work| matches!(work, Work::ReadMessages { after: 3, .. }));
        assert!(world.made_receipt);
        let poll = world.orders.pop_front().unwrap();
        let id = poll.number;
        let reply = world.execute(poll).unwrap();
        if reboot {
            world.now.boot += 1;
            world.now.steady = 0;
            world.restart();
        } else {
            world.now.steady += 60_001;
            world.now.wall -= 4_000;
            world.answer(id, reply);
        }
        world.settle();
        assert!(world.declined);
        assert!(world.approved.is_none());
    }
}

#[test]
fn receipt_poll_uses_retry_after_and_does_not_duplicate_a_poll_in_flight() {
    let mut world = question(false);
    press(&mut world);
    world.until(|work| matches!(work, Work::ReadMessages { after: 3, .. }));
    let first = world.orders.pop_front().unwrap();
    world.answer(
        first.number,
        Answer::Messages(Err(CallError::Refused(Refusal::RateLimited, Some(12_000)))),
    );
    world.event(Event::Online);
    world.tick(11_999);
    assert!(world.orders.is_empty());
    world.tick(1);
    let second = world.orders.pop_front().unwrap();
    assert!(matches!(second.work, Work::ReadMessages { after: 3, .. }));
    world.event(Event::Online);
    assert!(world.orders.is_empty());
    world.answer(
        second.number,
        Answer::Messages(Err(CallError::NotSent(NotSent::AlreadyReading))),
    );
    world.tick(1_000);
    assert!(world.orders.is_empty());
    world.event(Event::PollSlotFreed);
    world.settle();
    assert!(world.approved.is_some());
}

#[test]
fn receipt_poll_retries_an_unknown_answer_in_time() {
    let mut world = question(false);
    press(&mut world);
    world.until(|work| matches!(work, Work::ReadMessages { after: 3, .. }));
    let first = world.orders.pop_front().unwrap();
    world.answer(
        first.number,
        Answer::Messages(Err(CallError::Unknown(Unknown::NoAnswer))),
    );
    assert_eq!(world.adder.wakes_at(), Some(world.now.steady + 1_000));
    world.tick(1_000);
    world.settle();
    assert!(world.approved.is_some());
}

#[test]
fn early_approved_and_negative_receipts_do_not_authorize_any_release() {
    for early in [false, true] {
        let mut world = question(true);
        world.positive = false;
        if early {
            world.exchange_state = ExchangeState::Approved
        }
        press(&mut world);
        world.settle();
        assert!(world.approved.is_none());
        assert!(world.left.is_none());
        assert!(world.declined);
    }
}

#[test]
fn approve_waits_for_the_receipt_write_and_restarts_with_exact_bytes() {
    let mut world = question(true);
    press(&mut world);
    world.until(receipt_write);
    assert!(world.made_receipt);
    assert!(world.approved.is_none());
    let order = world.orders.pop_front().unwrap();
    assert!(matches!(
        world.execute(order),
        Some(Answer::Written(Written::Row(_)))
    ));
    let stored = world.record_body("decision", "approval").unwrap();
    world.restart();
    world.settle();
    assert_eq!(world.approved.as_ref().unwrap().expose(), stored);
    assert_eq!(world.signs.len(), 1);
}

#[test]
fn restart_in_deciding_never_uses_an_old_receipt_or_finishes_a_statement() {
    let mut world = question(true);
    press(&mut world);
    world.until(receipt_write);
    assert_eq!(world.record.as_ref().unwrap().phase, Phase::Deciding as u32);
    world.restart();
    world.settle();
    assert!(world.declined);
    assert!(world.approved.is_none());
    assert!(world.left.is_none());
    assert_eq!(world.proof_drops, 1);
}

#[test]
fn hand_out_addresses_the_frozen_pairing_once_it_is_connected() {
    let mut world = question(true);
    world.silent_leave = Some(CallError::Unknown(Unknown::NoAnswer));
    press(&mut world);
    world.settle();
    assert_eq!(world.destination_deliveries.len(), 1);
    assert!(world.left.is_none());
    assert!(world.record.is_some(), "only one recipient has answered");
    world.bindings[1].connected = true;
    world.bindings.push(binding(13, true));
    world.event(Event::Paired(world.bindings.clone()));
    world.settle();
    assert_eq!(world.destination_deliveries.len(), 2);
    assert_eq!(world.destination_deliveries[1].pairing_id, "pair-test-12");
    world.tick(1_000);
    world.settle();
    assert!(world.record.is_none(), "all recipients answered directly");
}

#[test]
fn a_service_approval_refusal_does_not_deliver_a_signed_statement_to_a_peer() {
    let mut world = question(true);
    world.change_at_approve = true;
    press(&mut world);
    world.settle();
    assert!(
        world.left.is_some(),
        "leaving the statement at the service still comes first"
    );
    assert!(world.declined);
    assert!(world.destination_deliveries.is_empty());
}

#[test]
fn direct_delivery_waits_for_the_approval_answer_even_after_the_service_commits() {
    let mut world = question(true);
    world.silent_approve = Some(CallError::Unknown(Unknown::NoAnswer));
    press(&mut world);
    world.settle();
    assert!(world.approved.is_some());
    assert!(!world.approval_answered);
    assert!(world.destination_deliveries.is_empty());
    world.event(Event::Online);
    world.settle();
    assert!(world.approval_answered);
    assert_eq!(world.destination_deliveries.len(), 1);
}

#[test]
fn direct_delivery_for_an_existing_member_needs_no_account_approval() {
    let mut world = World::new(true, true);
    world.enter();
    world.settle();
    assert!(world.press(page::Press::Connect));
    world.settle();
    assert_eq!(world.approved_count, 0);
    assert!(world.left.is_some());
    assert_eq!(world.destination_deliveries.len(), 1);
}

#[test]
fn a_recipient_offline_for_days_does_not_block_the_next_add() {
    let mut world = question(true);
    press(&mut world);
    world.settle();
    assert!(world.left.is_some());
    assert!(world.gets_paired);
    assert!(!world.bindings[1].connected);
    assert!(world.record.is_none());
    world.restart();
    world.enter();
    assert!(matches!(
        world.orders.front().unwrap().work,
        Work::Take { .. }
    ));
}

#[test]
fn a_late_removal_uses_the_service_id_without_the_addition_record() {
    let mut world = question(false);
    press(&mut world);
    world.settle();
    assert!(world.record.is_none());
    world.event(Event::RemovedElsewhere {
        request: REQUEST.into(),
        device_id: Some(world.target.device_key.clone()),
    });
    assert!(matches!(
        world.orders.front().unwrap().work,
        Work::EndPairing {
            device_id: Some(_),
            ..
        }
    ));
    world.settle();
    assert!(world.out);
}

#[test]
fn a_lost_cancel_challenge_retries_the_check_when_online() {
    let mut world = waiting_to_work();
    assert!(world.press(page::Press::Remove));
    world.until(|work| matches!(work, Work::CancelChallenge { .. }));
    let number = world.orders.pop_front().unwrap().number;
    world.answer(
        number,
        Answer::Challenge(Err(CallError::Unknown(Unknown::NoAnswer))),
    );
    assert!(!world.adder.is_over());
    world.event(Event::Online);
    world.until(|work| {
        matches!(
            work,
            Work::Sign {
                prompt: SignFor::Cancel,
                ..
            }
        )
    });
    assert!(world.cancel.is_none());
    let number = world.orders.pop_front().unwrap().number;
    world.answer(number, Answer::Checked(Checked::Cancelled));
    assert_eq!(world.adder.page().title, page::Title::Added);
    assert!(world.cancel.is_none());
}

#[test]
fn full_disk_retries_the_removing_write_before_sending_cancel() {
    let mut world = waiting_to_work();
    assert!(world.press(page::Press::Remove));
    world.db = Disk::Full;
    world.settle();
    assert!(!world.adder.is_over());
    assert!(world.cancel.is_none());
    assert!(!world.gets_paired);

    world.db = Disk::Good;
    world.event(Event::Online);
    world.settle();
    assert!(world.out);
    assert!(!world.gets_paired);
}

#[test]
fn an_expired_wait_resends_the_approval_before_taking_in_a_joined_computer() {
    let mut world = waiting_to_work();
    let approved = world.approved.clone().unwrap();
    world.tick(600_000);
    world.until(world_is_approve);
    assert!(!world.gets_paired);
    let order = world.orders.pop_front().unwrap();
    let Work::Approve { body, .. } = order.work else {
        unreachable!()
    };
    assert_eq!(body.expose(), approved.expose());
    world.answer(
        order.number,
        Answer::AddView(Ok(AddView {
            state: AddState::Joined,
            ..world.view()
        })),
    );
    world.settle();
    assert!(world.gets_paired);
}

#[test]
fn a_replayed_waiting_approval_does_not_restart_the_whole_network_delay() {
    let mut world = waiting_to_work();
    world.now.wall += 299_500;
    world.now.steady += 299_500;
    let original_works_at = world.view().works_at_ms - 300_000;
    world.restart();
    world.until(world_is_approve);
    let number = world.orders.pop_front().unwrap().number;
    world.answer(
        number,
        Answer::AddView(Ok(AddView {
            approved_at_ms: original_works_at - 600_000,
            works_at_ms: original_works_at,
            ..world.view()
        })),
    );
    world.settle();
    assert!(!world.gets_paired);
    world.tick(300_000);
    world.until(world_is_approve);
    assert!(!world.gets_paired);
}

fn waiting_to_work() -> World {
    let mut world = World::new(false, false);
    world.network = Network::Other(page::Place::default());
    world.enter();
    world.settle();
    far_press(&mut world);
    world.settle();
    world.tick(500);
    world
}

#[test]
fn take_back_writes_the_distinct_signature_before_sending_cancel() {
    let mut world = waiting_to_work();
    assert!(world.press(page::Press::Remove));
    world.until(|work| matches!(work, Work::Cancel { .. }));
    let raw = world.row_json().unwrap()["cancel"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(!raw.is_empty());
    world.settle();
    assert_eq!(world.signs.len(), 2);
    assert!(
        world.signs[1]
            .expose()
            .starts_with(b"ck-phone-device-add-cancel-v1|")
    );
    assert!(world.cancel.is_some());
    assert!(world.out);
    assert!(world.record.is_none());
}

#[test]
fn decline_sends_an_encrypted_no_if_no_yes_was_sealed() {
    let mut world = question(false);
    assert!(world.press(page::Press::DontAdd));
    world.settle();
    assert!(world.remote_no);
    assert!(world.declined);
    assert!(world.approved.is_none());
}

#[test]
fn paired_existing_member_with_no_recipients_checks_but_does_not_sign() {
    let mut world = World::new(true, false);
    world.enter();
    world.settle();
    assert!(world.press(page::Press::Connect));
    world.settle();
    assert_eq!(world.check_only, 1);
    assert!(world.signs.is_empty());
    assert!(world.approved.is_none());
    assert!(world.left.is_none());
    assert!(world.gets_paired);
    assert!(world.record.is_none());
}

#[test]
fn forgetting_a_record_releases_the_proof_only_after_pairing_is_stored() {
    let mut world = question(false);
    press(&mut world);
    world.until(|work| matches!(work, Work::StorePairing(_)));
    assert!(world.record.is_some());
    assert_eq!(world.proof_drops, 0);
    world.settle();
    assert!(world.gets_paired);
    assert!(world.record.is_none());
    assert_eq!(world.proof_drops, 1);
}

#[test]
fn refusal_after_receipt_wipes_every_signature_before_decline_even_across_a_crash() {
    let mut world = question(true);
    world.change_at_approve = true;
    press(&mut world);
    world.until(world_is_approve);
    assert!(world.step());
    world.until(decision_write);
    let write = world.orders.pop_front().unwrap();
    assert!(matches!(
        world.execute(write),
        Some(Answer::Written(Written::Row(_)))
    ));
    assert!(!world.declined);
    assert!(world.row_json().unwrap()["ready"].is_null());
    assert!(world.row_json().unwrap()["decision"].is_null());
    let attempts = world.approved_count;
    world.restart();
    world.settle();
    assert_eq!(world.approved_count, attempts);
    assert!(world.declined);
}

fn world_is_approve(work: &Work) -> bool {
    matches!(work, Work::Approve { .. })
}

#[test]
fn network_refusal_after_an_unclear_try_does_not_spend_a_second_yes() {
    let mut world = question(false);
    press(&mut world);
    world.until(world_is_approve);
    let first = world.orders.pop_front().unwrap();
    let Work::Approve {
        body: first_body, ..
    } = first.work
    else {
        unreachable!()
    };
    world.answer(
        first.number,
        Answer::AddView(Err(CallError::Unknown(Unknown::NoAnswer))),
    );
    world.event(Event::Online);
    world.until(world_is_approve);
    let next = world.orders.pop_front().unwrap();
    let Work::Approve {
        body: next_body, ..
    } = next.work
    else {
        unreachable!()
    };
    assert_eq!(first_body, next_body);
    world.answer(
        next.number,
        Answer::AddView(Err(CallError::Refused(Refusal::NetworkDiffers, None))),
    );
    world.settle();
    assert_ne!(world.adder.page().title, page::Title::Add);
    assert_eq!(world.signs.len(), 1);
    assert!(world.declined);
    assert!(world.record.is_none());
}

#[test]
fn compare_failure_reloads_and_releases_nothing() {
    for disk in [Disk::Conflict, Disk::Lost] {
        let mut world = question(true);
        press(&mut world);
        world.until(decision_write);
        world.db = disk;
        world.settle();
        assert!(world.adder.is_over());
        assert!(world.m3.is_none());
        assert!(world.approved.is_none());
        assert!(!world.declined);
    }
}

#[test]
fn closing_before_a_take_returns_declines_the_request_once_it_is_known() {
    let mut world = World::new(false, false);
    world.enter();
    world.event(Event::Closed);
    world.settle();
    assert!(world.declined);
    assert!(world.runs.is_empty());
}

#[test]
fn signing_out_drops_all_work_without_a_service_request() {
    let mut world = question(true);
    press(&mut world);
    world.until(decision_write);
    let write = world.orders.pop_front().unwrap();
    let number = write.number;
    world.event(Event::AccountGone);
    world.answer(number, Answer::Written(Written::Row(1)));
    assert!(world.adder.is_over());
    assert!(world.orders.is_empty());
    assert!(!world.declined);
}

#[test]
fn debug_hides_the_code_name_signature_and_message() {
    let world = question(true);
    let signature = Bytes::new(b"synthetic signature material".to_vec());
    let message = Bytes::new(b"synthetic message bytes".to_vec());
    let page = format!("{:?}", world.adder.page());
    let code = format!("{:?}", Event::Typed(world.code.as_str().to_owned().into()));
    let checked = format!(
        "{:?}",
        Answer::Checked(Checked::Passed(Some(signature.clone())))
    );
    let sent = format!(
        "{:?}",
        Work::SendMessage {
            request: REQUEST.into(),
            body: message.clone()
        }
    );
    let clear_bytes = format!("{signature:?} {message:?}");
    assert_eq!(clear_bytes, "Bytes(redacted) Bytes(redacted)");
    let output = [page, code, checked, sent].join(" ");
    assert!(!output.contains(NAME));
    assert!(!output.contains(world.code.as_str()));
    assert!(!output.contains("synthetic signature material"));
    assert!(!output.contains("synthetic message bytes"));
}

#[test]
fn an_unreadable_record_is_deleted_then_declined_without_approval() {
    let mut world = World::new(false, false);
    world.record = Some(Record {
        phase: Phase::Approving as u32,
        revision: 1,
        content: Bytes::new(
            serde_json::to_vec(&serde_json::json!({"version": 99, "request": REQUEST})).unwrap(),
        ),
    });
    world.restart();
    assert!(matches!(
        world.orders.front().unwrap().work,
        Work::Write(Write {
            expected: Some(1),
            value: None
        })
    ));
    assert!(!world.declined);
    world.settle();
    assert!(world.record.is_none());
    assert!(world.declined);
    assert!(world.approved.is_none());
}

#[test]
fn decline_cannot_be_undone_by_a_valid_but_late_receipt() {
    let mut world = question(true);
    press(&mut world);
    world.until(|work| matches!(work, Work::ReadMessages { after: 3, .. }));
    let read = world.orders.pop_front().unwrap();
    let number = read.number;
    let positive = world.execute(read).unwrap();
    world.tick(60_001);
    world.settle();
    assert!(world.declined);
    world.answer(number, positive);
    world.settle();
    assert!(world.approved.is_none());
    assert!(world.left.is_none());
}

/// The phone can be paired already with a computer that is in the account but connected with no other one. It's neither one of the others nor
/// the one that the new one replaces, although it's the same machine: the exchange refuses an approval that says so.
#[test]
fn a_session_on_the_earlier_pairing_does_not_count_as_continue() {
    let mut world = World::new(true, true);
    let mut itself = binding(44, true);
    itself.computer.device_key = world.target.device_key.clone();
    itself.computer.machine_id = world.target.machine_id.clone();
    let old_pairing = itself.local_pairing;
    world.bindings.push(itself);
    world.event(Event::Paired(world.bindings.clone()));
    world.enter();
    world.settle();
    assert!(world.press(page::Press::Connect));
    world.until(|work| matches!(work, Work::StorePairing(_)));
    let connected = |local_pairing| Event::Connected {
        request: REQUEST.to_owned(),
        recipient: None,
        local_pairing,
    };
    let asks_continue = |world: &World| {
        world.adder.page().texts.iter().any(|text| {
            matches!(
                text,
                page::Text::PressContinue | page::Text::PressContinueOnly
            )
        })
    };
    assert!(asks_continue(&world));
    world.event(connected(old_pairing));
    assert!(asks_continue(&world));
    world.event(connected(old_pairing + 1));
    assert!(!asks_continue(&world));
}

#[test]
fn the_new_computer_is_never_one_of_the_others_or_replaced_by_itself() {
    let mut world = World::new(true, true);
    let mut itself = binding(44, true);
    itself.computer.device_key = world.target.device_key.clone();
    itself.computer.machine_id = world.target.machine_id.clone();
    world.bindings.push(itself);
    world.event(Event::Paired(world.bindings.clone()));
    world.enter();
    world.settle();
    let page = world.adder.page();
    assert_eq!(page.title, page::Title::Connect);
    let own = page::RowKey::Computer(world.target.device_key.clone());
    assert!(page.rows.iter().all(|row| row.key != own));
    assert!(world.press(page::Press::Connect));
    world.settle();
    let approval = world.approval.as_ref().unwrap();
    assert_eq!(approval.replaces, None);
    let others: Vec<_> = approval.computers.iter().map(|one| &one.name).collect();
    assert_eq!(others, ["Paired Computer 11", "Paired Computer 12"]);
}
