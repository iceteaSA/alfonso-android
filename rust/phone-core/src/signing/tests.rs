use p256::ecdsa::{Signature, SigningKey, signature::Signer as _};
use phone_approval::{NotHere, SecondKey, SigningHere};
use phone_changes::Answer;
use serde_json::{Value, json};

use super::*;
use crate::driver::UnknownCause;

const NOW: Millis = 1_000_000;
const HOME: Number = 1;
const STUDIO: Number = 2;
const PAIRING: &str = "11111111111111111111111111111111";

fn name(number: Number) -> String {
    format!("{number:064x}")
}

/// A point that is really on the curve. Nobody signs anything here.
fn own_key(is_other: bool) -> OwnKey {
    let hex = "046b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296\
               4fe342e2fe1a7f9b8ee7eb4a7c0f9e162bce33576b315ececbb6406837bf51f5";
    let byte = |at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap();
    let mut bytes: [u8; 65] = std::array::from_fn(|place| byte(2 * place));
    if is_other {
        // The point on the other side of the curve: the prime less its second half.
        let prime = "ffffffff00000001000000000000000000000000ffffffffffffffffffffffff";
        let mut borrow = 0;
        for place in (0..32).rev() {
            let digit = i32::from(u8::from_str_radix(&prime[2 * place..][..2], 16).unwrap());
            let left = digit - i32::from(bytes[33 + place]) - borrow;
            borrow = i32::from(left < 0);
            bytes[33 + place] = u8::try_from(left.rem_euclid(256)).unwrap();
        }
    }
    OwnKey {
        public: PublicKey::new(&bytes).unwrap(),
        bytes,
        chain: vec![vec![1], vec![2]],
    }
}

fn ran(body: &Value) -> ChangeEnd {
    ChangeEnd::Ran(Answer::Body(body.to_string().into_bytes()))
}

fn refused(code: &str, detail: Option<Value>) -> ChangeEnd {
    ChangeEnd::Ran(Answer::Refused {
        code: code.to_owned(),
        detail: detail.map(|detail| detail.to_string().into_bytes()),
        message: None,
    })
}

fn at_the_vault_is(code: &str, class: &str) -> ChangeEnd {
    ran(&json!({"error": {"code": code, "class": class}}))
}

struct Bench {
    signers: Signers,
    now: Millis,
    /// What the last look at it has brought.
    does: Vec<Does>,
}

impl Bench {
    /// The key and both computers are there, and nothing was asked yet.
    fn new() -> Self {
        let mut signers = Signers::new();
        signers.is_wanted(true);
        signers.is_called(Some(PAIRING.to_owned()));
        signers.key_is(KeySaid::There(Box::new(own_key(false))), NOW);
        signers.deposit_key(Some([7; 32]));
        let mut bench = Self {
            signers,
            now: NOW,
            does: Vec::new(),
        };
        for number in [HOME, STUDIO] {
            bench.session(number);
        }
        bench
    }

    fn session(&mut self, number: Number) {
        let key = ComputerKey::from(name(number).as_str());
        self.signers.session_up(number, key, self.now);
        self.signers.proof(number, true, self.now);
    }

    fn goes_on(&mut self) -> &[Does] {
        self.does = self.signers.go_on(self.now);
        &self.does
    }

    fn waits(&mut self, span: Millis) {
        self.now += span;
        self.goes_on();
    }

    /// The run of the look at this computer.
    fn look(&self, number: Number) -> Option<Run> {
        self.does.iter().find_map(|does| match does {
            Does::Look(its, run, _) if *its == number => Some(*run),
            _ => None,
        })
    }

    fn change(&self, number: Number, at: Where) -> Option<Run> {
        self.does.iter().find_map(|does| match does {
            Does::Change(its, run, place, ..) if (*its, *place) == (number, at) => Some(*run),
            _ => None,
        })
    }

    fn says(&mut self, number: Number, run: Run, state: &str, key: Option<&OwnKey>) {
        let body = status(number, state, key).to_string().into_bytes();
        self.signers
            .looked(number, run, read_status(Some(Answer::Body(body))), self.now);
        self.goes_on();
    }

    fn ends(&mut self, number: Number, run: Run, at: Where, end: &ChangeEnd) {
        self.signers.registered(number, run, at, end, self.now);
        self.goes_on();
    }

