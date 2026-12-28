//! Everything at once: a world of services, a library, Android and a person, all of them unreliable, with a clock.
//!
//! The world does what the machine asks for, late, twice, wrongly or never. After every single event the rules of
//! [`World::check`] are looked at. In the end the world is well, and the person gets to where they want to be.

use std::collections::BTreeSet;

use phone_join::{
    Account, Action, Again, AndroidAnswer, Ask, CodeRead, ConfirmEnd, ConfirmPhase,
    ConfirmProgress, ConfirmResult, Event, JoinFailure, JoinId, LeftOut, Looked, Millis, Offer,
    OfferId, OfferSheet, OfferState, OfferStep, Page, PairedAlready, PairingId, PairingResult,
    Pending, Phase, Progress, Proof, RandomBytes, Refusal, Request, Route, Secret, SignInWith,
    Stopping, Trouble, Unfinished, Way, WhyNotPaired,
};
use phone_merge::ComputerKey;

use crate::confirming::{CODE, compare};

use crate::support::{
    APPLE, BROWSER_CODE, CONTEXT, DIGEST, FOREIGN, GITHUB, HANDLE, HOUR, ID_TOKEN, MAILED, MINUTE,
    NONCE, PASSKEY, Phone, QR, Random, SECOND, answer, apple, cases, complete, email, github,
    mail_sent, pending, return_address, token, words,
};

const HAS_ACCOUNT: &str = r#"{"error":"address_has_account","methods":["github"]}"#;

/// What the account service knows about this phone.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Member {
    No,
    Asks,
    /// Approved, but the phone doesn't know it yet.
    Approved,
    Declined,
}

/// A call of the library that the machine still waits for.
#[derive(Debug)]
struct Call {
    number: JoinId,
    since: Millis,
}

/// How a pairing stands in the library.
#[derive(Debug, PartialEq)]
struct Pairs {
    number: PairingId,
    /// The library has asked whether the computer accepted the words.
    has_asked: bool,
}

/// How the comparing of a code stands in the library.
#[derive(Debug)]
struct Compares {
    number: PairingId,
    /// The code that it has asked about.
    asked: Option<String>,
}

struct World {
    phone: Phone,
    random: Random,
    /// What is on its way to the phone, with the moment at which it arrives.
    coming: Vec<(Millis, Event)>,
    /// What has arrived with a number, to come once more.
    past: Vec<Event>,
    member: Member,
    /// What the library holds on this phone.
    has_joined: bool,
    /// The person has stopped waiting for this request.
    has_stopped: bool,
    call: Option<Call>,
    pairs: Option<Pairs>,
    compares: Option<Compares>,
    /// The person's word for this one has reached the library, and the phone hasn't heard what came of it.
    unanswered: Option<PairingId>,
    /// The library pairs with several computers.
    offer: Option<OfferId>,
    offers: u64,
    /// The library has a receipt for the computer.
    has_receipt: bool,
    /// The computers that are saved.
    computers: usize,
    list_there: bool,
    is_front: bool,
    /// Everything works.
    is_well: bool,
    /// The person wants a second account with the attempt that is open.
    wants_a_second: bool,
    /// That has reached the service.
    had_a_second: bool,
    log: Vec<String>,
}

impl World {
    fn new(case: u64) -> Self {
        Self {
            phone: Phone::new(),
            random: Random::new(case),
            coming: Vec::new(),
            past: Vec::new(),
            member: Member::No,
            has_joined: false,
            has_stopped: false,
            call: None,
            pairs: None,
            compares: None,
            unanswered: None,
            offer: None,
            offers: 0,
            has_receipt: false,
            computers: 0,
            list_there: false,
            is_front: true,
            is_well: false,
            wants_a_second: false,
            had_a_second: false,
            log: Vec::new(),
        }
    }

    fn page(&self) -> Page {
        self.phone.page()
    }

    fn now(&self) -> Millis {
        self.phone.now.steady
    }

    /// Something happens on the phone now.
    fn happens(&mut self, event: Event) {
        let before = self.page();
        let sheet = self.phone.joining.offer();
        let runs = matches!(&sheet, Some(sheet) if sheet.step == OfferStep::Pairs);
        self.log
            .push(format!("{} {before:?}\n    {event:?}", self.now()));
        self.is_told(&event);
        if event == Event::StopWaiting && matches!(before, Page::WaitingForApproval { .. }) {
            self.has_stopped = true;
        }
        let has_account = matches!(
            &before,
            Page::SignIn {
                trouble: Some(Trouble::AddressHasAccount(_)),
                ..
            }
        );
        match event {
            Event::SignIn(_) => self.wants_a_second = false,
            Event::SecondAccount(_) if has_account => self.wants_a_second = true,
            _ => {}
        }
        let actions = self.phone.does(event.clone());
        for action in &actions {
            if let Action::Send(request) = action
                && matches!(request.route, Route::Verify | Route::GoogleComplete)
            {
                let says_so = request.body.expose().contains("second_account");
                assert_eq!(says_so, self.wants_a_second, "{}", self.story());
                self.had_a_second |= says_so;
            }
        }
        let is_at_rest = |page| {
            matches!(
                page,
                Page::SignIn {
                    under_way: None,
                    ..
                }
            )
        };
        if is_at_rest(self.page()) {
            self.wants_a_second = false;
        }
        if let (Page::WaitingForApproval { .. }, Page::NoComputer { after_all }) =
            (&before, self.page())
        {
            // A phone that was let in against the person's wish never keeps that to itself.
            assert_eq!(after_all, self.has_stopped, "{}", self.story());
        }
        if let Page::SignIn { .. } = self.page() {
            self.has_stopped = false;
        }
        self.check(&before, &event, &actions);
        self.check_offers(sheet.as_ref(), &event, &actions);
        // Nothing takes the sheet away while its computers are being paired.
        let ends = matches!(
            event,
            Event::OfferEnded(..) | Event::SignedOut(_) | Event::Tick
        );
        if runs && !ends && self.is_front {
            assert!(self.phone.joining.offer().is_some(), "{}", self.story());
        }
        for action in actions {
            self.log.push(format!("    -> {action:?}"));
            self.act(action);
        }
    }

