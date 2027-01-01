//! A yes that is a signature, from the notice of its card to its last answer: the approval key at each computer, Android's prompt,
//! the way over the vault, and everything that can come in between.

mod capture;

use phone_core::phone_approval::phone_signed::{Facts, Lasts};
use phone_core::phone_approval::{
    AtVault, By, Ending, Line, NoYes, NotHere, Page, SignedLine, State, Who,
};
use phone_core::{
    AccountEnd, Answer, CardPrompt, End, Kind, LeavingStep, Millis, NotRun, Note, OnApproval,
    OnLeaving, OpenPage, Prompt, Refused, Report, SigningNote, View,
};
use serde_json::Value;

use crate::changing::Manner;
use crate::entrance::unlock;
use crate::guards::{Given, Sort, digest};
use crate::support::{MINUTE, SECOND};
use crate::truth::At;
use crate::world::{World, member_of};

const REGISTER: &str = "callosum.consent_key_register";
const LOOK: &str = "callosum.consent_key_status";
const STANDING: &str = "callosum.approval_key_standing";
const AT_THE_VAULT: &str = "secret.phone_keys_register";
const APPROVE: &str = "secret.approve";
const ANSWER: &str = "consent.answer";

impl World {
    /// Somebody asks for something of this sort, and the vault of the second computer has it.
    pub fn files_a_card(&mut self, at: At, vault: At, sort: Sort) -> String {
        self.truth.guards.real = self.real();
        let mut fonsos = self.truth.fonsos.iter();
        let fonso = fonsos.find(|(_, its)| its.at == at).map(|(id, _)| id);
        let fonso = match fonso.cloned() {
            Some(fonso) => fonso,
            None => self.truth.hire(at),
        };
        let id = self.truth.file_signed(at, vault, &fonso, sort);
        self.tell_truth();
        id
    }

    /// The settings change again while a card about them waits: it's withdrawn, and right behind that comes a new one, which stands for
    /// it and for all before it.
    pub fn settings_change(&mut self, old: &str) -> String {
        let card = self.truth.takes_back(0, old);
        self.tell_truth();
        self.truth.guards.real = self.real();
        let id = self.truth.file_signed(0, 0, &card.fonso, Sort::Settings);
        let before = card.signed.expect("a signed one").body["replaces"].clone();
        let mut names = vec![Value::from(old)];
        names.extend(before.as_array().cloned().unwrap_or_default());
        let new = self.truth.cards.get_mut(&(0, id.clone()));
        let new = new.and_then(|card| card.signed.as_mut());
        new.expect("it was just filed").body["replaces"] = names.into();
        self.tell_truth();
        id
    }

    /// The card is there and open, and the person has had time to read it.
    pub fn opens_a_signed(&mut self, at: At, vault: At, sort: Sort) -> String {
        let id = self.files_a_card(at, vault, sort);
        self.run(SECOND);
        self.open_approval(at, &id);
        self.run(5 * SECOND);
        id
    }

    /// A tap on the yes as it's on the screen. Says whether there was one.
    pub fn taps_yes(&mut self) -> bool {
        let page = self.approval();
        let yes = page.signed.as_ref().and_then(|signed| signed.yes.clone());
        let Some(yes) = yes else {
            return false;
        };
        let version = page.version;
        self.on_approval(OnApproval::Allow(phone_core::phone_approval::Allow {
            version,
            length: yes.choice.id,
            things: yes.things,
        }));
        true
    }

    fn allows(&mut self) {
        assert!(self.taps_yes(), "{:?}", self.reason());
        self.run(SECOND);
        if self.screens.prompts.is_empty() {
            assert!(self.taps_yes(), "the second tap");
            self.settle();
        }
        let page = self.approval();
        assert_eq!(self.screens.prompts.len(), 1, "{:?} {page:?}", page.line);
    }

    /// The person puts the finger on the sensor. The phone has signed what the prompt was for.
    pub fn gives_the_finger(&mut self) {
        let (number, key, what, message) = self.screens.prompts.remove(0);
        self.screens.answered.insert(number);
        if let (Prompt::Card(_), Some(OpenPage::Approval(card))) = (what, &self.person.open) {
            let at = (0..self.computers.len())
                .find(|at| crate::truth::key_of(*at) == card.computer.as_str());
            let given = Given {
                key: self.screens.public_half(&key),
                card: (at.expect("it's of this world"), card.id.to_string()),
                bytes: message.clone(),
                at: self.now(),
                run: self.truth.guards.run,
                is_dead: None,
            };
            self.truth.guards.said_no.remove(&given.card);
            self.truth.guards.out.remove(&message);
            self.truth.guards.given.push(given);
        }
        let signature = self.screens.sign(&key, &message);
        self.command(Kind::Answer(number, Answer::Signed(signature)));
    }

    pub fn answers_a_prompt(&mut self, answer: Answer) {
        let (number, ..) = self.screens.prompts.remove(0);
        self.screens.answered.insert(number);
        self.command(Kind::Answer(number, answer));
    }

    fn reason(&self) -> Option<NoYes> {
        self.approval().signed.as_ref()?.no_yes.clone()
    }

    fn why_not(&self) -> Option<NotHere> {
        match self.reason()? {
            NoYes::NotHere(why) => Some(why),
            other => panic!("{other:?}"),
        }
    }

    fn state(&self) -> &State {
        &self.approval().state
    }

    fn is_allowed_by_us(&self) -> bool {
        let State::Settled(settled) = self.state() else {
            return false;
        };
        settled.by == By::ThisPhone && matches!(settled.how, Ending::Allowed(_))
    }

    fn calls(&self, operation: &str) -> Vec<At> {
        let calls = self.truth.guards.calls.iter();
        let its = calls.filter(|(_, called)| *called == operation);
        its.map(|(at, _)| *at).collect()
    }

    fn answers(&self, id: &str) -> usize {
        self.truth.asked.count(ANSWER, "elicitationId", id)
    }

    fn looks_at_keys(&self) -> u32 {
        self.tally.looks.get(LOOK).copied().unwrap_or_default()
    }

    /// The computer takes its word about the app back, and forgets the key with it. It says so in the next session.
    fn takes_the_proof_back(&mut self, at: At) {
        self.entrance.proven.insert(at, false);
        let guard = self.truth.guards.at(at);
        guard.key = None;
        guard.at_the_vault = None;
    }

    fn kept_yeses(&self) -> usize {
        let opening = phone_store::Opening {
            folder: self.folder.path(),
            app_version: "1.0",
            fresh_cache: false,
        };
        let sent = phone_store::open(opening).expect("the files are free").sent;
        unlock(&sent);
        sent.vault_answers().expect("it can be read").len()
    }