    /// The computer has the key, and its vault is being told.
    fn is_known_at(&mut self, number: Number) -> Run {
        let run = self.look(number).expect("a look");
        self.says(number, run, "registered", Some(&own_key(false)));
        self.change(number, Where::Vault).expect("the vault")
    }

    fn here(&self, vault: VaultAt) -> SigningHere {
        self.signers.here(HOME, vault, false)
    }
}

fn status(number: Number, state: &str, key: Option<&OwnKey>) -> Value {
    let mut says = json!({
        "state": state, "computer": name(number), "device_fingerprint": PAIRING,
        "pairing_id": "pairing:1",
    });
    if let Some(key) = key {
        says["fingerprint"] = json!(key.public.fingerprint().as_str());
    }
    says
}

fn at(number: Number) -> VaultAt {
    VaultAt::Computer {
        number,
        is_connecting: false,
    }
}

fn not(why: NotHere) -> SigningHere {
    SigningHere::Not(why)
}

fn is_ready(here: &SigningHere) -> bool {
    matches!(here, SigningHere::Ready(_))
}

/// Without the word of the computer about the app, nobody is asked. A computer that never says it doesn't know the question.
#[test]
fn nothing_is_asked_before_the_app_is_proven() {
    let mut bench = Bench::new();
    let key = ComputerKey::from(name(HOME).as_str());
    bench.signers.session_up(HOME, key, NOW);
    bench.goes_on();
    assert_eq!(bench.look(HOME), None);
    assert_eq!(bench.here(VaultAt::Nowhere), not(NotHere::Preparing));
    bench.waits(PROOF);
    assert_eq!(bench.here(VaultAt::Nowhere), not(NotHere::NotAccepted));
    // Its word comes all the same.
    bench.signers.proof(HOME, true, bench.now);
    bench.goes_on();
    assert!(bench.look(HOME).is_some());
    assert_eq!(bench.here(VaultAt::Nowhere), not(NotHere::Preparing));
}

#[test]
fn a_look_is_made_once_and_leads_to_the_vault() {
    let mut bench = Bench::new();
    bench.goes_on();
    assert!(bench.look(HOME).is_some() && bench.look(STUDIO).is_some());
    let does = std::mem::take(&mut bench.does);
    assert_eq!(bench.goes_on(), [], "it's asked once");
    bench.does = does;
    let run = bench.is_known_at(HOME);
    assert!(is_ready(&bench.here(VaultAt::Nowhere)));
    assert_eq!(bench.here(at(HOME)), not(NotHere::Preparing));
    let stored = ran(&json!({"status": "already_stored"}));
    bench.ends(HOME, run, Where::Vault, &stored);
    assert!(is_ready(&bench.here(at(HOME))));
}

/// Each signature names only what belongs to it, so that nothing else ends it when it changes.
#[test]
fn a_signer_has_the_facts_of_the_computer_that_checks() {
    let mut bench = Bench::new();
    bench.goes_on();
    let run = bench.look(STUDIO).unwrap();
    bench.is_known_at(HOME);
    let SigningHere::Ready(alone) = bench.here(VaultAt::Nowhere) else {
        panic!("it's known there")
    };
    assert!(alone.session.is_some() && alone.pairing.is_none());
    bench.says(STUDIO, run, "registered", Some(&own_key(false)));
    let vault = bench.change(STUDIO, Where::Vault).unwrap();
    let stored = ran(&json!({"status": "stored"}));
    bench.ends(STUDIO, vault, Where::Vault, &stored);
    let SigningHere::Ready(first) = bench.here(at(STUDIO)) else {
        panic!("it's known there")
    };
    assert!(first.session.is_none() && first.pairing.is_some());
}

/// An answer that speaks of another computer or of another phone is no answer, whatever it says about the key.
#[test]
fn facts_of_somebody_else_are_not_taken() {
    for (member, value) in [
        ("computer", name(STUDIO)),
        (
            "device_fingerprint",
            "22222222222222222222222222222222".into(),
        ),
        ("pairing_id", "with a space".into()),
    ] {
        let mut bench = Bench::new();
        bench.goes_on();
        let run = bench.look(HOME).unwrap();
        let mut says = status(HOME, "registered", Some(&own_key(false)));
        says[member] = json!(value);
        let body = says.to_string().into_bytes();
        let now = bench.now;
        let answer = Some(Answer::Body(body));
        bench.signers.looked(HOME, run, read_status(answer), now);
        bench.goes_on();
        assert_eq!(bench.change(HOME, Where::Vault), None, "{member}");
        assert_eq!(bench.here(VaultAt::Nowhere), not(NotHere::NotAccepted));
    }
}

