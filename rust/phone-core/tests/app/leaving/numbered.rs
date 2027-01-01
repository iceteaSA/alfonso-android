use phone_core::{LeavePreparationFailure as Failed, View};

use super::*;

const CHANGED: Option<End> = Some(End::Refused(Refused::Changed));

#[test]
fn both_the_loss_read_and_the_preparation_are_needed_in_either_order() {
    for storage_first in [false, true] {
        let (mut world, _) = with_words();
        world.storage_hangs = !storage_first;
        world.entrance.leave_preparation = (!storage_first).then_some(Ok(true));
        world.leaves(OnLeaving::Ask);
        assert_eq!(world.step(), Some(LeavingStep::Checking));
        assert_eq!(world.prepared_reviews(), [1]);
        assert_eq!(world.leaving_input(Kind::RemovePhone(1)), CHANGED);
        assert!(world.confirmed_reviews().is_empty());
        if storage_first {
            world.report(Report::LeavePrepared(1, Ok(true)));
        } else {
            world.storage_hangs = false;
        }
        world.settle();
        assert_eq!(
            world.step(),
            Some(LeavingStep::Reviewed {
                review: 1,
                warned: true
            })
        );
        assert_eq!(world.leaving().unwrap().lost.drafts.len(), 1);
        world.leaves(OnLeaving::Yes);
        world.run(SECOND);
        assert_eq!(world.prepared_reviews(), [1]);
        assert!(world.confirmed_reviews().is_empty());
        assert!(world.screens.prompts.is_empty());
        assert_eq!(world.started_over, 0);
    }
}

#[test]
fn a_duplicate_during_the_loss_read_does_not_cancel_the_reviewed_press() {
    let (mut world, _) = with_words();
    world.leaves(OnLeaving::Ask);
    let review = world.review();
    world.storage_hangs = true;
    let press = world.command(Kind::RemovePhone(review));
    world.settle();
    assert!(!world.screens.ends.contains_key(&press));
    for kind in [
        Kind::RemovePhone(review),
        Kind::RemovePhone(0),
        Kind::Leave(OnLeaving::Anyway(review)),
    ] {
        assert_eq!(world.leaving_input(kind), CHANGED);
    }
    assert!(world.confirmed_reviews().is_empty());
    world.storage_hangs = false;
    world.settle();
    assert_eq!(world.screens.ends.get(&press), Some(&End::Done));
    assert_eq!(world.confirmed_reviews(), [review]);
    assert_eq!(world.step(), Some(LeavingStep::UnderWay));
    world.go_back();
    world.run(SECOND);
    assert_eq!(world.signed_out().unwrap().why, WhySignedOut::ByThePerson);
}

#[test]
fn background_and_keep_revoke_reads_before_handoff() {
    for background in [false, true] {
        for (initial_read_only, press_review) in [(true, false), (false, false), (false, true)] {
            let (mut world, _) = with_words();
            world.entrance.leave_preparation = None;
            world.storage_hangs = initial_read_only;
            world.leaves(OnLeaving::Ask);
            let old = world.prepared_reviews()[0];
            let press = if initial_read_only {
                assert_eq!(world.step(), Some(LeavingStep::Checking));
                None
            } else {
                world.report(Report::LeavePrepared(old, Ok(false)));
                world.settle();
                assert_eq!(world.review(), old);
                if press_review {
                    world.storage_hangs = true;
                    let id = world.command(Kind::RemovePhone(old));
                    world.settle();
                    Some(id)
                } else {
                    None
                }
            };
            if background {
                world.go_back();
                world.settle();
                assert_eq!(world.step(), Some(LeavingStep::Checking));
                world.go_front();
                world.settle();
            } else {
                world.leaves(OnLeaving::Keep);
                assert_eq!(world.step(), None);
                world.leaves(OnLeaving::Ask);
            }
            assert!(world.has_ordered(&Order::ForgetLeave(old)));
            if let Some(id) = press {
                assert_eq!(world.screens.ends.get(&id).cloned(), CHANGED);
            }
            let prepared = world.prepared_reviews();
            assert_eq!(prepared.len(), 2);
            let new = prepared[1];
            assert!(new > old);
            world.report(Report::LeavePrepared(old, Ok(false)));
            world.storage_hangs = false;
            world.settle();
            assert_eq!(world.step(), Some(LeavingStep::Checking));
            assert_eq!(world.leaving_input(Kind::RemovePhone(old)), CHANGED);
            world.report(Report::LeavePrepared(new, Ok(true)));
            world.settle();
            assert_eq!(
                world.step(),
                Some(LeavingStep::Reviewed {
                    review: new,
                    warned: true
                })
            );
            assert!(world.confirmed_reviews().is_empty());
            world.remove_phone();
            assert_eq!(world.confirmed_reviews(), [new]);
        }
    }
}