    fn signing_notes(&self) -> Vec<SigningNote> {
        let notes = self.notes.lock().expect("nobody panics with it");
        let its = notes.iter().filter_map(|note| match note {
            Note::Signing(note) => Some(note.clone()),
            _ => None,
        });
        its.collect()
    }

    /// The whole yes with everything working.
    fn allows_and_signs(&mut self) {
        self.allows();
        self.gives_the_finger();
        self.run(5 * SECOND);
    }
}

/// So many paired computers. The phone has made its key, and all of them know it.
fn computers(count: usize) -> World {
    let mut world = World::new(count, 1);
    world.open();
    world.run(5 * SECOND);
    world
}

fn is_unsigned(text: &str) -> bool {
    text.contains("UNSIGNED")
}

fn shown(page: &Page) -> String {
    format!("{page:?}")
}

// The key at the computers

#[test]
fn approval_key_standing_is_read_on_settings_but_not_for_another_kind_or_the_fingerprint_prompt() {
    use phone_core::Announced;
    use phone_core::phone_approval::Without;
    use phone_core::phone_feature::Offers;
    use phone_wire::services::CALLOSUM;

    let mut world = computers(1);
    let reads = |world: &World| world.tally.looks.get(STANDING).copied().unwrap_or_default();
    world.opens_a_signed(0, 0, Sort::Settings);
    assert_eq!(reads(&world), 0);
    assert_eq!(world.approval().key_note, None);

    world.truth.guards.at(0).approval_standing = Some("waits");
    world.report(Report::Offers(
        world.living_session(0).unwrap(),
        Announced {
            offers: Offers::new([(CALLOSUM, STANDING)], false),
            ..Announced::default()
        },
    ));
    world.run(SECOND);
    assert_eq!(reads(&world), 1);
    assert_eq!(
        world.approval().key_note,
        Some(approval_standing::Note::Waits)
    );

    world.allows();
    world.go_back();
    world.run(SECOND);
    world.go_front();
    world.run(SECOND);
    assert_eq!(reads(&world), 1);
    world.answers_a_prompt(Answer::Cancelled);
    world.run(SECOND);

    world.truth.guards.at(0).approval_standing = Some("not_listed");
    world.opens_a_signed(0, 0, Sort::Settings);
    assert_eq!(
        world.approval().key_note,
        Some(approval_standing::Note::NotListed)
    );
    assert_eq!(
        world.approval().state,
        State::Open {
            without: Some(Without::KeyNotListed)
        }
    );
    assert!(!world.taps_yes());

    let before = reads(&world);
    world.opens_a_signed(0, 0, Sort::FleetKey);
    assert_eq!(reads(&world), before);
    assert_eq!(world.approval().key_note, None);
}

#[test]
fn a_saved_key_can_be_allowed_five_hours_after_it_was_requested() {
    let mut world = computers(1);
    let fonso = world.truth.hire(0);
    world.truth.guards.real = world.real();
    let id =
        world
            .truth
            .file_signed_with_wait(0, 0, &fonso, Sort::SavedKeys(1), Some(24 * 60 * MINUTE));
    world.tell_truth();
    world.run(5 * 60 * MINUTE);
    world.open_approval(0, &id);
    world.run(5 * SECOND);
    world.allows_and_signs();
    assert!(world.is_allowed_by_us());
    let envelope = world.truth.guards.only_vault_envelope(0);
    let issued = envelope["issued_at_ms"].as_i64().unwrap();
    assert_eq!(envelope["grant_expires_at_ms"], issued + 10 * MINUTE);
}

/// Nobody is asked for anything: the phone makes its key and tells each computer and its vault once.
#[test]
fn the_key_is_made_and_registered_by_itself() {
    let mut world = computers(2);
    assert_eq!(world.calls(REGISTER).len(), 2);
    assert_eq!(world.calls(AT_THE_VAULT).len(), 2);
    assert_eq!(world.looks_at_keys(), 2);
    assert_eq!(world.screens.approval_keys.len(), 1, "one key for all");
    assert_eq!(world.screens.prompts, []);

    // In each new session it's looked at again, and nothing more is needed at the computer.
    world.break_session(0, 0);
    world.run(10 * SECOND);
    assert_eq!(world.looks_at_keys(), 3);
    assert_eq!(world.calls(REGISTER).len(), 2);
    assert_eq!(world.calls(AT_THE_VAULT).len(), 3);
}

/// The computer keeps the key only as long as it takes the phone for a genuine one.
#[test]
fn a_proof_that_is_taken_back_takes_the_key_along_and_a_new_one_brings_it_back() {
    let mut world = computers(1);
    world.takes_the_proof_back(0);
    world.break_session(0, 0);
    let id = world.opens_a_signed(0, 0, Sort::FleetKey);
    assert_eq!(world.why_not(), Some(NotHere::NotAccepted));
    assert_eq!(world.calls(REGISTER), [0]);
    // The no works all the same.
    world.entrance.proven.remove(&0);
    world.break_session(0, 0);
    world.run(10 * SECOND);
    assert_eq!(world.calls(REGISTER), [0, 0], "nobody had to do anything");
    assert_eq!(world.reason(), None);
    world.allows_and_signs();
    assert!(world.is_allowed_by_us());
    assert_eq!(world.answers(&id), 1);
}

#[test]
fn a_computer_that_does_not_take_the_key_leaves_the_no() {
    for (code, reason, why, tries) in [
        // It passes, and it's tried again for the open card.
        ("attestation_unavailable", None, NotHere::Preparing, 2),
        (
            "attestation_refused",
            Some("unlocked"),
            NotHere::NotAccepted,
            1,
        ),
        // A computer that knows no certificates of Android yet.
        ("attestation_required", None, NotHere::NotAccepted, 2),
    ] {
        let mut world = World::new(1, 1);
        world.truth.guards.at(0).refuses_the_key = Some((code, reason));
        world.open();
        world.run(30 * SECOND);
        assert_eq!(world.calls(REGISTER).len(), 1, "{code}: not in a loop");
        let id = world.opens_a_signed(0, 0, Sort::FleetKey);
        assert_eq!(world.why_not(), Some(why), "{code}");
        assert_eq!(world.calls(REGISTER).len(), tries, "{code}");
        world.run(5 * MINUTE);
        assert_eq!(world.calls(REGISTER).len(), tries, "{code}: not in a loop");
        let note = SigningNote::KeyRefused {
            computer: crate::truth::key_of(0).into(),
            by_the_vault: false,
            code: code.to_owned(),
            reason: reason.map(str::to_owned),
        };
        assert!(world.signing_notes().contains(&note));
        world.tap_option("decline");
        world.run(5 * SECOND);
        assert_eq!(world.answers(&id), 1, "{code}");
        // The next session begins anew.
        world.truth.guards.at(0).refuses_the_key = None;
        world.break_session(0, 0);
        world.run(10 * SECOND);
        assert!(world.truth.guards.at(0).key.is_some());
    }
}