/// What was asked in the last session or for the last key says nothing about this one.
#[test]
fn a_late_answer_counts_for_nothing() {
    let mut bench = Bench::new();
    bench.goes_on();
    let old = bench.look(HOME).unwrap();
    bench.signers.session_down(HOME);
    assert_eq!(bench.here(VaultAt::Nowhere), not(NotHere::Preparing));
    bench.session(HOME);
    bench.goes_on();
    bench.says(HOME, old, "registered", Some(&own_key(false)));
    assert_eq!(bench.here(VaultAt::Nowhere), not(NotHere::Preparing));

    let mut bench = Bench::new();
    bench.goes_on();
    let vault = bench.is_known_at(HOME);
    let other = KeySaid::There(Box::new(own_key(true)));
    bench.signers.key_is(other, bench.now);
    bench.goes_on();
    let stored = ran(&json!({"status": "stored"}));
    let does = std::mem::take(&mut bench.does);
    bench.ends(HOME, vault, Where::Vault, &stored);
    assert_eq!(bench.here(VaultAt::Nowhere), not(NotHere::Preparing));
    // The computer still has the old one, so the new one takes its place.
    bench.does = does;
    let run = bench.look(HOME).unwrap();
    bench.says(HOME, run, "registered", Some(&own_key(false)));
    assert!(bench.change(HOME, Where::Computer).is_some());
}

/// Each answer of the vault, and what the page says then. The left one is what it says while the phone tries again.
#[test]
fn what_the_vault_says_becomes_a_reason() {
    for (end, why) in [
        (
            at_the_vault_is("not_found", "permanent"),
            NotHere::VaultTakesNoPhones,
        ),
        (
            at_the_vault_is("phone_access_off", "permanent"),
            NotHere::VaultTakesNoPhones,
        ),
        (
            at_the_vault_is("phone_key_conflict", "permanent"),
            NotHere::VaultRefusesThisPhone,
        ),
        (
            at_the_vault_is("phone_not_attested", "permanent"),
            NotHere::VaultRefusesThisPhone,
        ),
        (
            at_the_vault_is("a_new_code", "permanent"),
            NotHere::VaultRefusesThisPhone,
        ),
        (
            ChangeEnd::DidNotRun(NotRun::NotOffered),
            NotHere::VaultRefusesThisPhone,
        ),
        (
            at_the_vault_is("store_error", "transient"),
            NotHere::Preparing,
        ),
        (
            ChangeEnd::Unknown(UnknownCause::ConnectionEnded),
            NotHere::Preparing,
        ),
    ] {
        let mut bench = Bench::new();
        bench.goes_on();
        let run = bench.is_known_at(HOME);
        bench.ends(HOME, run, Where::Vault, &end);
        assert_eq!(bench.here(at(HOME)), not(why), "{end:?}");
        assert!(is_ready(&bench.here(VaultAt::Nowhere)), "the card's part");
    }
}

