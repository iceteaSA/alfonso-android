use phone_approval::phone_signed::{self, Place, ThisComputer, ToolRule, ToolTarget};
use phone_core::{Ask, Question, QuestionNumber};
use phone_feature::{Computer, NoCheck, TapGrant};
use serde_json::value::to_raw_value;

use super::*;
use crate::guards::Sort;
use crate::world::World;

const MACHINE: &str = "0000000000000000000000000000000a";
const AT: usize = 1;

fn tool_grant(by_tap: bool) -> TapGrant {
    // The reply comes from the rules-prepare-v1.2 tag in cortexkit/plexus. Only the unsigned signing hint changes.
    let fixture = include_str!("fixtures/prepare-tool.json");
    let sample: Value = serde_json::from_str(fixture).unwrap();
    let mut reply = sample["reply"]["result"].clone();
    if by_tap {
        reply["records"][0]["signing"] = "tap".into();
    }
    let place = Place {
        this_computer: ThisComputer::Known(MACHINE.to_owned()),
        ..Place::default()
    };
    let target = ToolTarget {
        package: "@example/plugin-mail",
        fonso: "agent_cedar",
        action: "save_note",
    };
    let rule = phone_signed::tool_rule(&to_raw_value(&reply).unwrap(), Some(target), &place);
    let ToolRule::Shared(grant) = rule.expect("a checked one-tool permission") else {
        panic!("the fixture has no shared permission");
    };
    assert_eq!(grant.takes_a_tap(), by_tap);
    TapGrant::new(grant)
}

struct FeatureTapWorld {
    world: World,
    diaries: Diaries,
    page: PageNumber,
}

impl FeatureTapWorld {
    fn new() -> Self {
        Self::with_computers(2)
    }

    fn with_computers(count: usize) -> Self {
        let diaries = Diaries::default();
        let its = diaries.clone();
        let mut world = World::new(count, 1);
        world.features = Arc::new(move || vec![Boxed::new(Puppet::<0>(its.clone()))]);
        world.truth.guards.is_everyday = true;
        // The first computer still files ordinary approval cards; the second corresponds to the fixture.
        for computer in &mut world.membership.computers[AT..] {
            computer.box_id = Some(MACHINE.into());
        }
        world.open();
        world.run(5 * SECOND);
        world.screens.holds_tap_signatures = true;
        let page = world.command(Kind::Feature(OnFeature::Open {
            feature: NAMES[0],
            what: Parcel::new("whose"),
        }));
        let mut this = Self {
            world,
            diaries,
            page,
        };
        this.on_top(Some(page));
        this.signed();
        this
    }

    fn computer(&self, at: usize) -> Computer {
        let diary = self.diaries[0].lock().unwrap();
        diary
            .facts
            .computer_with_key(&key_of(at).into())
            .unwrap()
            .clone()
    }

    fn signed(&self) -> Vec<(Number, SignEnd)> {
        let mut diary = self.diaries[0].lock().unwrap();
        std::mem::take(&mut diary.heard)
            .into_iter()
            .filter_map(|event| match event {
                Event::Signed(number, end) => Some((number, end)),
                _ => None,
            })
            .collect()
    }

    fn order(&mut self, order: Does<&'static str, &'static str>) {
        let orders: Orders = vec![order];
        self.world.command(Kind::Feature(OnFeature::Input(
            self.page,
            Parcel::new(orders),
        )));
        self.world.settle();
    }

    fn on_top(&mut self, page: Option<PageNumber>) {
        self.world.command(Kind::Feature(OnFeature::OnTop(page)));
        self.world.settle();
    }

    fn opens_approval(&mut self) {
        self.on_top(None);
        self.world.screens.holds_tap_signatures = false;
        self.world.opens_everyday(0);
        self.world.screens.holds_tap_signatures = true;
    }

    fn registers(&mut self) {
        self.world.tap_option("always");
        self.world.settle();
        self.world.gives_the_finger();
        self.world.run(3 * SECOND);
        self.world.show(View::Home);
        self.on_top(Some(self.page));
        assert!(
            self.computer(AT).tap_key.is_some(),
            "registered in this session"
        );
    }

    fn attempt(&mut self, number: u64, computer: &Computer, session: Session, grant: &TapGrant) {
        self.order(Does::SignByTap {
            number: Number(number),
            computer: computer.id,
            session,
            grant: grant.clone(),
        });
    }

    fn refuses(&mut self, number: u64, computer: &Computer, session: Session, grant: &TapGrant) {
        self.attempt(number, computer, session, grant);
        assert_eq!(
            self.signed(),
            [(Number(number), SignEnd::NotPossible(NoCheck::Other))]
        );
        assert!(self.world.screens.tap_signatures.is_empty());
        assert!(self.world.screens.prompts.is_empty());
    }