#[test]
fn a_vault_that_takes_no_phones_is_named() {
    for (code, why) in [
        ("phone_access_off", NotHere::VaultTakesNoPhones),
        ("phone_key_conflict", NotHere::VaultRefusesThisPhone),
    ] {
        let mut world = World::new(2, 1);
        world.truth.guards.at(1).trouble = Some((code, "permanent"));
        world.open();
        world.opens_a_signed(0, 1, Sort::SavedKeys(1));
        assert_eq!(world.why_not(), Some(why));
        // The vault of the card's own computer has nothing against it.
        world.show(View::Home);
        world.opens_a_signed(0, 0, Sort::SavedKeys(1));
        assert_eq!(world.reason(), None);
    }
}

/// For a permission and a connection on one card, two services of the computer check the one signature: its vault, and the one that
/// takes in permissions. If only the vault knew the key, it would allow its part, and the permission would lie there without any
/// effect until the key is there, too.
#[test]
fn an_automation_waits_until_both_services_know_the_key() {
    let mut world = World::new(2, 1);
    world.truth.guards.at(0).refuses_the_key = Some(("attestation_refused", Some("invalid")));
    world.open();
    world.run(5 * SECOND);
    let id = world.opens_a_signed(0, 0, Sort::Automation(1, 1));
    assert_eq!(world.why_not(), Some(NotHere::NotAccepted));
    world.truth.guards.at(0).refuses_the_key = None;
    world.break_session(0, 0);
    world.run(10 * SECOND);
    assert_eq!(world.reason(), None);
    world.allows_and_signs();
    assert!(world.is_allowed_by_us(), "{:?}", world.approval());
    assert_eq!((world.calls(APPROVE), world.answers(&id)), (vec![0], 1));
}

#[test]
fn a_phone_without_a_screen_lock_says_so_and_goes_on_when_there_is_one() {
    let mut world = World::new(1, 1);
    world.screens.has_no_lock = true;
    world.open();
    world.opens_a_signed(0, 0, Sort::FleetKey);
    assert_eq!(world.why_not(), Some(NotHere::NoScreenLock));
    world.go_back();
    world.screens.has_no_lock = false;
    world.run(SECOND);
    world.go_front();
    world.run(10 * SECOND);
    assert_eq!(world.reason(), None);
}

// The way of a yes

#[test]
fn a_yes_for_the_card_alone() {
    for (sort, prompt) in [
        (Sort::FleetKey, CardPrompt::SavedKey),
        (Sort::Settings, CardPrompt::Settings),
        (Sort::Automation(1, 0), CardPrompt::Automation),
        (Sort::Automation(6, 0), CardPrompt::Automation),
    ] {
        let mut world = computers(1);
        let id = world.opens_a_signed(0, 0, sort);
        assert_eq!(world.reason(), None, "{sort:?}");
        world.allows();
        assert_eq!(world.screens.prompts[0].2, Prompt::Card(prompt));
        assert_eq!(world.answers(&id), 0, "nothing before the finger");
        world.gives_the_finger();
        world.run(5 * SECOND);
        assert_eq!(world.screens.prompts, [], "a card takes one check");
        assert!(world.is_allowed_by_us(), "{sort:?}: {:?}", world.approval());
        assert_eq!(world.answers(&id), 1);
        assert_eq!(world.calls(APPROVE), Vec::<At>::new());
    }
}

/// The person goes from one card straight to another one of the same computer, for example with an alert. Everything is known by then, so
/// nothing about signing changes with it. The new page has to be told all the same that this phone may sign.
#[test]
fn a_card_that_is_opened_over_another_one_can_be_signed() {
    let mut world = computers(1);
    let (first, second) = (
        world.files_a_card(0, 0, Sort::FleetKey),
        world.files_a_card(0, 0, Sort::FleetKey),
    );
    world.run(5 * SECOND);
    for id in [&first, &second] {
        world.open_approval(0, id);
        world.run(5 * SECOND);
        assert_eq!(world.reason(), None, "{id}");
    }
    world.allows_and_signs();
    assert_eq!((world.answers(&first), world.answers(&second)), (0, 1));
}

/// The card takes the answer, and then Connected Devices can't verify it. The settings stay as they were, so the same card comes
/// back and the person is asked anew. Nothing of the first signature counts for it.
#[test]
fn settings_that_cannot_be_verified_are_asked_about_anew() {
    let mut world = computers(1);
    let id = world.opens_a_signed(0, 0, Sort::Settings);
    // The computer has lost the key, and the phone hears of that only in the next session.
    let key = world.truth.guards.at(0).key.take();
    world.allows_and_signs();
    assert_eq!(world.answers(&id), 1);
    assert_eq!(*world.state(), State::Open { without: None });
    let not_verified = Line::Signed(SignedLine::NotVerified);
    assert_eq!(world.approval().line, Some(not_verified));
    let rows = format!("{:?}", world.screens.bell.rows);
    assert!(rows.contains(&id), "it waits again: {rows}");
    world.run(MINUTE);
    assert_eq!(world.answers(&id), 1, "nothing goes by itself");

    world.truth.guards.at(0).key = key;
    world.allows_and_signs();
    assert!(world.is_allowed_by_us(), "{:?}", world.approval());
    let (_, _, params) = world.truth.asked.done.last().expect("the yes");
    assert_eq!(params["expectedRound"], 1);
    assert_eq!(world.answers(&id), 2);
}

#[test]
fn settings_that_change_again_while_the_person_is_asked_for_the_finger() {
    let mut world = computers(1);
    let first = world.opens_a_signed(0, 0, Sort::Settings);
    world.allows();
    let second = world.settings_change(&first);
    world.run(SECOND);
    assert_eq!(world.screens.prompts, [], "Android's page is closed");
    let page = world.approval();
    assert_eq!((&page.id, &page.line), (&second, &Some(Line::Replaced)));
    let opened = world.screens.approval_opened.as_ref().expect("a card");
    assert_eq!(opened.id.as_str(), first, "it was opened with the old one");
    assert_eq!(*world.state(), State::Open { without: None });
    // What the page does from now on is about the new card.
    let card = phone_core::ApprovalKey {
        computer: crate::truth::key_of(0).as_str().into(),
        id: second.as_str().into(),
    };
    world.person.open = Some(OpenPage::Approval(card.clone()));
    world.allows_and_signs();
    assert_eq!((world.answers(&first), world.answers(&second)), (0, 1));
    assert!(world.is_allowed_by_us(), "{:?}", world.approval());
    let app = world.screens.app.as_ref().expect("it's there");
    assert_eq!(app.settled, [phone_core::NeedsKey::Approval(card)]);
}