#[test]
fn a_failed_final_read_closes_the_sheet_and_spends_the_review() {
    let (mut world, _) = with_words();
    world.leaves(OnLeaving::Ask);
    let old = world.review();
    world.core().storage_fails(Some(Error::Full));
    assert_eq!(
        world.remove_phone(),
        Some(End::Refused(Refused::StorageFull))
    );
    assert_eq!(world.step(), None);
    assert!(world.has_ordered(&Order::ForgetLeave(old)));
    assert_eq!(world.leaving_input(Kind::RemovePhone(old)), CHANGED);
    world.core().storage_fails(None);
    world.leaves(OnLeaving::Ask);
    assert!(world.review() > old);
    assert_eq!(world.leaving_input(Kind::RemovePhone(old)), CHANGED);
    assert!(world.confirmed_reviews().is_empty());
}

#[test]
fn exhausted_numbers_never_reach_the_driver_or_offer_local_sign_out() {
    let (mut world, _) = with_words();
    world.core().exhaust_leaving_numbers();
    world.leaves(OnLeaving::Ask);
    assert_eq!(world.step(), Some(LeavingStep::NotConfirmed));
    assert_eq!(world.leaving().unwrap().anyway, None);
    world.leaves(OnLeaving::Yes);
    for number in [0, u64::MAX] {
        assert_eq!(
            world.leaving_input(Kind::Leave(OnLeaving::Anyway(number))),
            CHANGED
        );
        assert_eq!(world.leaving_input(Kind::RemovePhone(number)), CHANGED);
    }
    assert!(world.prepared_reviews().is_empty());
    assert!(world.confirmed_reviews().is_empty());
}

