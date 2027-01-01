use super::{fakes::*, *};

pub(super) struct Random(pub(super) u64);

impl Random {
    pub(super) fn next(&mut self, max: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % max
    }
}

#[derive(Default)]
struct Counts {
    approvals: usize,
    declines: usize,
    writes: usize,
    crashes_before_write: usize,
    crashes_after_write: usize,
    crashes_after_order: usize,
    disk_full: usize,
    grew_far: usize,
    slept: usize,
    delayed: usize,
    duplicated: usize,
    lost: usize,
    late: usize,
}

#[test]
fn random_world_checks_all_invariants_after_each_step() {
    let runs = std::env::var("PHONE_ADD_WORLDS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(320);
    let mut counts = Counts::default();
    for seed in 1..=runs {
        run(seed, &mut counts);
    }
    let Counts {
        approvals,
        declines,
        writes,
        crashes_before_write,
        crashes_after_write,
        crashes_after_order,
        disk_full,
        grew_far,
        slept,
        delayed,
        duplicated,
        lost,
        late,
    } = counts;
    println!(
        "{runs} worlds: {approvals} approvals, {declines} declines, {writes} writes, {crashes_before_write} crashes before writes, {crashes_after_write} crashes after writes, {crashes_after_order} other crashes, {disk_full} full-disk writes, {grew_far} network changes, {slept} sleeps, {delayed} delayed answers, {duplicated} duplicates, {lost} losses, {late} late answers"
    );
    assert!(approvals > 0 && declines > 0 && writes > 0);
    assert!(
        crashes_before_write > 0
            && crashes_after_write > 0
            && crashes_after_order > 0
            && disk_full > 0
    );
    assert!(grew_far > 0 && slept > 0 && delayed > 0 && duplicated > 0 && lost > 0 && late > 0);
}

#[test]
fn random_closed_removals_never_turn_an_unsent_check_into_a_pairing() {
    for seed in 1..=64 {
        let mut random = Random(seed * 751);
        let mut world = World::new(false, false);
        world.network = Network::Other(page::Place::default());
        world.enter();
        world.settle();
        assert!(world.press(page::Press::AddAnyway));
        world.tick(500);
        assert!(world.press(page::Press::PressAgainToAdd));
        world.settle();
        world.tick(500);
        assert!(world.press(page::Press::Remove));

        for _ in 0..1 + random.next(9) {
            world.until(|work| matches!(work, Work::CancelChallenge { .. }));
            match random.next(4) {
                0 | 1 => {
                    let error = if random.next(2) == 0 {
                        CallError::NotSent(NotSent::Unavailable)
                    } else {
                        CallError::Unknown(Unknown::NoAnswer)
                    };
                    let number = world.orders.pop_front().unwrap().number;
                    world.answer(number, Answer::Challenge(Err(error)));
                }
                2 => {
                    let order = world.orders.pop_front().unwrap();
                    let number = order.number;
                    let answer = world.execute(order).unwrap();
                    world.event(Event::Closed);
                    world.answer(number, answer);
                    assert!(
                        !world
                            .orders
                            .iter()
                            .any(|order| matches!(order.work, Work::Sign { .. }))
                    );
                }
                _ => {
                    world.until(|work| {
                        matches!(
                            work,
                            Work::Sign {
                                prompt: SignFor::Cancel,
                                ..
                            }
                        )
                    });
                    let number = world.orders.pop_front().unwrap().number;
                    world.answer(number, Answer::Checked(Checked::Interrupted));
                }
            }
            assert!(!world.adder.is_over());
            assert!(!world.gets_paired && world.cancel.is_none());
            world.event(Event::Closed);
            world.tick(500);
            if world.adder.page().title == page::Title::Remove {
                assert!(world.press(page::Press::Remove));
            }
            world.event(Event::Online);
        }
        world.settle();
        assert!(world.out && !world.gets_paired);
    }
}

fn run(seed: usize, counts: &mut Counts) {
    let mut random = Random((seed as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let noisy = random.next(4) != 0;
    let only_connects = random.next(5) == 0;
    let mut world = World::new(only_connects, random.next(4) != 0);
    world.high_s = random.next(2) == 0;
    world.positive = !noisy || random.next(8) != 0;
    world.proof = random.next(3) != 0;
    world.change_at_approve = noisy && random.next(7) == 0;
    if noisy && random.next(8) == 0 {
        world.tamper = match random.next(4) {
            0 => Tamper::Name,
            1 => Tamper::Key,
            2 => Tamper::Id,
            _ => Tamper::Far,
        };
    }
    if random.next(3) == 0 {
        world.network = Network::Other(page::Place::default());
    }
    if noisy && random.next(15) == 0 {
        world.replace_peer();
    }
    if noisy && random.next(11) == 0 {
        // One honest attempt with incorrect input. There is no search for a working code.
        let mut wrong = world.code.as_str().to_owned();
        let last = wrong.pop().unwrap();
        wrong.push(if last == '0' { '1' } else { '0' });
        world.event(Event::Typed(wrong.into()));
    } else {
        world.enter();
    }
    let mut restarted = false;
    for turn in 0..110 {
        let what = if noisy { random.next(100) } else { 0 };
        if what < 64 {
            if let Some(order) = world.orders.pop_front() {
                let writing = matches!(order.work, Work::Write(_));
                let early_approved = noisy
                    && matches!(order.work, Work::ReadMessages { after: 3, .. })
                    && random.next(11) == 0;
                let number = order.number;
                if writing {
                    counts.writes += 1;
                    if noisy && random.next(9) == 0 && !restarted {
                        counts.crashes_before_write += 1;
                        world.restart();
                        restarted = true;
                        continue;
                    }
                    if noisy && random.next(13) == 0 {
                        world.db = Disk::Full;
                        counts.disk_full += 1;
                    }
                }
                if early_approved {
                    world.exchange_state = ExchangeState::Approved;
                }
                let answer = world.execute(order);
                world.exchange_state = ExchangeState::Taken;
                world.db = Disk::Good;
                if writing && noisy && random.next(8) == 0 && !restarted {
                    counts.crashes_after_write += 1;
                    world.restart();
                    restarted = true;
                } else if let Some(answer) = answer {
                    let deliver = if noisy { random.next(100) } else { 0 };
                    let duplicate = if noisy && deliver <= 80 && random.next(6) == 0 {
                        replay(&answer)
                    } else {
                        None
                    };
                    match deliver {
                        0..=80 => world.answer(number, answer),
                        81..=93 => {
                            world.replies.push((number, answer));
                            counts.delayed += 1;
                        }
                        _ => counts.lost += 1,
                    }
                    if let Some(duplicate) = duplicate {
                        world.answer(number, duplicate);
                        counts.duplicated += 1;
                    }
                }
            } else if !world.replies.is_empty() {
                let at = random.next(world.replies.len() as u64) as usize;
                let (number, answer) = world.replies.swap_remove(at);
                world.answer(number, answer);
            } else if !person(&mut world) {
                if world.adder.is_over() {
                    break;
                }
                world.tick(if noisy { 3_000 } else { 500 });
            }
        } else if what < 72 {
            if !person(&mut world) && random.next(5) == 0 {
                world.press(page::Press::Remove);
            }
        } else if what < 79 {
            let sleep = 500 + random.next(70_000);
            world.now.steady += sleep;
            world.now.wall = world.now.wall.saturating_sub(random.next(6000));
            if let Some((number, answer)) = world.replies.pop() {
                world.answer(number, answer);
                counts.late += 1;
            }
            world.event(Event::Woke);
            counts.slept += 1;
        } else if what < 85 {
            if random.next(2) == 0 && world.approval.is_none() {
                world.network = Network::Other(page::Place::default());
                world.event(Event::Network {
                    request: REQUEST.into(),
                    network: world.network.clone(),
                });
                counts.grew_far += 1;
            } else {
                if let Some(binding) = world.bindings.last_mut() {
                    binding.connected = !binding.connected
                }
                world.event(Event::Paired(world.bindings.clone()));
            }
        } else if what < 91 {
            world.event(Event::Online);
            if turn < 3 && random.next(2) == 0 {
                world.event(Event::Closed)
            }
        } else if what < 96 && turn > 6 && !restarted {
            if random.next(2) == 0 {
                world.now.boot += 1;
                world.now.steady = 0
            }
            world.restart();
            counts.crashes_after_order += 1;
            restarted = true;
        } else if !world.replies.is_empty() {
            let at = random.next(world.replies.len() as u64) as usize;
            let (number, answer) = world.replies.swap_remove(at);
            world.answer(number, answer);
        }
        world.invariants();
    }
    counts.approvals += usize::from(world.approved.is_some());
    counts.declines += usize::from(world.declined);
}

fn replay(answer: &Answer) -> Option<Answer> {
    match answer {
        Answer::RunStarted(result) => Some(Answer::RunStarted(*result)),
        Answer::Sent(result) => Some(Answer::Sent(*result)),
        Answer::Written(result) => Some(Answer::Written(*result)),
        Answer::Messages(Ok(messages)) => Some(Answer::Messages(Ok(Messages {
            request: messages.request.clone(),
            state: messages.state,
            expires_at_ms: messages.expires_at_ms,
            messages: messages.messages.clone(),
            network: messages.network.clone(),
        }))),
        Answer::Checked(Checked::Passed(bytes)) => {
            Some(Answer::Checked(Checked::Passed(bytes.clone())))
        }
        _ => None,
    }
}

fn person(world: &mut World) -> bool {
    let Some(button) = world.adder.page().main else {
        return false;
    };
    match button.press {
        page::Press::Add
        | page::Press::Connect
        | page::Press::AddAnyway
        | page::Press::ConnectAnyway => world.press(button.press),
        page::Press::PressAgainToAdd | page::Press::PressAgainToConnect => {
            world.tick(500);
            world.press(button.press)
        }
        _ => false,
    }
}