/// The yes is on its way when the settings change again. The computer refuses it, because its card is gone.
#[test]
fn settings_that_change_again_while_the_yes_is_under_way() {
    let mut world = computers(1);
    let first = world.opens_a_signed(0, 0, Sort::Settings);
    world.allows();
    world.forget_the_past();
    world.gives_the_finger();
    world.settle();
    assert!(matches!(world.state(), State::Sending { .. }));
    let second = world.settings_change(&first);
    world.run(5 * SECOND);
    assert_eq!(world.tally.changes, 1, "it has reached the computer");
    let page = world.approval();
    assert_eq!((&page.id, &page.line), (&second, &Some(Line::Replaced)));
    assert_eq!(*world.state(), State::Open { without: None });
    assert_eq!((world.answers(&first), world.answers(&second)), (0, 0));
    let app = world.screens.app.as_ref().expect("it's there");
    assert_eq!(app.settled, [], "nothing was answered");
}

/// Approvals only hands a signature on. So a card hears of the yes also while its computer doesn't know the phone's key.
#[test]
fn a_card_takes_the_yes_without_knowing_the_key() {
    let mut world = computers(2);
    let id = world.opens_a_signed(0, 1, Sort::Automation(0, 2));
    world.truth.guards.at(0).key = None;
    world.allows_and_signs();
    assert_eq!((world.calls(APPROVE), world.answers(&id)), (vec![1], 1));
    assert!(world.is_allowed_by_us(), "{:?}", world.approval());
}

/// The key lies in the vault of another computer than the one whose card it is. A card that has permissions, too, only comes from the
/// computer with the vault.
#[test]
fn a_yes_that_goes_to_a_vault_first() {
    for (at, sort) in [
        (0, Sort::SavedKeys(3)),
        (0, Sort::Automation(0, 2)),
        (1, Sort::Automation(2, 1)),
    ] {
        let mut world = computers(2);
        let id = world.opens_a_signed(at, 1, sort);
        let signed = world.approval().signed.clone().expect("a signed card");
        let vault = signed.vault.expect("it goes to one");
        assert_eq!(vault.name.as_deref(), Some("computer 1"));
        world.allows();
        world.gives_the_finger();
        world.settle();
        assert_eq!(*world.state(), State::AtTheVault(AtVault::Asking));
        assert_eq!(world.answers(&id), 0, "the vault hasn't said anything yet");
        world.run(5 * SECOND);
        assert_eq!(world.calls(APPROVE), [1], "{sort:?}");
        assert_eq!(world.answers(&id), 1);
        assert!(world.is_allowed_by_us(), "{sort:?}: {:?}", world.approval());
        world.run(SECOND);
        world.end_core();
        assert_eq!(world.kept_yeses(), 0);
    }
}

#[test]
fn access_to_the_vault_has_a_call_of_its_own() {
    let mut world = computers(1);
    let id = world.opens_a_signed(0, 0, Sort::Access);
    world.allows_and_signs();
    assert_eq!(world.calls("access.approve"), [0]);
    assert_eq!(world.answers(&id), 1);
    assert!(world.is_allowed_by_us());
}

/// The bytes stand on the storage before the first of them leaves the phone.
#[test]
fn nothing_leaves_before_its_line_is_written() {
    let mut world = computers(1);
    world.opens_a_signed(0, 0, Sort::SavedKeys(1));
    world.allows();
    world.storage_hangs = true;
    world.gives_the_finger();
    world.run(3 * SECOND);
    assert_eq!(world.calls(APPROVE), Vec::<At>::new());
    world.storage_hangs = false;
    world.run(3 * SECOND);
    assert_eq!(world.calls(APPROVE), [0]);
}

/// The vault has allowed a part. Those that it hasn't are named, and the card hears of the rest.
#[test]
fn a_part_that_the_vault_refuses_is_named() {
    let mut world = computers(1);
    let id = world.files_a_card(0, 0, Sort::SavedKeys(2));
    world.truth.refuses_one_of(&(0, id.clone()));
    world.open_approval(0, &id);
    world.run(3 * SECOND);
    world.allows_and_signs();
    let page = world.approval();
    let things = &page.signed.as_ref().expect("a signed card").things;
    let left_out: Vec<bool> = things.iter().map(|it| it.left_out.is_some()).collect();
    assert_eq!(left_out, [true, false]);
    assert_eq!(world.answers(&id), 1);

    // An automation needs all, so its card hears nothing.
    let id = world.files_a_card(0, 0, Sort::Automation(0, 2));
    world.truth.refuses_one_of(&(0, id.clone()));
    world.open_approval(0, &id);
    world.run(3 * SECOND);
    world.allows_and_signs();
    let line = world.approval().line.clone();
    let Some(Line::Signed(SignedLine::VaultNotAllowed { granted, refused })) = line else {
        panic!("{line:?}")
    };
    assert_eq!((granted.len(), refused.len()), (1, 1));
    assert_eq!(world.answers(&id), 0);
}

// What gets lost, and what comes in between

/// The computer that shows the card is being updated just when the vault has allowed it. Nobody taps again, and nobody has to: the
/// card hears of it as soon as its approvals are there.
#[test]
fn a_card_whose_approvals_are_missing_for_a_moment_hears_of_the_yes_later() {
    let mut world = computers(2);
    let id = world.opens_a_signed(0, 1, Sort::SavedKeys(1));
    let not_offered = Manner::DoesNotRun(NotRun::NotOffered);
    world.manners.insert(0, not_offered);
    world.allows_and_signs();
    assert_eq!((world.calls(APPROVE), world.answers(&id)), (vec![1], 0));
    assert_eq!(*world.state(), State::AtTheVault(AtVault::Telling));
    world.manners.remove(&0);
    world.run(MINUTE);
    assert_eq!((world.calls(APPROVE), world.answers(&id)), (vec![1], 1));
    assert!(world.is_allowed_by_us(), "{:?}", world.approval());
}