#[test]
fn a_local_offer_is_for_the_displayed_losses_and_can_only_be_used_once() {
    for failed in [Failed::NotConfirmed, Failed::Refused("not_allowed".into())] {
        let (mut world, _) = with_words();
        world.storage_hangs = true;
        world.entrance.leave_preparation = Some(Err(failed));
        world.leaves(OnLeaving::Ask);
        assert_eq!(world.step(), Some(LeavingStep::Checking));
        assert_eq!(world.leaving().unwrap().anyway, None);
        world.storage_hangs = false;
        world.settle();
        let first = world.anyway();
        assert!(first > world.prepared_reviews()[0]);
        world.show(View::App);
        world.settle();
        assert_eq!(world.anyway(), first);

        assert_eq!(world.posts(0, "another unsent post"), Some(End::Done));
        assert_eq!(
            world.leaving_input(Kind::Leave(OnLeaving::Anyway(first))),
            CHANGED
        );
        let grown = world.anyway();
        assert!(grown > first);
        assert_eq!(world.leaving().unwrap().lost.posts.len(), 2);

        // The existing draft is replaced, so the count stays the same but the reviewed losses don't.
        let field = Field::Fonso(first_fonso(&world).as_str().into());
        assert_eq!(world.drafts(0, field, "replacement draft"), Some(End::Done));
        let old_step = world.step();
        assert_eq!(
            world.leaving_input(Kind::Leave(OnLeaving::Anyway(grown))),
            CHANGED
        );
        assert_eq!(world.step(), old_step);
        assert_eq!(world.leaving().unwrap().lost.drafts.len(), 1);
        let changed = world.anyway();
        assert!(changed > grown);
        world.core().storage_fails(Some(Error::Full));
        assert_eq!(
            world.leaving_input(Kind::Leave(OnLeaving::Anyway(changed))),
            Some(End::Refused(Refused::StorageFull))
        );
        world.core().storage_fails(None);
        let recovered = world.anyway();
        assert!(recovered > changed);
        for kind in [
            Kind::Leave(OnLeaving::Anyway(first)),
            Kind::Leave(OnLeaving::Anyway(grown)),
            Kind::Leave(OnLeaving::Anyway(changed)),
            Kind::RemovePhone(recovered),
        ] {
            assert_eq!(world.leaving_input(kind), CHANGED);
        }
        world.storage_hangs = true;
        let press = world.command(Kind::Leave(OnLeaving::Anyway(recovered)));
        world.settle();
        assert_eq!(world.leaving().unwrap().anyway, None);
        assert_eq!(
            world.leaving_input(Kind::Leave(OnLeaving::Anyway(recovered))),
            CHANGED
        );
        assert!(!world.screens.ends.contains_key(&press));
        assert_eq!(world.started_over, 0);
        world.storage_hangs = false;
        world.run(SECOND);
        assert_eq!(world.screens.ends.get(&press), Some(&End::Done));
        assert_eq!(world.started_over, 1);
        assert_eq!(world.signed_out().unwrap().why, WhySignedOut::StillListed);
        assert_eq!(world.prepared_reviews().len(), 1);
        assert!(world.confirmed_reviews().is_empty());
    }
}

#[test]
fn local_press_and_offer_expire_across_keep_and_background() {
    for (background, replace) in [(false, false), (false, true), (true, false)] {
        let (mut world, _) = with_words();
        world.entrance.leave_preparation = Some(Err(Failed::NotConfirmed));
        world.leaves(OnLeaving::Ask);
        let old = world.anyway();
        world.storage_hangs = true;
        let id = world.command(Kind::Leave(OnLeaving::Anyway(old)));
        world.settle();
        if background {
            world.go_back();
            world.settle();
            world.go_front();
            world.settle();
            assert_eq!(world.step(), Some(LeavingStep::NotConfirmed));
        } else {
            if replace {
                world.unpairs(0, OnLeaving::Ask);
            } else {
                world.leaves(OnLeaving::Keep);
                assert_eq!(world.step(), None);
            }
            world.leaves(OnLeaving::Ask);
        }
        assert_eq!(world.screens.ends.get(&id).cloned(), CHANGED);
        assert_eq!(world.leaving().unwrap().anyway, None);
        world.storage_hangs = false;
        world.settle();
        assert!(world.anyway() > old);
        assert_eq!(
            world.leaving_input(Kind::Leave(OnLeaving::Anyway(old))),
            CHANGED
        );
        assert_eq!(world.started_over, 0);
        assert_eq!(
            world.prepared_reviews().len(),
            if background { 1 } else { 2 }
        );
        assert!(world.confirmed_reviews().is_empty());
    }
}

#[test]
fn failed_initial_and_return_loss_reads_close_the_sheet() {
    for returning in [false, true] {
        let (mut world, _) = with_words();
        if returning {
            world.entrance.leave_preparation = Some(Err(Failed::NotConfirmed));
            world.leaves(OnLeaving::Ask);
            assert_ne!(world.anyway(), 0);
            world.go_back();
            world.settle();
        }
        world.core().storage_fails(Some(Error::Full));
        if returning {
            world.go_front();
            world.settle();
        } else {
            world.leaves(OnLeaving::Ask);
        }
        assert_eq!(world.step(), None);
        assert!(world.confirmed_reviews().is_empty());
        assert!(world.screens.app.as_ref().unwrap().storage_full);
    }
}