    fn question(&self) -> &Question {
        let [question] = self.world.screens.tap_signatures.as_slice() else {
            panic!("expected one tap signature question");
        };
        question
    }

    fn answer(&mut self, answer: Answer) {
        let number = self.question().number;
        self.world.screens.tap_signatures.clear();
        self.world.screens.answered.insert(number);
        self.late_answer(number, answer);
    }

    fn late_answer(&mut self, number: QuestionNumber, answer: Answer) {
        self.world.command(Kind::Answer(number, answer));
        self.world.settle();
    }
}

#[test]
fn feature_tap_signing_needs_an_unambiguous_computer_even_with_a_live_session() {
    let mut scene = FeatureTapWorld::with_computers(3);
    scene.opens_approval();
    scene.registers();
    let target = scene.computer(AT);
    let other = scene.computer(2);
    assert_ne!(target.key, other.key);
    assert_eq!(target.machine.as_deref(), Some(MACHINE));
    assert_eq!(target.machine, other.machine);
    scene.refuses(1, &target, target.session.unwrap(), &tool_grant(true));
}

#[test]
fn feature_tap_signing_requires_a_registered_key_and_an_eligible_live_grant() {
    let mut scene = FeatureTapWorld::new();
    let tap = tool_grant(true);
    let target = scene.computer(AT);
    let session = target.session.unwrap();
    assert!(matches!(target.signing, SigningHere::Ready(_)));
    assert!(target.tap_key.is_none());
    scene.refuses(1, &target, session, &tap);
    assert!(
        scene.world.screens.tap_keys.is_empty(),
        "the feature did not make a key"
    );

    scene.opens_approval();
    assert_eq!(scene.world.screens.tap_keys.len(), 1);
    assert!(
        scene
            .world
            .approval()
            .options
            .iter()
            .any(|offer| offer.then_a_tap_is_enough)
    );
    assert!(
        scene.computer(0).tap_key.is_none(),
        "a newly made key is only for approval cards"
    );
    assert!(scene.computer(AT).tap_key.is_none());
    scene.registers();
    let target = scene.computer(AT);
    assert_eq!(target.session, Some(session));
    assert_eq!(target.machine.as_deref(), Some(MACHINE));
    let other = scene.computer(0);
    let other_session = other.session.unwrap();
    assert!(other.tap_key.is_some(), "wrong machine, but registered");
    scene.refuses(2, &target, session, &tool_grant(false));
    scene.refuses(3, &target, other_session, &tap);
    scene.refuses(4, &other, other_session, &tap);

    assert!(
        target.clock_ahead.is_none(),
        "the phone supplies the time when the computer's clock is unknown"
    );
    let real = scene.world.real();
    scene.world.clock.set_real(1_801_000_000_000);
    scene.refuses(5, &target, session, &tap);
    scene.world.clock.set_real(real);
    scene.world.vanish(AT, 0);
    scene.world.run(SECOND);
    let gone = scene.computer(AT);
    assert_eq!((gone.session, gone.tap_key), (None, None));
    scene.refuses(6, &target, session, &tap);
}

#[test]
fn feature_tap_signing_rejects_an_expired_grant_even_if_the_phone_clock_lags() {
    let mut scene = FeatureTapWorld::new();
    scene.opens_approval();
    scene.registers();

    let tap = tool_grant(true);
    let grant = tap.grant();
    let deliver_until = grant.permission().records[0].deliver_until_ms;
    scene.world.truth.guards.at(AT).ahead = 1_000_000_000;
    scene.on_top(None);
    scene.world.opens_a_signed(AT, AT, Sort::FleetKey);
    scene.world.show(View::Home);
    scene.on_top(Some(scene.page));
    let target = scene.computer(AT);
    let session = target.session.unwrap();
    let ahead = target
        .clock_ahead
        .expect("the target computer reported its clock");
    let now = phone_signed::Now {
        ms: scene.world.real(),
        by: phone_signed::Clock::Phone,
    };
    assert!(
        phone_signed::sign_confirmations(
            std::slice::from_ref(grant),
            target.tap_key.as_ref().unwrap().fingerprint(),
            now
        )
        .is_ok()
    );
    assert!(scene.world.now().saturating_add(ahead) > deliver_until);
    scene.refuses(1, &target, session, &tap);
}