/// Without an answer it's tried three times, and then only when somebody looks at a card that needs it.
/// A page waits for the word of the vault, and every such wait has an end, also when the computer takes its word about the app back.
#[test]
fn a_registration_for_a_page_ends_once() {
    let ends = |does: &[Does]| {
        let its = does.iter().filter_map(|does| match does {
            Does::RegisteredForAFeature(number, end) => Some((*number, end.clone())),
            _ => None,
        });
        its.collect::<Vec<_>>()
    };
    let mut bench = Bench::new();
    bench.goes_on();
    // Nobody knows yet whether the computer has the key.
    bench.signers.registers_for_a_feature(HOME, bench.now);
    assert_eq!(ends(bench.goes_on()), [(HOME, Err(None))]);
    let mut bench = Bench::new();
    bench.goes_on();
    let run = bench.is_known_at(HOME);
    let stored = ran(&json!({"status": "stored"}));
    bench.ends(HOME, run, Where::Vault, &stored);
    assert_eq!(ends(&bench.does), []);

    bench.signers.registers_for_a_feature(HOME, bench.now);
    assert_eq!(ends(bench.goes_on()), []);
    let run = bench.change(HOME, Where::Vault).expect("the vault");
    bench.ends(HOME, run, Where::Vault, &stored);
    assert_eq!(ends(&bench.does), [(HOME, Ok(()))]);

    bench.signers.registers_for_a_feature(HOME, bench.now);
    bench.goes_on();
    let no = at_the_vault_is("phone_access_off", "permanent");
    let run = bench.change(HOME, Where::Vault).expect("the vault");
    bench.ends(HOME, run, Where::Vault, &no);
    let code = Some("phone_access_off".to_owned());
    assert_eq!(ends(&bench.does), [(HOME, Err(code))]);

    bench.signers.registers_for_a_feature(HOME, bench.now);
    bench.goes_on();
    bench.signers.proof(HOME, false, bench.now);
    assert_eq!(ends(bench.goes_on()), [(HOME, Err(None))]);
}

#[test]
fn an_answer_that_never_comes_is_asked_for_a_few_times() {
    let mut bench = Bench::new();
    bench.goes_on();
    let run = bench.is_known_at(HOME);
    for pause in [PAUSE, 2 * PAUSE] {
        bench.ends(
            HOME,
            run,
            Where::Vault,
            &ChangeEnd::Unknown(UnknownCause::ConnectionEnded),
        );
        assert_eq!(bench.change(HOME, Where::Vault), None);
        bench.waits(pause);
        assert!(bench.change(HOME, Where::Vault).is_some());
    }
    bench.ends(
        HOME,
        run,
        Where::Vault,
        &ChangeEnd::Unknown(UnknownCause::ConnectionEnded),
    );
    assert_eq!(bench.here(at(HOME)), not(NotHere::VaultIsAway));
    bench.waits(60 * PAUSE_WITH_A_CARD);
    assert_eq!(bench.change(HOME, Where::Vault), None);
    bench.signers.is_needed_at([HOME].into());
    bench.signers.a_card_was_opened(bench.now);
    bench.goes_on();
    assert!(bench.change(HOME, Where::Vault).is_some());
}

/// The vault asks its computer for the key. If it isn't there, the phone looks once more, and not for ever.
#[test]
fn a_key_that_the_vault_does_not_find_is_looked_for_once_more() {
    let unproven = at_the_vault_is("approval_key_unproven", "permanent");
    let mut bench = Bench::new();
    bench.goes_on();
    let run = bench.is_known_at(HOME);
    bench.ends(HOME, run, Where::Vault, &unproven);
    let run = bench.look(HOME).expect("a second look");
    bench.says(HOME, run, "none", None);
    let run = bench.change(HOME, Where::Computer).expect("the key again");
    let has_it = ran(&status(HOME, "registered", Some(&own_key(false))));
    bench.ends(HOME, run, Where::Computer, &has_it);
    let run = bench.change(HOME, Where::Vault).expect("the vault again");
    bench.ends(HOME, run, Where::Vault, &unproven);
    assert_eq!(bench.look(HOME), None);
    assert_eq!(bench.here(at(HOME)), not(NotHere::VaultRefusesThisPhone));
}

/// A refusal for good isn't tried again in the session, whatever the person opens. One that passes is.
#[test]
fn a_refused_key_is_not_sent_again() {
    let reason = json!({"reason": "revoked"});
    for (end, why, is_again) in [
        (
            refused("attestation_refused", Some(reason)),
            NotHere::NotAccepted,
            false,
        ),
        (
            refused("attestation_unavailable", None),
            NotHere::Preparing,
            true,
        ),
        (
            refused("attestation_required", None),
            NotHere::NotAccepted,
            true,
        ),
    ] {
        let mut bench = Bench::new();
        bench.goes_on();
        let run = bench.look(HOME).unwrap();
        bench.says(HOME, run, "none", None);
        let run = bench.change(HOME, Where::Computer).expect("the key");
        bench.ends(HOME, run, Where::Computer, &end);
        let note = bench.does.iter().find_map(|does| match does {
            Does::Refused(_, Where::Computer, code, reason) => Some((code.clone(), reason.clone())),
            _ => None,
        });
        let (code, reason) = note.expect("it's for the record");
        assert_eq!(reason.is_some(), code == "attestation_refused");
        assert_eq!(bench.here(VaultAt::Nowhere), not(why), "{code}");
        bench.signers.is_needed_at([HOME].into());
        bench.signers.a_card_was_opened(bench.now);
        bench.goes_on();
        assert_eq!(bench.look(HOME).is_some(), is_again, "{code}");
    }
}