    /// The library has told this, so for it the matter is closed.
    fn is_told(&mut self, event: &Event) {
        let is_newest = |number| self.call.as_ref().is_some_and(|call| call.number == number);
        match event {
            Event::Joined(number) if is_newest(*number) => {
                self.has_joined = true;
                self.call = None;
            }
            Event::Pending(number, _) | Event::NotJoined(number, _) | Event::Withdrawn(number)
                if is_newest(*number) =>
            {
                self.call = None;
            }
            Event::ListThere => self.list_there = true,
            Event::ConfirmingEnded(number, _) if self.unanswered == Some(*number) => {
                self.unanswered = None;
            }
            // The computer itself has said it now.
            Event::LookedAgain(..) => self.unanswered = None,
            _ => {}
        }
    }

    /// The yes to an offer names exactly what stood on the sheet, and is given once.
    fn check_offers(&self, before: Option<&OfferSheet>, event: &Event, actions: &[Action]) {
        for action in actions {
            let Action::AnswerOffer(offer, answered) = action else {
                continue;
            };
            if answered.is_empty() {
                continue;
            }
            let sheet = before.expect("somebody sees it");
            let shown = sheet.computers.iter().map(|row| &row.computer);
            assert!(shown.eq(answered), "{}", self.story());
            assert_eq!((sheet.id, sheet.step), (*offer, OfferStep::Asks));
            assert!(matches!(event, Event::AcceptOffer { .. }));
            assert!(self.is_front && self.compares.is_none(), "{}", self.story());
        }
        if let Some(sheet) = self.phone.joining.offer() {
            let page = self.page();
            assert!(
                self.is_front && matches!(page, Page::Done | Page::NoComputer { .. }),
                "a sheet over {page:?}\n{}",
                self.story()
            );
            let waits = matches!(sheet.step, OfferStep::Asks | OfferStep::Pairs);
            assert!(!waits || self.phone.joining.wake_at().is_some());
        }
    }

    /// The rules that hold at every moment.
    fn check(&self, before: &Page, event: &Event, actions: &[Action]) {
        let story = || self.log[self.log.len().saturating_sub(40)..].join("\n");
        let page = self.page();

        // A request alone doesn't put a device in the account that can be removed.
        let can_leave = match &page {
            Page::WaitingForApproval { stopping, .. } => *stopping == Stopping::AlreadyIn,
            Page::SignIn { .. } | Page::EmailCode { .. } | Page::Joining { .. } => false,
            _ => true,
        };
        assert_eq!(self.phone.joining.can_leave(), can_leave, "{}", story());

        // Nothing waits without a moment at which it ends, except for the person and for another device.
        let is_for_a_person = match &page {
            Page::SignIn { under_way, .. } => under_way.is_none(),
            Page::Pairing { phase, .. } => *phase == Phase::DidItAccept,
            Page::WaitingForApproval { stopping, .. } => {
                *stopping != Stopping::UnderWay && !self.is_front
            }
            Page::NoComputer { .. }
            | Page::Paired { .. }
            | Page::PairingEnded { .. }
            | Page::Done => true,
            Page::ConfirmingEnded { is_checking, .. } => !is_checking,
            Page::Confirming { .. } | Page::EmailCode { .. } | Page::Joining { .. } => false,
        };
        assert!(
            is_for_a_person || self.phone.joining.wake_at().is_some(),
            "it waits for ever at {page:?}\n{}",
            story()
        );

        // The person's yes, on the page that asks for it, and nothing else.
        for action in actions {
            if let (Action::AnswerPairing(number, true), Event::Compared { code, same }) =
                (action, event)
            {
                let is_shown = matches!(
                    before,
                    Page::Confirming { phase: ConfirmPhase::Compare { code: shown, .. }, .. }
                        if shown == code
                );
                let has_asked = self.compares.as_ref().is_some_and(|compares| {
                    compares.number == *number && compares.asked.as_ref() == Some(code)
                });
                assert!(*same && is_shown && has_asked, "{}", story());
            } else if let Action::AnswerPairing(number, true) = action {
                assert_eq!(*event, Event::Accepted(true), "{}", story());
                let is_the_question = matches!(
                    before,
                    Page::Pairing {
                        phase: Phase::DidItAccept,
                        ..
                    }
                );
                let pairs = self.pairs.as_ref();
                let has_asked =
                    pairs.is_some_and(|pairs| pairs.number == *number && pairs.has_asked);
                assert!(is_the_question && has_asked, "{}", story());
            }
            // A mail is sent only when the person wants one.
            if let Action::Send(request) = action
                && request.route == Route::EmailStart
            {
                let is_wanted = matches!(
                    event,
                    Event::SignIn(_) | Event::SendAgain | Event::SecondAccount(_)
                );
                assert!(is_wanted, "a mail nobody asked for\n{}", story());
            }
            // The library makes one call at a time, unless one has hung for a minute.
            if let Action::Join { .. } | Action::AskAgain { .. } | Action::Withdraw(_) = action
                && let Some(call) = &self.call
            {
                assert!(self.now() - call.since >= MINUTE, "two calls\n{}", story());
            }
        }

        // No page says more than is true.
        match &page {
            // The library hasn't said what came of the person's word, so nothing here may.
            Page::ConfirmingEnded { why, .. } if self.unanswered.is_some() => {
                let is_open = matches!(why, ConfirmEnd::Stopped | ConfirmEnd::NoAnswer);
                assert!(is_open, "{}", story());
            }
            Page::NoComputer { .. }
            | Page::Pairing { .. }
            | Page::PairingEnded { .. }
            | Page::Confirming { .. }
            | Page::ConfirmingEnded { .. } => {
                assert!(self.has_joined, "{}", story());
            }
            Page::Done | Page::Paired { .. } => {
                assert!(self.has_joined && self.computers > 0, "{}", story());
            }
            _ => {}
        }

        // The finished sign-in is never written down.
        if let Some(record) = &self.phone.stored {
            let text = String::from_utf8_lossy(record.bytes());
            assert!(
                !text.contains(&token()) && !text.contains(CONTEXT),
                "{text}"
            );
        }
    }