#[test]
fn feature_tap_signing_uses_confirmation_bytes_and_keeps_the_strong_key_on_loss() {
    let mut scene = FeatureTapWorld::new();
    scene.opens_approval();
    scene.registers();
    let target = scene.computer(AT);
    let session = target.session.unwrap();
    let second = target.tap_key.as_ref().unwrap();
    let tap = tool_grant(true);
    let order: Does<(), ()> = Does::SignByTap {
        number: Number(1),
        computer: target.id,
        session,
        grant: tap.clone(),
    };
    assert_eq!(format!("{:?}", tap), "TapGrant(..)");
    assert_eq!(
        format!("{order:?}"),
        format!(
            "SignByTap {{ number: Number(1), computer: {:?}, session: {session}, grant: TapGrant(..) }}",
            target.id,
        )
    );

    scene.attempt(1, &target, session, &tap);
    assert!(scene.signed().is_empty());
    assert!(scene.world.screens.prompts.is_empty());
    let Ask::SignByTap { key, message } = &scene.question().ask else {
        panic!("the second key was not asked");
    };
    let now = phone_signed::Now {
        ms: scene.world.real(),
        by: phone_signed::Clock::Phone,
    };
    let prepared = phone_signed::sign_confirmations(
        std::slice::from_ref(tap.grant()),
        second.fingerprint(),
        now,
    )
    .unwrap();
    assert_eq!(message, prepared.bytes());
    assert_eq!(
        phone_signed::PublicKey::new(&scene.world.screens.public_half(key)).as_ref(),
        Some(second)
    );
    let signature = scene.world.screens.sign(key, message);
    scene.answer(Answer::Signed(signature.clone()));
    assert_eq!(scene.signed(), [(Number(1), SignEnd::Signature(signature))]);

    scene.attempt(2, &target, session, &tap);
    scene.answer(Answer::Cancelled);
    assert_eq!(scene.signed(), [(Number(2), SignEnd::Cancelled)]);
    assert!(
        scene.world.screens.prompts.is_empty(),
        "refusal never falls back"
    );
    assert_eq!(scene.computer(AT).tap_key.as_ref(), Some(second));

    scene.attempt(3, &target, session, &tap);
    scene.answer(Answer::Gone);
    assert_eq!(scene.signed(), [(Number(3), SignEnd::KeyGone)]);
    let after_loss = scene.computer(AT);
    assert_eq!(after_loss.tap_key, None);
    assert_eq!(after_loss.signing, target.signing);
    scene.refuses(4, &target, session, &tap);
    scene.order(sign(5));
    let [(_, key, prompt, message)] = scene.world.screens.prompts.as_slice() else {
        panic!("expected the strong signer to prompt");
    };
    assert!(scene.world.screens.approval_keys.contains(key));
    assert_eq!(
        (prompt, message.as_slice()),
        (
            &Prompt::Feature(Sentence::ItsYou),
            b"exactly this".as_slice()
        )
    );
    scene
        .world
        .answers_a_prompt(Answer::Signed(b"strong signature".to_vec()));
    scene.world.settle();
    assert_eq!(
        scene.signed(),
        [(Number(5), SignEnd::Signature(b"strong signature".to_vec()))]
    );
}

#[test]
fn feature_tap_signing_uses_prompt_admission_and_ignores_forgotten_answers() {
    let mut scene = FeatureTapWorld::new();
    scene.opens_approval();
    scene.registers();
    let target = scene.computer(AT);
    let session = target.session.unwrap();
    let tap = tool_grant(true);
    scene.on_top(None);
    scene.attempt(1, &target, session, &tap);
    assert_eq!(scene.signed(), [(Number(1), SignEnd::Cancelled)]);
    assert!(scene.world.screens.tap_signatures.is_empty());

    scene.on_top(Some(scene.page));
    scene.attempt(2, &target, session, &tap);
    let number = scene.question().number;
    scene.order(sign(3));
    assert_eq!(scene.signed(), [(Number(3), SignEnd::Cancelled)]);
    assert!(scene.world.screens.prompts.is_empty());
    scene.order(Does::Forget(Number(2)));
    assert!(scene.world.screens.tap_signatures.is_empty());
    scene.late_answer(number, Answer::Gone);
    assert!(scene.signed().is_empty());
    assert_eq!(scene.computer(AT).tap_key, target.tap_key);

    scene.attempt(4, &target, session, &tap);
    scene.world.vanish(AT, 0);
    scene.world.run(SECOND);
    scene.answer(Answer::Signed(b"late signature".to_vec()));
    assert_eq!(
        scene.signed(),
        [(Number(4), SignEnd::NotPossible(NoCheck::Other))]
    );

    scene.world.go_back();
    scene.world.settle();
    scene.attempt(5, &target, session, &tap);
    assert_eq!(scene.signed(), [(Number(5), SignEnd::Cancelled)]);
    assert!(scene.world.screens.tap_signatures.is_empty());
}