/// What a computer refuses, it would refuse again. The page says that the permission counts and nobody has heard of it.
#[test]
fn a_card_that_refuses_to_hear_of_the_yes_is_not_asked_again() {
    for manner in [
        Manner::DoesNotRun(NotRun::TooLarge),
        Manner::Refuses("store_busy"),
    ] {
        let mut world = computers(2);
        let id = world.opens_a_signed(0, 1, Sort::SavedKeys(1));
        world.manners.insert(0, manner);
        world.allows_and_signs();
        world.manners.remove(&0);
        world.run(MINUTE);
        assert_eq!(world.answers(&id), 0, "{manner:?}");
        assert_eq!(*world.state(), State::AtTheVault(AtVault::NotHeard));
    }
}

#[test]
fn a_lost_answer_of_the_vault_is_found_out_with_the_same_bytes() {
    let mut world = computers(1);
    let id = world.opens_a_signed(0, 0, Sort::SavedKeys(1));
    world.manners.insert(0, Manner::LosesTheAnswer);
    world.allows();
    world.gives_the_finger();
    world.run(25 * SECOND);
    assert_eq!(*world.state(), State::AtTheVault(AtVault::Unsure));
    assert!(!world.taps_yes(), "no second signature meanwhile");
    world.manners.clear();
    world.run(30 * SECOND);
    assert!(world.calls(APPROVE).len() >= 2);
    assert_eq!(world.truth.guards.given.len(), 1, "one finger");
    assert!(world.is_allowed_by_us());
    assert_eq!(world.answers(&id), 1);
}

/// The app ends in the middle of the doubt. The next one finds the line, and asks with the same bytes. Until it has read its
/// storage, the page offers neither answer: the vault may have allowed it.
#[test]
fn a_doubt_from_before_the_start_is_there_before_the_card() {
    let mut world = computers(1);
    let id = world.opens_a_signed(0, 0, Sort::SavedKeys(1));
    world.manners.insert(0, Manner::LosesTheAnswer);
    world.allows();
    world.gives_the_finger();
    world.run(2 * SECOND);
    world.end_core();
    assert_eq!(world.kept_yeses(), 1);
    world.screens.answers_by_hand = true;
    world.open();
    world.run(5 * SECOND);
    // Android hasn't opened the key yet, so nobody knows of the doubt.
    let page = &world.approval().clone();
    assert!(page.options.is_empty(), "{page:?}");
    world.screens.answers_by_hand = false;
    for question in std::mem::take(&mut world.screens.questions) {
        let answer = world.screens.answer(&question.ask);
        world.command(Kind::Answer(question.number, answer));
    }
    world.settle();
    assert_eq!(*world.state(), State::AtTheVault(AtVault::Unsure));
    world.manners.clear();
    world.run(40 * SECOND);
    assert!(world.is_allowed_by_us(), "{:?}", world.approval());
    assert_eq!(world.truth.guards.given.len(), 1);
    assert_eq!(world.answers(&id), 1);
}

/// A state of the chain comes also for a card that nobody has open any more, and nothing is offered twice.
#[test]
fn a_page_that_was_closed_meanwhile_knows_how_it_ended() {
    let mut world = computers(1);
    let id = world.opens_a_signed(0, 0, Sort::SavedKeys(1));
    world.manners.insert(0, Manner::Slow(5 * SECOND));
    world.allows();
    world.gives_the_finger();
    world.settle();
    world.show(View::Home);
    world.run(SECOND);
    world.open_approval(0, &id);
    world.run(SECOND);
    assert_eq!(*world.state(), State::AtTheVault(AtVault::Asking));
    world.show(View::Home);
    world.run(30 * SECOND);
    world.open_approval(0, &id);
    world.run(3 * SECOND);
    assert!(world.is_allowed_by_us());
}

// The prompt

/// Android's page takes the app out of the front, and that isn't leaving.
#[test]
fn while_the_prompt_is_open_the_app_counts_as_in_front() {
    let mut world = computers(1);
    let id = world.opens_a_signed(0, 0, Sort::FleetKey);
    world.allows();
    world.go_back();
    world.run(MINUTE);
    assert!(world.account, "the computers are still there");
    world.gives_the_finger();
    world.go_front();
    world.run(5 * SECOND);
    assert_eq!(world.answers(&id), 1);
}

#[test]
fn a_prompt_that_ends_without_a_signature_sends_nothing() {
    for answer in [Answer::Cancelled, Answer::Failed, Answer::Deleted] {
        let mut world = computers(1);
        let id = world.opens_a_signed(0, 0, Sort::SavedKeys(1));
        world.allows();
        world.answers_a_prompt(answer);
        world.run(5 * SECOND);
        assert_eq!(*world.state(), State::Open { without: None });
        assert_eq!(world.calls(APPROVE), Vec::<At>::new());
        assert_eq!(world.answers(&id), 0);
        // The person can do it again.
        world.allows_and_signs();
        assert!(world.is_allowed_by_us());
    }
}

/// Whoever unlocks the phone may be somebody else.
#[test]
fn nothing_leaves_after_the_phone_was_locked() {
    for sort in [Sort::SavedKeys(1), Sort::FleetKey] {
        // With the prompt open.
        let mut world = computers(1);
        let id = world.opens_a_signed(0, 0, sort);
        world.allows();
        world.lock();
        world.run(5 * SECOND);
        assert_eq!(world.screens.prompts, [], "it's taken back");
        assert_eq!(*world.state(), State::Open { without: None });

        // Just after the finger, before anything has gone out.
        world.allows();
        world.storage_hangs = true;
        world.gives_the_finger();
        world.settle();
        world.lock();
        world.settle();
        world.storage_hangs = false;
        world.run(20 * SECOND);
        assert_eq!(world.calls(APPROVE), Vec::<At>::new(), "{sort:?}");
        assert_eq!(world.answers(&id), 0, "{sort:?}");
        assert_eq!(world.approval().line, Some(Line::NotSent), "{sort:?}");
        world.end_core();
        assert_eq!(world.kept_yeses(), 0);
    }
}

/// The session is another one than at the tap, so what was signed doesn't count any more.
#[test]
fn a_session_that_breaks_during_the_prompt_ends_it() {
    let mut world = computers(1);
    let id = world.opens_a_signed(0, 0, Sort::Settings);
    world.allows();
    world.break_session(0, 0);
    world.run(10 * SECOND);
    assert_eq!(world.screens.prompts, []);
    let line = Some(Line::Signed(SignedLine::ChangedMeanwhile));
    assert_eq!(world.approval().line, line);
    assert_eq!(world.answers(&id), 0);
    world.allows_and_signs();
    assert_eq!(world.answers(&id), 1);
}