/// Which reason counts when the vault is on another computer than the card.
#[test]
fn reasons_of_two_computers() {
    let mut bench = Bench::new();
    bench.goes_on();
    let on_studio = bench.look(STUDIO).unwrap();
    bench.is_known_at(HOME);
    assert_eq!(
        bench.here(VaultAt::Elsewhere),
        not(NotHere::VaultIsElsewhere)
    );
    bench.says(STUDIO, on_studio, "none", None);
    let run = bench.change(STUDIO, Where::Computer).unwrap();
    let no = refused("attestation_refused", None);
    bench.ends(STUDIO, run, Where::Computer, &no);
    assert_eq!(
        bench.here(at(STUDIO)),
        not(NotHere::NotAcceptedAtTheVault),
        "it isn't the card's computer that doesn't take the key"
    );
    bench.signers.session_down(STUDIO);
    assert_eq!(bench.here(at(STUDIO)), not(NotHere::VaultIsAway));
    let connecting = VaultAt::Computer {
        number: STUDIO,
        is_connecting: true,
    };
    assert_eq!(bench.here(connecting), not(NotHere::Preparing));

    // Both check a signature, and the card's computer doesn't know the key.
    let mut bench = Bench::new();
    bench.goes_on();
    let on_home = bench.look(HOME).unwrap();
    let run = bench.is_known_at(STUDIO);
    let stored = ran(&json!({"status": "stored"}));
    bench.ends(STUDIO, run, Where::Vault, &stored);
    assert!(is_ready(&bench.signers.here(HOME, at(STUDIO), false)));
    let both = bench.signers.here(HOME, at(STUDIO), true);
    assert_eq!(both, not(NotHere::Preparing));
    bench.says(HOME, on_home, "registered", Some(&own_key(false)));
    assert!(is_ready(&bench.signers.here(HOME, at(STUDIO), true)));
}

/// Nothing can be paired from another computer yet. The rule stands here for the day on which it can.
#[test]
fn a_vault_that_is_not_offered() {
    let pairing = Pairing::new(PAIRING).unwrap();
    let session = Session::new(&name(HOME), pairing.clone(), "pairing:1").unwrap();
    let facts = Facts { session, pairing };
    let phone = PAIRING.to_owned();
    assert_eq!(
        not_offered(true, Some(&facts)),
        NotHere::VaultWantsAWord { phone }
    );
    assert_eq!(
        not_offered(false, Some(&facts)),
        NotHere::VaultRefusesThisPhone
    );
}

// The clocks

#[test]
fn each_computer_has_a_clock_of_its_own() {
    let mut signers = Signers::new();
    assert_eq!(signers.clock(HOME), None);
    signers.time_is(HOME, 5_000, Some(900), 1_100);
    signers.time_is(STUDIO, 90_000, Some(900), 1_100);
    // It was said at some moment between the two, so it's wrong by a tenth of a second at most.
    assert_eq!(signers.clock(HOME), Some(4_000));
    assert_eq!(signers.clock(STUDIO), Some(89_000));
    // A session that ends doesn't stop a clock, but the pairing takes it along.
    signers.session_down(HOME);
    assert_eq!(signers.clock(HOME), Some(4_000));
    signers.unpaired(HOME);
    assert_eq!(signers.clock(HOME), None);
}

/// A slow answer says less than a quick one, and never makes it worse.
#[test]
fn a_slow_answer_does_not_spoil_the_clock() {
    let mut signers = Signers::new();
    signers.time_is(HOME, 5_000, Some(990), 1_010);
    let quick = signers.clock(HOME);
    signers.time_is(HOME, 14_000, Some(2_000), 30_000);
    assert_eq!(signers.clock(HOME), quick);
    // A notice that has waited in the phone for an hour, too.
    signers.time_is(HOME, 15_000, None, 3_600_000);
    assert_eq!(signers.clock(HOME), quick);
    // Somebody has set the clock of that computer. Then the newer word counts.
    signers.time_is(HOME, 9_000_000, Some(4_000_000), 4_000_100);
    assert_eq!(signers.clock(HOME), Some(4_999_950));
}