    /// Something will arrive, if the way isn't broken.
    fn comes(&mut self, event: Event) {
        self.comes_after(0, event);
    }

    fn comes_after(&mut self, delay: Millis, event: Event) {
        let delay = delay + self.delay();
        self.coming.push((self.now() + delay, event));
    }

    fn delay(&mut self) -> Millis {
        if self.is_well {
            return 50;
        }
        match self.random.below(10) {
            0..6 => self.random.between(0, SECOND),
            6..9 => self.random.between(0, 40 * SECOND),
            _ => self.random.between(0, 5 * MINUTE),
        }
    }

    /// Whether something goes wrong now.
    fn fails(&mut self, once_in: usize) -> bool {
        !self.is_well && self.random.once_in(once_in)
    }

    /// The world does what the machine wants.
    fn act(&mut self, action: Action) {
        match action {
            Action::Keep(_) | Action::Forget | Action::NoteUsed(_) => {}
            Action::Send(request) => self.serve(&request),
            Action::Ask(ask, what) => {
                let answer = match what {
                    Ask::Passkey { .. } => AndroidAnswer::Passkey(Secret::new(PASSKEY)),
                    Ask::Google { .. } => AndroidAnswer::Google(Secret::new(ID_TOKEN)),
                    Ask::OpenBrowser { .. } => {
                        let query = match self.random.below(if self.is_well { 1 } else { 5 }) {
                            0 | 1 => format!("login_handle={HANDLE}&code={BROWSER_CODE}"),
                            2 => format!("login_handle={FOREIGN}&code={BROWSER_CODE}"),
                            3 => format!("login_handle={HANDLE}&error=refused"),
                            _ => return,
                        };
                        return self.comes(Event::Returned(return_address(&query)));
                    }
                };
                let answer = match self.random.below(8) {
                    0 if !self.is_well => AndroidAnswer::Cancelled,
                    1 if !self.is_well => AndroidAnswer::NotAvailable,
                    2 if !self.is_well => return,
                    _ => answer,
                };
                self.comes(Event::Android(ask, answer));
            }
            Action::Join { join, .. } => {
                self.call(join, |world, join| match (world.member, world.fails(20)) {
                    (_, true) => world.gives_up(join, JoinFailure::SignInLost),
                    (Member::Approved, _) => Event::Joined(join),
                    _ if world.random.once_in(2) => {
                        world.member = Member::Approved;
                        Event::Joined(join)
                    }
                    _ => {
                        world.member = Member::Asks;
                        Event::Pending(join, world.waits())
                    }
                })
            }
            Action::AskAgain { join, .. } => {
                self.call(join, |world, join| match (world.member, world.fails(20)) {
                    (Member::No, _) => {
                        let gone = JoinFailure::Refused(Refusal::RequestNotFound);
                        Event::NotJoined(join, gone)
                    }
                    (_, true) => world.gives_up(join, JoinFailure::SignInLost),
                    (Member::Approved, _) => Event::Joined(join),
                    (Member::Asks, _) => Event::Pending(join, world.waits()),
                    (Member::Declined, _) => {
                        world.gives_up(join, JoinFailure::Refused(Refusal::Declined))
                    }
                })
            }
            Action::Withdraw(join) => self.call(join, |world, join| {
                match (world.member, world.fails(4)) {
                    // The library finishes the joining, if it can.
                    (Member::Approved, true) if world.random.once_in(2) => {
                        Event::Pending(join, world.waits())
                    }
                    (Member::Approved, true) => Event::NotJoined(join, JoinFailure::AlreadyIn),
                    (Member::Approved, false) => Event::Joined(join),
                    (Member::Asks, true) => {
                        world.gives_up(join, JoinFailure::Refused(Refusal::Unconfirmed))
                    }
                    (Member::Asks | Member::Declined, _) => {
                        world.member = Member::No;
                        Event::Withdrawn(join)
                    }
                    (Member::No, _) => Event::NotJoined(join, JoinFailure::Broken),
                }
            }),
            Action::LookAt(look, code) => {
                assert_eq!(code.expose(), QR);
                let paired = match (self.computers, self.random.below(4)) {
                    (0, _) | (_, 0 | 1) => PairedAlready::No,
                    (_, 2) => PairedAlready::SameComputer,
                    _ => PairedAlready::SameName("home-pc".to_owned()),
                };
                let read = match self.random.below(8) {
                    0 if !self.is_well => CodeRead::NotAPairingCode,
                    1 if !self.is_well => CodeRead::Expired,
                    _ => CodeRead::Code {
                        digest: DIGEST,
                        used: false,
                        paired,
                    },
                };
                self.comes(Event::CodeRead(look, read));
            }
            Action::Pair { pairing, .. } => {
                self.nothing_else_runs();
                assert!(self.list_there);
                self.pairs = Some(Pairs {
                    number: pairing,
                    has_asked: false,
                });
                self.pair(pairing);
            }
            Action::Confirm { pairing, .. } => {
                self.nothing_else_runs();
                // The page is about this one from now on.
                self.unanswered = None;
                self.compares = Some(Compares {
                    number: pairing,
                    asked: None,
                });
                self.compare(pairing);
            }
            Action::LookAgain(number, _) => {
                let looked = match self.random.below(4) {
                    _ if !self.has_receipt => Looked::NothingLeft,
                    0 => Looked::NotKnown,
                    1 => Looked::NotAdded,
                    _ => Looked::Paired,
                };
                match looked {
                    Looked::Paired => self.has_one_more(),
                    Looked::NotAdded => self.receipt_is(false),
                    _ => {}
                }
                if !self.fails(6) {
                    self.comes(Event::LookedAgain(number, looked));
                }
            }
            Action::AnswerOffer(offer, computers) => self.pairs_several(offer, &computers),
            Action::DropOffer(offer) => {
                self.offer.take_if(|its| *its == offer);
                self.comes(Event::OfferEnded(offer, Vec::new()));
            }
            Action::KeepName(_) | Action::KeepAddress { .. } | Action::ListenForOffers(_) => {}
            Action::CancelPairing(number) if self.compares_with(number) => {
                let result = match (self.unanswered, self.random.once_in(4)) {
                    (None, _) => ConfirmResult::Cancelled,
                    (Some(_), true) => ConfirmResult::Paired,
                    (Some(_), false) => ConfirmResult::NoAnswer,
                };
                self.comparing_ends(number, result);
            }
            Action::AnswerPairing(number, yes) if self.compares_with(number) => {
                if !yes {
                    return self.comparing_ends(number, ConfirmResult::Declined);
                }
                self.unanswered = Some(number);
                self.receipt_is(true);
                if self.fails(4) {
                    // It hangs, and only a cancellation ends it.
                    return;
                }
                let bad = [ConfirmResult::NoAnswer, ConfirmResult::Refused];
                let result = if self.fails(3) {
                    self.random.one_of(&bad)
                } else {
                    ConfirmResult::Paired
                };
                self.comparing_ends(number, result);
            }
            Action::CancelPairing(number) => self.pairing_is_over(number),
            Action::AnswerPairing(number, yes) => {
                if yes && !self.fails(6) {
                    self.computers += 1;
                    self.comes(Event::PairingEnded(number, PairingResult::Paired));
                    self.speaks_of_the_proof(number);
                } else if yes {
                    self.comes(Event::PairingEnded(number, PairingResult::Failed));
                } else {
                    self.comes(Event::PairingEnded(number, PairingResult::NotConfirmed));
                }
                self.pairing_is_over(number);
            }
            Action::ConnectAnew(number) => self.speaks_of_the_proof(number),
        }
    }