#[test]
fn a_lost_answer_stays_uncertain_through_failed_retries_and_returning_to_the_front() {
    let (mut world, _) = with_words();
    world.entrance.leaves = Leaving::NotConfirmed;
    world.leaves(OnLeaving::Ask);
    world.remove_phone();
    world.go_back();
    world.run(SECOND);
    assert_eq!(world.step(), Some(LeavingStep::NotConfirmed));
    assert_eq!(world.leaving().unwrap().anyway, None);
    world.go_front();
    world.settle();
    assert_eq!(world.prepared_reviews().len(), 1);
    assert_ne!(world.anyway(), 0);
    for (i, end) in [
        Leaving::Stale,
        Leaving::Cancelled,
        Leaving::Refused("no".into()),
    ]
    .into_iter()
    .enumerate()
    {
        let offer = world.anyway();
        world.entrance.leaves = end;
        world.leaves(OnLeaving::Yes);
        assert_eq!(
            world.leaving_input(Kind::Leave(OnLeaving::Anyway(offer))),
            CHANGED
        );
        world.remove_phone();
        world.run(SECOND);
        assert_eq!(world.step(), Some(LeavingStep::NotConfirmed));
        assert_eq!(world.prepared_reviews().len(), i + 2);
    }
    world.entrance.leave_preparation = Some(Err(Failed::Refused("no".into())));
    world.leaves(OnLeaving::Yes);
    assert_eq!(world.step(), Some(LeavingStep::NotConfirmed));
    world.leaves(OnLeaving::Keep);
    world.entrance.leave_preparation = None;
    world.leaves(OnLeaving::Ask);
    world.go_back();
    world.settle();
    let prepared = world.prepared_reviews();
    world.go_front();
    world.settle();
    assert_eq!(world.prepared_reviews(), prepared);
    assert_eq!(world.step(), Some(LeavingStep::NotConfirmed));
    world.report(Report::AccountEnded(AccountEnd::DeviceRemoved));
    world.run(SECOND);
    assert_eq!(world.signed_out().unwrap().why, WhySignedOut::ByThePerson);
}

#[test]
fn account_reports_still_count_even_if_the_preparation_was_abandoned() {
    for keep in [false, true] {
        let (mut world, _) = with_words();
        world.entrance.leave_preparation = None;
        world.leaves(OnLeaving::Ask);
        if keep {
            world.leaves(OnLeaving::Keep);
        }
        let trouble = AccountTrouble::NoCommonVersion(Older::ThisApp);
        world.report(Report::AccountTrouble(Some(trouble)));
        world.settle();
        assert_eq!(
            world.screens.app.as_ref().unwrap().account_trouble,
            Some(trouble)
        );
        world.report(Report::AccountEnded(AccountEnd::AccountDeleted));
        world.run(SECOND);
        assert_eq!(
            world.signed_out().unwrap().why,
            WhySignedOut::AccountDeleted
        );
        assert!(world.confirmed_reviews().is_empty());
    }
}