/// The computer has forgotten the key a moment before the yes arrives. It refuses that, and the no still works: it carries no
/// signature and needs no proof.
#[test]
fn a_no_works_right_after_a_refused_yes() {
    let mut world = computers(1);
    let id = world.opens_a_signed(0, 0, Sort::Automation(2, 0));
    let refuses = Manner::Refuses("elicitation_operator_required");
    world.manners.insert(0, refuses);
    world.allows_and_signs();
    assert_eq!(world.answers(&id), 0, "it was refused");
    assert!(!world.is_allowed_by_us());
    world.manners.remove(&0);
    // The computer has taken back its word about the app, so there's no yes in the next session either.
    world.takes_the_proof_back(0);
    world.break_session(0, 0);
    world.run(10 * SECOND);
    assert_eq!(world.why_not(), Some(NotHere::NotAccepted));
    world.tap_option("decline");
    world.run(5 * SECOND);
    assert_eq!(world.answers(&id), 1);
    let State::Settled(settled) = world.state() else {
        panic!("{:?}", world.approval())
    };
    assert!(matches!(settled.how, Ending::Declined(_)));
}

/// Android has thrown the key away. The phone makes another one and registers it, and nobody is asked for anything.
#[test]
fn a_key_that_is_gone_is_made_anew() {
    let mut world = computers(1);
    let id = world.opens_a_signed(0, 0, Sort::SavedKeys(1));
    let before = world.truth.guards.at(0).key.clone();
    world.allows();
    world.screens.approval_keys.clear();
    world.answers_a_prompt(Answer::Gone);
    world.run(10 * SECOND);
    let guard = world.truth.guards.at(0).clone();
    assert!(guard.key.is_some() && guard.key != before);
    assert_eq!(guard.at_the_vault, guard.key);
    assert_eq!(world.reason(), None);
    world.allows_and_signs();
    assert!(world.is_allowed_by_us());
    assert_eq!(world.answers(&id), 1);
}

// The clocks and the names

/// The time in what is signed is that of the computer whose vault checks it, and of no other.
#[test]
fn the_time_is_that_of_the_vaults_computer() {
    let mut world = World::new(2, 1);
    let hour = 60 * MINUTE;
    // Each has another clock, and neither agrees with the phone's.
    world.truth.guards.at(0).ahead = 3 * hour;
    world.truth.guards.at(1).ahead = -hour;
    world.open();
    world.run(5 * SECOND);
    // The clock is learned from what a computer says about its approvals.
    world.files_a_card(1, 1, Sort::FleetKey);
    world.files_a_card(0, 0, Sort::FleetKey);
    world.run(2 * SECOND);
    let id = world.opens_a_signed(0, 1, Sort::SavedKeys(1));
    world.allows();
    let message: Value = serde_json::from_slice(&world.screens.prompts[0].3).expect("JSON");
    let issued = message["issued_at_ms"].as_i64().expect("a time");
    let expected: Millis = world.real() - hour;
    assert!(
        (expected - issued).abs() < 5 * SECOND,
        "{issued} {expected}"
    );
    world.gives_the_finger();
    world.run(5 * SECOND);
    assert!(world.is_allowed_by_us(), "{:?}", world.approval());
    assert_eq!(world.answers(&id), 1);
}

/// The hour begins with the yes, by the clock of the computer. When that clock was set meanwhile, the computer refuses the time and says
/// its own, the card stays, and the next yes goes by that one.
#[test]
fn an_hour_begins_with_the_yes_by_the_clock_of_the_computer() {
    // A clock that was set back, and one that was set forward by more than the hour. The last one stays as it is.
    for (moves, refused) in [
        (-20 * MINUTE, &["signed_ahead"][..]),
        (90 * MINUTE, &["hour_over"]),
        (0, &[]),
    ] {
        let mut world = World::new(1, 1);
        world.truth.guards.at(0).ahead = 3 * 60 * MINUTE;
        world.open();
        world.run(5 * SECOND);
        let id = world.opens_a_signed(0, 0, Sort::KeyForAnHour);
        // Long enough that a clock that goes back is still later than the card.
        world.run(30 * MINUTE);
        let page = world.approval();
        let signed = page.signed.as_ref().expect("it's a signed one");
        let hour = (signed.lengths.iter()).find(|its| its.lasts == Some(Lasts::HourFromNow));
        let (version, length) = (page.version, hour.expect("it's offered").id.clone());
        world.on_approval(OnApproval::Length { version, length });
        world.run(SECOND);

        world.truth.guards.at(0).ahead += moves;
        for _ in refused {
            world.allows_and_signs();
            assert_eq!(world.answers(&id), 0, "{moves}");
            let page = world.approval();
            assert_eq!(page.state, State::Open { without: None }, "{moves}");
            assert_eq!(page.line, Some(Line::NotAnswered), "{moves}");
        }
        world.allows_and_signs();
        assert!(world.is_allowed_by_us(), "{moves}: {:?}", world.approval());
        assert_eq!(world.answers(&id), 1);
        assert_eq!(world.truth.guards.refusals, refused);
    }
}

#[test]
fn a_vault_on_a_computer_that_is_not_paired_or_not_there() {
    let mut world = World::new(2, 1);
    world.membership = member_of([0]);
    world.open();
    world.run(5 * SECOND);
    world.opens_a_signed(0, 1, Sort::SavedKeys(1));
    assert_eq!(world.why_not(), Some(NotHere::VaultIsElsewhere));

    let mut world = computers(2);
    world.vanish(1, 0);
    world.run(2 * MINUTE);
    let id = world.opens_a_signed(0, 1, Sort::SavedKeys(1));
    assert_eq!(world.why_not(), Some(NotHere::VaultIsAway));
    world.come_back(1);
    world.run(20 * SECOND);
    assert_eq!(world.reason(), None);
    world.allows_and_signs();
    assert_eq!(world.answers(&id), 1);
}

/// The computer that a permission counts on is named as this phone names it.
#[test]
fn the_facts_have_the_phones_own_names() {
    let mut world = computers(1);
    world.opens_a_signed(0, 0, Sort::Automation(1, 0));
    let signed = world.approval().signed.clone().expect("a signed card");
    assert_eq!(signed.only_no, []);
    let Some(Facts::Install(install)) = signed.facts.as_deref() else {
        panic!("an automation")
    };
    let computer = install.automation.computer.as_ref().expect("it names one");
    assert_eq!(computer.name.as_deref(), Some("computer 0"));
}