// The second key

fn tap_key(secret: u8) -> (SigningKey, OwnKey) {
    let mut bytes = [0; 32];
    bytes[31] = secret;
    let key = SigningKey::from_slice(&bytes).unwrap();
    let point = key.verifying_key().to_encoded_point(false);
    let bytes: [u8; 65] = point.as_bytes().try_into().unwrap();
    let own = OwnKey {
        public: PublicKey::new(&bytes).unwrap(),
        bytes,
        chain: vec![vec![1], vec![2]],
    };
    (key, own)
}

fn signs(key: &SigningKey, bytes: &[u8]) -> Vec<u8> {
    let signature: Signature = key.sign(bytes);
    signature.to_der().as_bytes().to_vec()
}

impl Bench {
    /// A card is open for which a tap would do, its computer takes second keys, and Android has made this one. Returns what it has to sign.
    fn has_made(key: &OwnKey) -> (Self, Vec<u8>) {
        let mut bench = Self::new();
        bench.signers.a_tap_would_do_at(Some(HOME));
        bench.goes_on();
        bench.is_known_at(HOME);
        let run = bench.does.iter().find_map(|does| match does {
            Does::LookForTheSecond(HOME, run, _) => Some(*run),
            _ => None,
        });
        let body = status(HOME, "none", None).to_string().into_bytes();
        let answer = Some(Answer::Body(body));
        let run = run.expect("it's asked whether it takes one");
        (bench.signers).second_was_looked_for(HOME, run, answer, bench.now);
        assert_eq!(bench.goes_on(), [Does::MakeTheSecond]);
        bench.signers.second_was_made(Some(key.clone()));
        let [Does::SignTheStatement(statement)] = bench.goes_on() else {
            panic!("{:?}", bench.does)
        };
        let statement = statement.clone();
        (bench, statement)
    }
}

/// Without its own signature no computer takes it, so no finger may be spent on it before that is there and right.
#[test]
fn a_second_key_is_offered_only_after_it_has_signed_its_statement() {
    let ((key, own), (another, _)) = (tap_key(2), tap_key(3));
    let (mut bench, statement) = Bench::has_made(&own);
    assert_eq!(bench.signers.second(HOME), SecondKey::Not);
    let right = signs(&key, &statement);
    bench.signers.second_has_signed(Some(&right));
    assert_eq!(
        bench.signers.second(HOME),
        SecondKey::New(own.public.clone())
    );

    for wrong in [
        None,
        Some(signs(&another, &statement)),
        Some(signs(&key, b"something else")),
    ] {
        let (mut bench, _) = Bench::has_made(&own);
        bench.signers.second_has_signed(wrong.as_deref());
        assert_eq!(bench.signers.second(HOME), SecondKey::Not);
        assert_eq!(bench.goes_on(), [], "not in a loop");
        // The next card tries it once more.
        bench.signers.a_card_was_opened(bench.now);
        assert!(bench.goes_on().contains(&Does::MakeTheSecond));
    }
}

/// The statement names the first key. With another one it's worth nothing, however far the second key has come.
#[test]
fn a_second_key_goes_when_another_first_key_is_there() {
    let (key, own) = tap_key(2);
    for has_signed in [false, true] {
        let (mut bench, statement) = Bench::has_made(&own);
        let right = signs(&key, &statement);
        if has_signed {
            bench.signers.second_has_signed(Some(&right));
        }
        let other = KeySaid::There(Box::new(own_key(true)));
        bench.signers.key_is(other, bench.now);
        assert!(bench.goes_on().contains(&Does::DeleteTheSecond));
        // Its signature comes too late.
        bench.signers.second_has_signed(Some(&right));
        assert_eq!(bench.signers.second(HOME), SecondKey::Not);
        assert!(
            !bench.goes_on().contains(&Does::MakeTheSecond),
            "it's going"
        );
    }
}