#[test]
fn a_spent_confirmation_cannot_touch_the_next_reviews_prompt() {
    let (mut world, _) = with_words();
    world.entrance.leaves = Leaving::Stale;
    let old = world.leaves_with_a_signature();
    let old_question = world.screens.prompts[0].0;
    world.entrance.leave_preparation = None;
    world.run(SECOND);
    assert_eq!(world.step(), Some(LeavingStep::Checking));
    assert!(world.screens.prompts.is_empty());
    assert_eq!(world.confirmed_reviews(), [old]);
    let new = world.prepared_reviews()[1];
    assert!(new > old);
    world.report(Report::LeavePrepared(new, Ok(true)));
    world.settle();
    assert_eq!(
        world.step(),
        Some(LeavingStep::Reviewed {
            review: new,
            warned: true
        })
    );
    assert_eq!(world.leaving_input(Kind::RemovePhone(old)), CHANGED);

    world.entrance.leaves = Leaving::Gone;
    assert_eq!(world.remove_phone(), Some(End::Done));
    world.report(Report::LeavingToSign(
        new,
        Private(b"current message".to_vec()),
    ));
    world.settle();
    let current = world.screens.prompts.clone();
    assert_eq!(current.len(), 1);
    assert_ne!(current[0].0, old_question);
    world.report(Report::Left(old, Leaving::Gone));
    world.report(Report::LeavingToSign(
        old,
        Private(b"spent message".to_vec()),
    ));
    assert_eq!(
        world.leaving_input(Kind::Answer(old_question, Answer::Signed(vec![1]))),
        Some(End::Refused(Refused::TooLate))
    );
    assert_eq!(world.screens.prompts, current);
    assert!(world.has_ordered(&signed(old, Err(SignerError::Failed))));
    assert!(!world.has_ordered(&signed(new, Ok(vec![1]))));
    world.signs(Answer::Signed(vec![2]));
    assert!(world.has_ordered(&signed(new, Ok(vec![2]))));
    world.run(SECOND);
    assert_eq!(world.signed_out().unwrap().why, WhySignedOut::ByThePerson);
}

#[test]
fn a_failed_automatic_refresh_waits_and_is_not_evidence_of_own_removal() {
    let (mut world, _) = with_words();
    world.entrance.leaves = Leaving::Cancelled;
    world.leaves(OnLeaving::Ask);
    world.remove_phone();
    world.entrance.leave_preparation = Some(Err(Failed::NotConfirmed));
    world.run(SECOND);
    assert_eq!(world.step(), Some(LeavingStep::NotConfirmed));
    assert_eq!(world.prepared_reviews().len(), 2);
    assert_eq!(world.confirmed_reviews().len(), 1);
    world.run(SECOND);
    assert_eq!(world.prepared_reviews().len(), 2);
    world.report(Report::AccountEnded(AccountEnd::DeviceRemoved));
    world.run(SECOND);
    assert_eq!(world.signed_out().unwrap().why, WhySignedOut::DeviceRemoved);
}

#[test]
fn a_replayed_command_only_asks_even_if_its_number_matches_a_current_offer() {
    for local in [false, true] {
        let (mut world, _) = with_words();
        if local {
            world.entrance.leave_preparation = Some(Err(Failed::NotConfirmed));
        }
        world.leaves(OnLeaving::Ask);
        let (old, kind) = if local {
            let old = world.anyway();
            (old, Kind::Leave(OnLeaving::Anyway(old)))
        } else {
            let old = world.review();
            (old, Kind::RemovePhone(old))
        };
        world.end_core();
        world.open();
        world.run(SECOND);
        world.leaves(OnLeaving::Ask);
        assert_eq!(
            if local {
                world.anyway()
            } else {
                world.review()
            },
            old
        );
        let replay = Command {
            again: true,
            ..world.screens.new_command(kind)
        };
        world.give(replay);
        world.settle();
        let new = if local {
            world.anyway()
        } else {
            world.review()
        };
        assert!(new > old);
        assert_eq!(world.started_over, 0);
        assert!(world.confirmed_reviews().is_empty());
    }
}

#[test]
fn a_new_join_ends_the_memory_of_an_uncertain_removal() {
    let (mut world, _) = with_words();
    world.entrance.leaves = Leaving::NotConfirmed;
    world.leaves(OnLeaving::Ask);
    world.remove_phone();
    world.run(SECOND);
    assert_eq!(world.step(), Some(LeavingStep::NotConfirmed));
    world.leaves(OnLeaving::Keep);

    world.join(Membership::default());
    world.run(SECOND);
    world.joins();
    assert!(
        world
            .entrance
            .orders
            .iter()
            .any(|order| matches!(order, Order::Joining(Action::Join { .. })))
    );
    assert_eq!(world.started_over, 0);
    world.report(Report::AccountEnded(AccountEnd::DeviceRemoved));
    world.run(SECOND);
    assert_eq!(world.signed_out().unwrap().why, WhySignedOut::DeviceRemoved);
}