/// The Fonso that asks has the name that the phone's own lists have for it. One that is in none of them stands there with its id.
#[test]
fn a_fonso_that_asks_has_the_phones_own_name() {
    let mut world = computers(1);
    world.opens_a_signed(0, 0, Sort::FleetKey);
    let who = |world: &World| match &world.approval().who {
        Some(Who::Fonso(fonso)) => fonso.clone(),
        other => panic!("{other:?}"),
    };
    let known = who(&world);
    let name = world.truth.fonsos[&known.id].name.clone();
    assert_eq!((known.name, known.needs_id), (Some(name), false));

    world.truth.guards.real = world.real();
    let stranger = "agent_that_nobody_lists";
    let id = world.truth.file_signed(0, 0, stranger, Sort::FleetKey);
    world.tell_truth();
    world.run(SECOND);
    world.open_approval(0, &id);
    world.run(5 * SECOND);
    let unknown = who(&world);
    assert_eq!((&*unknown.id, unknown.needs_id), (stranger, true));
}

/// The bell, the page and the prompt say what is signed, and never a word that a card only brings along.
#[test]
fn no_unsigned_word_reaches_a_row_or_a_page() {
    let mut world = computers(1);
    for sort in [
        Sort::SavedKeys(2),
        Sort::FleetKey,
        Sort::Access,
        Sort::Settings,
        Sort::Automation(2, 1),
    ] {
        world.show(View::Bell);
        let id = world.files_a_card(0, 0, sort);
        world.run(2 * SECOND);
        let rows = &world.screens.bell.rows;
        assert!(!rows.is_empty());
        assert!(!is_unsigned(&format!("{rows:?}")), "{sort:?}: {rows:?}");
        world.open_approval(0, &id);
        world.run(3 * SECOND);
        // An automation may say something about itself. That stands apart on the page, and it isn't among these.
        let mut page = world.approval().clone();
        if let Some(signed) = &mut page.signed {
            signed.says_itself = None;
        }
        assert!(!is_unsigned(&shown(&page)), "{sort:?}: {page:?}");
    }
}

/// The signature itself is a permission together with its bytes. So neither gets into the record.
#[test]
fn no_signature_gets_into_the_record() {
    let mut world = computers(1);
    world.opens_a_signed(0, 0, Sort::SavedKeys(1));
    world.allows_and_signs();
    let bytes = world.truth.guards.given[0].bytes.clone();
    let notes = format!("{:?}", world.notes.lock().expect("nobody panics with it"));
    assert!(!notes.contains(&digest(&bytes)) && !notes.contains("signature"));
}

/// Two taps, and Android still thinks about the first: there's one prompt, and one answer.
#[test]
fn a_second_tap_changes_nothing() {
    let mut world = computers(1);
    let id = world.opens_a_signed(0, 0, Sort::SavedKeys(1));
    world.allows();
    // The button stands still while the phone signs, so there's one to tap.
    world.taps_yes();
    world.run(SECOND);
    assert_eq!(world.screens.prompts.len(), 1);
    world.gives_the_finger();
    world.run(5 * SECOND);
    assert_eq!((world.calls(APPROVE).len(), world.answers(&id)), (1, 1));
}

/// A vault that has forgotten the phone hears of it once more, and then gets the same bytes.
#[test]
fn a_vault_that_does_not_know_the_phone_any_more() {
    let mut world = computers(1);
    let id = world.opens_a_signed(0, 0, Sort::SavedKeys(1));
    world.truth.guards.at(0).at_the_vault = None;
    world.allows_and_signs();
    assert_eq!(world.calls(AT_THE_VAULT), [0, 0]);
    assert_eq!(world.calls(APPROVE), [0, 0]);
    assert!(world.is_allowed_by_us());
    assert_eq!(world.answers(&id), 1);
}

/// Android has signed something else. The phone finds it out before anything leaves.
#[test]
fn a_wrong_signature_stays_here() {
    let mut world = computers(1);
    world.opens_a_signed(0, 0, Sort::SavedKeys(1));
    world.allows();
    let (number, ..) = world.screens.prompts.remove(0);
    let wrong = world.screens.sign(
        &world.screens.approval_keys.first().cloned().expect("a key"),
        b"something else",
    );
    world.command(Kind::Answer(number, Answer::Signed(wrong)));
    world.run(5 * SECOND);
    let line = Some(Line::Signed(SignedLine::WrongSignature));
    assert_eq!(world.approval().line, line);
    assert_eq!(world.calls(APPROVE), Vec::<At>::new());
}

// Several things with one signature

impl World {
    /// A computer that wasn't updated yet, or was just now. No notice comes for either.
    fn is_old(&mut self, at: At, is_old: bool) {
        self.truth.guards.at(at).is_old = is_old;
        self.tell_truth();
    }

    fn reads_of_a_card(&self) -> u32 {
        let its = self.tally.looks.get("consent.get");
        its.copied().unwrap_or_default()
    }
}

/// However many permissions a card has, the person is asked once and one answer goes out, and each permission is on the page.
#[test]
fn several_permissions_take_one_check() {
    for count in [2, 32] {
        let mut world = computers(1);
        let id = world.opens_a_signed(0, 0, Sort::Permissions(count));
        let page = world.approval();
        let facts = page.signed.as_ref().and_then(|signed| signed.facts.clone());
        let Some(Facts::Permissions(all)) = facts.as_deref() else {
            panic!("{page:?}")
        };
        assert_eq!(all.len(), count);
        world.allows();
        assert_eq!(
            world.screens.prompts[0].2,
            Prompt::Card(CardPrompt::Permission)
        );
        world.gives_the_finger();
        world.run(5 * SECOND);
        assert!(world.is_allowed_by_us(), "{:?}", world.state());
        assert_eq!(world.answers(&id), 1);
        assert_eq!(world.truth.guards.given.len(), 1);
    }
}

/// The page says before the tap that the computer has to be updated, and the no works. After the update nobody tells the phone, so
/// the card is read when the app comes to the front, and the yes is there by itself.
#[test]
fn a_computer_that_takes_no_list_is_named_until_it_was_updated() {
    let mut world = computers(1);
    world.is_old(0, true);
    world.opens_a_signed(0, 0, Sort::Permissions(3));
    assert_eq!(world.reason(), Some(NoYes::ComputerTooOld));
    assert!(!world.taps_yes());
    world.is_old(0, false);
    world.run(MINUTE);
    assert_eq!(world.reason(), Some(NoYes::ComputerTooOld), "nobody told");
    let before = world.reads_of_a_card();
    world.go_back();
    world.run(SECOND);
    world.go_front();
    world.run(5 * SECOND);
    assert!(world.reads_of_a_card() > before);
    assert_eq!(
        (world.reason(), world.approval().line.clone()),
        (None, None)
    );
    world.allows_and_signs();
    assert!(world.is_allowed_by_us());

    // One thing needs no list, however old the computer is.
    let mut world = computers(1);
    world.is_old(0, true);
    world.opens_a_signed(0, 0, Sort::Automation(1, 0));
    world.allows_and_signs();
    assert!(world.is_allowed_by_us());

    // The no needs nothing.
    let id = world.opens_a_signed(0, 0, Sort::Permissions(2));
    world.tap_option("decline");
    world.run(5 * SECOND);
    assert_eq!(world.answers(&id), 1);
}