    fn pairing_is_over(&mut self, number: PairingId) {
        if self
            .pairs
            .as_ref()
            .is_some_and(|pairs| pairs.number == number)
        {
            self.pairs = None;
        }
    }

    fn nothing_else_runs(&self) {
        let is_free = self.pairs.is_none() && self.compares.is_none() && self.offer.is_none();
        assert!(is_free, "two pairings at once\n{}", self.story());
    }

    fn compares_with(&self, number: PairingId) -> bool {
        (self.compares.as_ref()).is_some_and(|compares| compares.number == number)
    }

    /// The library compares a code. Its events come in order.
    fn compare(&mut self, number: PairingId) {
        let mut at = self.now();
        for step in [ConfirmProgress::GettingReady, compare(CODE)] {
            at += self.delay();
            if self.fails(8) {
                let result = self.random.one_of(&[
                    ConfirmResult::Expired,
                    ConfirmResult::NoConnection,
                    ConfirmResult::Refused,
                    ConfirmResult::Failed(None),
                ]);
                self.coming
                    .push((at, Event::ConfirmingEnded(number, result)));
                return;
            }
            if self.fails(20) {
                return;
            }
            self.coming.push((at, Event::Confirming(number, step)));
        }
    }

    fn comparing_ends(&mut self, number: PairingId, result: ConfirmResult) {
        match result {
            ConfirmResult::Paired => self.has_one_more(),
            ConfirmResult::NoAnswer => {}
            _ => self.receipt_is(false),
        }
        self.compares = None;
        self.comes(Event::ConfirmingEnded(number, result));
    }

    /// A computer was saved that nobody may be waiting for any more.
    fn has_one_more(&mut self) {
        self.computers += 1;
        self.receipt_is(false);
        self.happens(Event::Computers { any: true });
    }

    fn receipt_is(&mut self, there: bool) {
        self.has_receipt = there;
        let one = Unfinished {
            computer: "aa".into(),
            name: "home-pc".to_owned(),
        };
        let all = there.then_some(one).into_iter().collect();
        self.happens(Event::Unfinished(all));
    }

    /// A paired computer offers others.
    fn offers(&mut self) {
        if !self.phone.listens {
            return;
        }
        self.offers += 1;
        let names = ["b", "c", "d"];
        let count = self.random.below(4);
        let offer = Offer {
            from: "studio".to_owned(),
            computers: (names[..count].iter())
                .map(|name| ((*name).into(), format!("{name}-pc")))
                .collect(),
            left_out: (self.random.once_in(3).then(|| LeftOut {
                claimed: None,
                fingerprint: "1a2b3c4d".to_owned(),
            }))
            .into_iter()
            .collect(),
        };
        self.happens(Event::Offered(OfferId(self.offers), offer));
    }

    fn pairs_several(&mut self, offer: OfferId, computers: &[ComputerKey]) {
        if computers.is_empty() {
            return self.comes(Event::OfferEnded(offer, Vec::new()));
        }
        self.nothing_else_runs();
        self.offer = Some(offer);
        if self.fails(8) {
            return;
        }
        let ends = [
            OfferState::Paired,
            OfferState::NoAnswer,
            OfferState::NotPaired(WhyNotPaired::Intercepted),
            OfferState::Pairing,
        ];
        let states: Vec<_> = (computers.iter())
            .map(|computer| (computer.clone(), self.random.one_of(&ends)))
            .collect();
        let at = self.now() + self.delay();
        self.coming
            .push((at, Event::OfferGoesOn(offer, states.clone())));
        let at = at + self.delay();
        self.coming.push((at, Event::OfferEnded(offer, states)));
    }

    /// What the person does with a sheet.
    fn answers_the_sheet(&mut self) {
        let Some(sheet) = self.phone.joining.offer() else {
            return;
        };
        let event = if sheet.step == OfferStep::Asks && !self.random.once_in(4) {
            Event::AcceptOffer {
                offer: sheet.id,
                computers: (sheet.computers.into_iter())
                    .map(|row| row.computer)
                    .collect(),
            }
        } else {
            Event::CloseOffer(sheet.id)
        };
        self.happens(event);
    }

    fn speaks_of_the_proof(&mut self, number: PairingId) {
        for proof in [Proof::NotKnownYet, Proof::Accepted] {
            if !self.fails(3) {
                self.comes_after(MINUTE, Event::ProofRead(number, proof));
            }
        }
    }

    /// The library pairs. Its events come in order.
    fn pair(&mut self, number: PairingId) {
        let name = "home-pc".to_owned();
        let steps = [
            Progress::Connecting { name },
            Progress::GettingReady,
            words(),
            Progress::Granted,
        ];
        let mut at = self.now();
        for step in steps {
            at += self.delay();
            if self.fails(6) {
                let result = self.random.one_of(&[
                    PairingResult::Declined,
                    PairingResult::NoAnswer,
                    PairingResult::Expired,
                    PairingResult::NotReady,
                ]);
                self.coming.push((at, Event::PairingEnded(number, result)));
                return;
            }
            if self.fails(20) {
                // It hangs.
                return;
            }
            if step == Progress::Granted && self.computers > 0 && self.random.once_in(4) {
                let proved = Event::PairingEnded(number, PairingResult::Proved);
                self.coming.push((at, proved));
                return;
            }
            self.coming.push((at, Event::Pairing(number, step)));
        }
    }

    /// The library has given up what it had of the joining.
    fn gives_up(&mut self, join: JoinId, why: JoinFailure) -> Event {
        self.member = Member::No;
        Event::NotJoined(join, why)
    }

    fn waits(&mut self) -> Pending {
        Pending {
            retry_after_s: self.random.below(30) as u64,
            ..pending()
        }
    }