/// The card is read when its page is opened. What the list has said of it can be older than the update.
#[test]
fn a_card_is_read_when_it_is_opened() {
    let mut world = computers(1);
    world.is_old(0, true);
    let id = world.files_a_card(0, 0, Sort::Permissions(2));
    world.run(5 * SECOND);
    world.is_old(0, false);
    let before = world.reads_of_a_card();
    world.open_approval(0, &id);
    world.run(5 * SECOND);
    assert_eq!(world.reads_of_a_card(), before + 1);
    assert_eq!(world.reason(), None);
}

/// The vault has to take the list, too.
#[test]
fn a_vault_that_takes_no_list_leaves_the_no() {
    let mut world = computers(2);
    world.is_old(1, true);
    world.opens_a_signed(1, 1, Sort::Automation(2, 1));
    assert_eq!(world.reason(), Some(NoYes::ComputerTooOld));
    // Without permissions beside them all requests are one thing.
    world.opens_a_signed(0, 1, Sort::Automation(0, 2));
    assert_eq!(world.reason(), None);
}

/// A refusal brings the card along without the word. The page goes on with what the last reading has said, and the next one says
/// what is so now.
#[test]
fn the_card_in_a_reply_says_nothing_about_lists() {
    let mut world = computers(1);
    let id = world.opens_a_signed(0, 0, Sort::Permissions(2));
    world.is_old(0, true);
    world.allows_and_signs();
    assert_eq!(world.answers(&id), 0, "it was refused");
    assert_eq!(world.reason(), None);
    world.on_approval(OnApproval::LookAgain);
    world.run(5 * SECOND);
    assert_eq!(world.reason(), Some(NoYes::ComputerTooOld));
}

/// The person has the finger over the sensor, and the computer says that it doesn't take this any more. The prompt goes, and
/// nothing leaves.
#[test]
fn a_computer_that_stops_taking_lists_ends_the_prompt() {
    let mut world = computers(1);
    let id = world.opens_a_signed(0, 0, Sort::Permissions(2));
    world.allows();
    world.is_old(0, true);
    world.on_approval(OnApproval::LookAgain);
    world.run(5 * SECOND);
    assert!(world.screens.prompts.is_empty());
    assert_eq!(world.reason(), Some(NoYes::ComputerTooOld));
    let line = Some(Line::Signed(SignedLine::ChangedMeanwhile));
    assert_eq!(world.approval().line, line);
    assert_eq!(world.answers(&id), 0);
}

// Leaving with a yes on its way

impl World {
    /// How many approvals the question names that comes before signing out or removing a computer. It's closed again.
    fn would_lose(&mut self, computer: Option<At>) -> usize {
        let step = |world: &mut Self, step: OnLeaving| {
            match computer {
                Some(at) => world.command_at(at, Kind::Unpair(step)),
                None => world.command(Kind::Leave(step)),
            };
            world.settle();
        };
        step(self, OnLeaving::Ask);
        let app = self.screens.app.as_ref().expect("the first page");
        let facts = app.leaving.as_ref().expect("it asks");
        let count = facts.lost.approvals;
        step(self, OnLeaving::Keep);
        count
    }
}

/// Whoever leaves hears how many approvals are on their way, as long as the vault hasn't answered or the card hasn't heard it.
#[test]
fn leaving_names_the_approvals_on_their_way() {
    let mut world = computers(3);
    let all = |world: &mut World| {
        [None, Some(0), Some(1), Some(2)].map(|computer| world.would_lose(computer))
    };
    // The vault has it, and nobody knows what it has made of it. Neither of the two computers can be missing.
    world.opens_a_signed(0, 1, Sort::Automation(0, 1));
    assert_eq!(all(&mut world), [0; 4]);
    world.allows();
    assert_eq!(all(&mut world), [0; 4], "the person hasn't signed yet");
    world.manners.insert(1, Manner::LosesTheAnswer);
    world.gives_the_finger();
    world.run(25 * SECOND);
    assert_eq!(*world.state(), State::AtTheVault(AtVault::Unsure));
    assert_eq!(all(&mut world), [1, 1, 1, 0]);
    // The vault has allowed it, and its card can't hear it.
    world.vanish(0, 0);
    world.manners.clear();
    world.run(MINUTE);
    assert_eq!(*world.state(), State::AtTheVault(AtVault::Telling));
    assert_eq!(all(&mut world), [1, 1, 1, 0]);
    world.come_back(0);
    world.run(MINUTE);
    assert!(world.is_allowed_by_us());
    assert_eq!(all(&mut world), [0; 4]);
}

/// Whether an approval counts is decided at the computers. A phone that was removed meanwhile can only say that nobody knows.
#[test]
fn an_approval_on_its_way_isnt_known_after_a_removal() {
    let mut world = computers(3);
    world.opens_a_signed(0, 1, Sort::Automation(0, 1));
    world.allows();
    world.manners.insert(1, Manner::LosesTheAnswer);
    world.gives_the_finger();
    world.run(25 * SECOND);
    assert_eq!(*world.state(), State::AtTheVault(AtVault::Unsure));
    world.report(Report::AccountEnded(AccountEnd::DeviceRemoved));
    world.run(SECOND);
    let app = world.screens.app.as_ref().expect("the first page");
    let told = app.signed_out.expect("the person has to know");
    assert_eq!((told.posts, told.changes), (0, 1));
}

/// One that joins while the question is on the screen is named before anything goes.
#[test]
fn a_yes_that_is_given_meanwhile_stops_the_leaving() {
    let mut world = computers(1);
    world.opens_a_signed(0, 0, Sort::SavedKeys(1));
    world.allows();
    world.command_at(0, Kind::Unpair(OnLeaving::Ask));
    world.settle();
    world.manners.insert(0, Manner::LosesTheAnswer);
    world.gives_the_finger();
    world.run(SECOND);
    let id = world.command_at(0, Kind::Unpair(OnLeaving::Yes));
    world.settle();
    let end = world.screens.ends.get(&id);
    assert_eq!(end, Some(&End::Refused(Refused::Changed)));
    let app = world.screens.app.as_ref().expect("the first page");
    let asks = app
        .leaving
        .as_ref()
        .map(|its| (&its.step, its.lost.approvals));
    assert_eq!(asks, Some((&LeavingStep::Asks, 1)));
}