    /// The library calls the service. The service may do it, and the answer may still be lost.
    fn call(&mut self, number: JoinId, serve: impl FnOnce(&mut Self, JoinId) -> Event) {
        self.call = Some(Call {
            number,
            since: self.now(),
        });
        let lost = Event::NotJoined(number, JoinFailure::NoConnection);
        if self.fails(5) {
            return self.comes(lost);
        }
        let answer = serve(self, number);
        if self.fails(10) {
            return;
        }
        let answer = if self.fails(5) { lost } else { answer };
        self.comes(answer);
    }

    fn serve(&mut self, request: &Request) {
        let start =
            |more: &str| format!(r#"{{"login_handle":"{HANDLE}",{more},"expires_in":600}}"#);
        let good = match request.route {
            Route::EmailStart => mail_sent(),
            Route::Verify | Route::GoogleComplete => complete(),
            Route::PasskeyStart => start(r#""options":{}"#),
            Route::PasskeyCallback => {
                format!(r#"{{"status":"code_ready","code":"{MAILED}"}}"#)
            }
            Route::GitHubStart => start(&format!(r#""authorize_url":"{GITHUB}""#)),
            Route::AppleStart => start(&format!(r#""authorize_url":"{APPLE}""#)),
            Route::GoogleStart => start(&format!(r#""nonce":"{NONCE}""#)),
        };
        let bad = [
            (200, r#"{"status":"invalid"}"#),
            (200, r#"{"status":"expired"}"#),
            (200, r#"{"status":"too_many_attempts"}"#),
            (200, r#"{"status":"rate_limited","login_handle":"x"}"#),
            (429, r#"{"error":"rate_limited"}"#),
            (401, r#"{"error":"provider_error"}"#),
            (404, r#"{"error":"not_found"}"#),
            (400, r#"{"error":"bad_request"}"#),
            (409, HAS_ACCOUNT),
            (409, HAS_ACCOUNT),
            (422, r#"{"error":"email_undeliverable"}"#),
            (502, ""),
            (200, "nonsense"),
        ];
        let (status, body) = if self.fails(3) {
            let (status, body) = self.random.one_of(&bad);
            (status, body.to_owned())
        } else {
            (200, good)
        };
        let mut answer = answer(status, &body);
        answer.clock_ahead = Some(self.random.between(-HOUR, HOUR));
        if self.fails(6) {
            self.comes(Event::NotAnswered(request.number));
        } else if !self.fails(10) {
            self.comes(Event::Answered(request.number, answer));
        }
    }

    /// Lets the time pass with everything that arrives in it.
    fn run(&mut self, span: Millis) {
        let end = self.now() + span;
        loop {
            self.coming.sort_by_key(|(at, _)| *at);
            let arrives = self.coming.first().map(|(at, _)| *at);
            let wakes = self.phone.joining.wake_at();
            let next = arrives.into_iter().chain(wakes).min();
            let Some(at) = next.filter(|at| *at <= end) else {
                break;
            };
            self.phone.passes(at - self.now());
            // What has arrived comes first, and the tick last.
            if arrives.is_some_and(|arrives| arrives <= self.now()) {
                let (_, event) = self.coming.remove(0);
                self.arrives(event);
            } else {
                self.happens(Event::Tick);
                let wakes = self.phone.joining.wake_at();
                assert!(wakes.is_none_or(|wakes| wakes > self.now()), "it spins");
            }
        }
        self.phone.passes(end - self.now());
    }

    fn arrives(&mut self, event: Event) {
        if let Event::Pairing(number, progress) = &event {
            // The library says nothing more once it was cancelled.
            let Some(pairs) = self.pairs.as_mut().filter(|pairs| pairs.number == *number) else {
                return self.happens(event);
            };
            pairs.has_asked |= *progress == Progress::Granted;
        }
        if let Event::PairingEnded(number, _) = event {
            self.pairing_is_over(number);
        }
        if let Event::Confirming(number, progress) = &event {
            let compares = self.compares.as_mut();
            let Some(compares) = compares.filter(|its| its.number == *number) else {
                return self.happens(event);
            };
            if let ConfirmProgress::Compare { code, .. } = progress {
                compares.asked = Some(code.clone());
            }
        }
        if let Event::ConfirmingEnded(number, _) = event {
            self.compares.take_if(|its| its.number == number);
        }
        if let Event::OfferEnded(offer, _) = event {
            self.offer.take_if(|its| *its == offer);
        }
        self.past.push(event.clone());
        self.happens(event);
    }

    /// Something that came before comes once more. Nobody waits for it, so nothing changes.
    fn comes_twice(&mut self) {
        if self.past.is_empty() {
            return;
        }
        let place = self.random.below(self.past.len());
        let event = self.past[place].clone();
        let is_open = match &event {
            // The computer may say it again and again, and the list may come again.
            Event::ProofRead(..) | Event::ListThere => true,
            Event::Confirming(number, _) => self.compares_with(*number),
            Event::OfferGoesOn(offer, _) => self.offer == Some(*offer),
            // The address counts for the attempt that is open now, which has the same handle in this world.
            Event::Returned(_) => true,
            Event::Pairing(number, _) => self
                .pairs
                .as_ref()
                .is_some_and(|pairs| pairs.number == *number),
            _ => false,
        };
        if is_open {
            return;
        }
        let (page, stored) = (self.page(), self.phone.stored.clone());
        assert_eq!(self.phone.does(event.clone()), [], "{event:?}");
        assert_eq!(self.page(), page, "{event:?}");
        assert_eq!(self.phone.stored, stored, "{event:?}");
    }

    /// Android ends the app, and the person opens it again.
    fn starts_again(&mut self) {
        self.coming.clear();
        self.past.clear();
        self.call = None;
        self.pairs = None;
        self.compares = None;
        self.unanswered = None;
        self.offer = None;
        self.wants_a_second = false;
        self.list_there = false;
        self.is_front = true;
        let account = match (self.has_joined, self.member) {
            (true, _) => Account::Joined {
                has_computers: self.computers > 0,
            },
            // The library finds out at the start that a lost answer had been a yes.
            (false, Member::Approved) => {
                self.has_joined = true;
                Account::Joined {
                    has_computers: false,
                }
            }
            (false, Member::Asks) if self.fails(10) => {
                self.member = Member::No;
                Account::GivenUp(JoinFailure::Refused(Refusal::Unconfirmed))
            }
            (false, Member::Asks | Member::Declined) => Account::Waiting {
                code: pending().code,
                since: pending().since,
            },
            (false, Member::No) => Account::None,
        };
        let before = self.page();
        let after = self.random.between(0, 12 * MINUTE);
        self.log
            .push(format!("{} the app starts again", self.now()));
        let actions = self.phone.starts_again(account, after);
        let page = self.page();

        // The same step, or one before it. A joining may have gone on without the app.
        let place = |page: &Page| match page {
            Page::SignIn { .. } => 0,
            Page::EmailCode { .. } => 1,
            Page::Joining { .. } => 2,
            Page::WaitingForApproval { .. } => 3,
            Page::NoComputer { .. } | Page::PairingEnded { .. } => 4,
            Page::Confirming { .. } | Page::ConfirmingEnded { .. } => 4,
            Page::Pairing { .. } | Page::Paired { .. } => 5,
            Page::Done => 6,
        };
        if self.has_stopped && matches!(page, Page::WaitingForApproval { .. }) {
            // The stop is remembered for ten minutes, and nobody knows here how much of it was left.
            self.has_stopped = matches!(&page, Page::WaitingForApproval { stopping, .. } if *stopping != Stopping::No);
        }
        if let Page::SignIn { .. } = page {
            self.has_stopped = false;
        }
        let goes_on = matches!(page, Page::WaitingForApproval { .. }) || self.has_joined;
        assert!(
            goes_on || place(&page) <= place(&before),
            "{before:?} became {page:?}"
        );
        // Nothing is asked of the account service, so there is never a second code.
        let only_asks = |action: &Action| matches!(action, Action::AskAgain { .. });
        assert!(actions.iter().all(only_asks), "{actions:?}");
        self.check(&before, &Event::Front, &[]);
        for action in actions {
            self.act(action);
        }
        if self.has_joined {
            self.receipt_is(self.has_receipt);
        }
    }

    /// Somebody does something, or something happens by itself.
    fn anything(&mut self) {
        let event = match self.random.below(30) {
            0 => Event::SignIn(email()),
            1 => Event::SignIn(SignInWith::Passkey),
            2 => Event::SignIn(github()),
            3 => Event::SignIn(SignInWith::Google),
            4 => Event::EnterCode(Secret::new(MAILED)),
            5 => Event::SendAgain,
            6 => Event::TryAgain,
            7 => Event::StopWaiting,
            8 => Event::Scanned(Secret::new(QR)),
            9 => Event::PairItToo,
            10 => Event::Accepted(self.random.once_in(2)),
            11 if self.random.once_in(4) => Event::TookTooLong,
            11 => Event::Close,
            12 => {
                self.is_front = false;
                Event::Back
            }
            13 => {
                self.is_front = true;
                Event::Front
            }
            14 => Event::ListThere,
            15 => {
                if self.member == Member::Asks {
                    self.member = self.random.one_of(&[Member::Approved, Member::Declined]);
                }
                return;
            }
            16 => return self.starts_again(),
            17 => return self.comes_twice(),
            18 if self.has_joined && self.random.once_in(4) => {
                self.has_joined = false;
                self.member = Member::No;
                self.computers = 0;
                self.pairs = None;
                self.compares = None;
                self.unanswered = None;
                self.offer = None;
                self.has_receipt = false;
                self.list_there = false;
                self.coming.clear();
                Event::SignedOut(Some(Refusal::DeviceRemoved))
            }
            20 | 21 => Event::Confirm {
                computer: "aa".into(),
                name: Some("home-pc".to_owned()),
            },
            22 => Event::Compared {
                code: self.random.one_of(&[CODE, "543 210"]).to_owned(),
                same: self.random.once_in(2),
            },
            23 => Event::Stop,
            24 => Event::LookAgain("aa".into()),
            25 => return self.offers(),
            26 | 27 => return self.answers_the_sheet(),
            28 | 29 => Event::SecondAccount(RandomBytes::new([3; 32])),
            // The app does what the page wants.
            _ => return self.goes_on(),
        };
        self.happens(event);
    }

    /// The person does what the page is there for.
    fn goes_on(&mut self) {
        let event = match self.page() {
            Page::SignIn {
                under_way: None, ..
            } => Event::SignIn(self.any_way()),
            Page::EmailCode {
                sending: false,
                checking: false,
                ..
            } => Event::EnterCode(Secret::new(MAILED)),
            Page::Joining {
                trouble: Some(phone_join::Trouble::NoConnection),
            } => Event::TryAgain,
            Page::WaitingForApproval { .. } if self.member == Member::Asks => {
                self.member = Member::Approved;
                return;
            }
            Page::PairingEnded {
                again: Again::PairItToo,
                ..
            } => Event::PairItToo,
            Page::NoComputer { .. } | Page::PairingEnded { .. } => {
                if !self.list_there {
                    self.happens(Event::ListThere);
                }
                Event::Scanned(Secret::new(QR))
            }
            Page::Pairing {
                phase: Phase::DidItAccept,
                ..
            } => Event::Accepted(true),
            Page::Confirming {
                phase: ConfirmPhase::Compare { code, .. },
                ..
            } => Event::Compared { code, same: true },
            Page::ConfirmingEnded { .. } | Page::Paired { .. } => Event::Close,
            _ => return,
        };
        self.happens(event);
    }

    fn any_way(&mut self) -> SignInWith {
        let ways = [
            Way::Email,
            Way::Passkey,
            Way::GitHub,
            Way::Google,
            Way::Apple,
        ];
        match self.random.one_of(&ways) {
            Way::Email => email(),
            Way::Passkey => SignInWith::Passkey,
            Way::GitHub => github(),
            Way::Google => SignInWith::Google,
            Way::Apple => apple(),
        }
    }

    fn any_time(&mut self) -> Millis {
        match self.random.below(20) {
            0..8 => 0,
            8..14 => self.random.between(0, SECOND),
            14..17 => self.random.between(0, 20 * SECOND),
            17..19 => self.random.between(0, 3 * MINUTE),
            _ => self.random.between(0, HOUR),
        }
    }

    fn story(&self) -> String {
        self.log[self.log.len().saturating_sub(60)..].join("\n")
    }
}

/// The pages that the random runs have seen, so that a rule that never applied is found.
fn name(page: &Page) -> String {
    let text = format!("{page:?}");
    let end = text.find([' ', '{']).unwrap_or(text.len());
    match page {
        Page::Pairing { phase, .. } => {
            let phase = format!("{phase:?}");
            let end = phase.find('(').unwrap_or(phase.len());
            format!("Pairing {}", &phase[..end])
        }
        Page::Confirming { phase, .. } => format!("Confirming {phase:?}"),
        _ => text[..end].to_owned(),
    }
}

#[test]
fn whatever_happens_the_rules_hold_and_a_way_leads_on() {
    let seen = std::sync::Mutex::new(BTreeSet::new());
    cases("whatever_happens", 2_000, |case| {
        let mut world = World::new(case);
        let mut pages = BTreeSet::new();
        for _ in 0..150 {
            world.anything();
            pages.insert(name(&world.page()));
            let time = world.any_time();
            world.run(time);
            pages.insert(name(&world.page()));
        }

        if world.had_a_second {
            pages.insert("a second account".to_owned());
        }

        // Now everything works, and the person only does what each page is there for.
        world.is_well = true;
        world.is_front = true;
        world.happens(Event::Front);
        let well = world.now();
        while world.page() != Page::Done {
            let waited = world.now() - well;
            assert!(
                waited < 40 * MINUTE,
                "it gets nowhere: {:?}\n{}",
                world.page(),
                world.story()
            );
            world.goes_on();
            world.run(SECOND);
        }
        // Then nothing is left to do.
        world.coming.clear();
        world.run(5 * HOUR);
        assert_eq!(world.page(), Page::Done);
        assert_eq!(world.phone.joining.wake_at(), None);
        assert_eq!(world.phone.stored, None);
        seen.lock().expect("no other case has failed").extend(pages);
    });
    if std::env::var("PHONE_JOIN_CASE").is_err() {
        let seen = seen.into_inner().expect("no case has failed");
        assert_eq!(seen.len(), 20, "{seen:?}");
    }
}

/// From every step a person who only goes back gets to a page where nothing waits.
#[test]
fn whoever_only_goes_back_gets_out() {
    cases("whoever_only_goes_back", 2_000, |case| {
        let mut world = World::new(case);
        for _ in 0..world.random.below(100) {
            world.anything();
            let time = world.any_time();
            world.run(time);
        }
        world.is_well = true;
        world.is_front = true;
        world.happens(Event::Front);
        let well = world.now();
        loop {
            match world.page() {
                Page::SignIn {
                    under_way: None, ..
                }
                | Page::NoComputer { .. }
                | Page::Done => break,
                Page::WaitingForApproval { .. } => world.happens(Event::StopWaiting),
                _ => world.happens(Event::Close),
            }
            world.run(SECOND);
            let waited = world.now() - well;
            assert!(
                waited <= 10 * MINUTE,
                "no way out of {:?}\n{}",
                world.page(),
                world.story()
            );
        }
    });
}
