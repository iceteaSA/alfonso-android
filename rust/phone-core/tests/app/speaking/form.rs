use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use phone_core::phone_feature::{
    Boxed, Event, Facts, Feature, Now, Order, PageNumber, Parcel, Random, SpokenField,
};
use phone_core::{Kind, OnFeature, WritingField};

use super::{World, goes_on};
use crate::chats::about_to_talk;
use crate::truth::key_of;

const FEATURE: &str = "speechform";
const FORM: &str = "some-form";
const FIELD: &str = "purpose";

#[derive(Clone, Debug, Default)]
struct Snapshot {
    words: Vec<String>,
    heard: BTreeSet<String>,
    computer: usize,
}

#[derive(Default)]
struct Screen {
    last: Snapshot,
    hires: Vec<Vec<String>>,
}

struct Form {
    page: Option<(PageNumber, Snapshot)>,
    screen: Arc<Mutex<Screen>>,
}

#[derive(Clone, Debug)]
enum Input {
    Hire,
    PickAnotherComputer,
}

impl Feature for Form {
    const NAME: &'static str = FEATURE;
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    const KEEPS: usize = 0;
    type Open = Snapshot;
    type Input = Input;
    type Page = ();

    fn new(_: Random) -> Self {
        Self {
            page: None,
            screen: Arc::default(),
        }
    }

    fn wake_at(&self) -> Option<i64> {
        None
    }

    fn hears(
        &mut self,
        event: Event<Snapshot, Input>,
        facts: &Arc<Facts>,
        _: Now,
    ) -> Vec<Order<Snapshot, ()>> {
        let mut screen = self.screen.lock().unwrap();
        match &event {
            Event::Opened(page, saved) => self.page = Some((*page, saved.clone())),
            Event::Closed(_) => self.page = None,
            _ => {}
        }
        let Some((page, form)) = &mut self.page else {
            return Vec::new();
        };
        match event {
            Event::Said(number, name, said) => {
                assert_eq!((number, name.as_str()), (*page, FIELD));
                if form.heard.insert(said.recording) {
                    form.words.push(said.words);
                }
            }
            Event::Input(_, Input::PickAnotherComputer) => form.computer ^= 1,
            Event::Input(_, Input::Hire) if !facts.speaking(FORM, FIELD) => {
                screen.hires.push(form.words.clone())
            }
            _ => {}
        }
        // The test screen saves the form directly instead of reading the page that Android would get.
        screen.last = form.clone();
        let speaker = facts
            .computers
            .get(form.computer)
            .zip(facts.fonsos.first())
            .map(|(computer, fonso)| (computer.key.clone(), fonso.id.clone()));
        vec![Order::Dictates(
            *page,
            vec![SpokenField {
                form: FORM.into(),
                name: FIELD.into(),
                speaker,
                edition: 1,
            }],
        )]
    }
}

fn opens(world: &mut World, snapshot: Snapshot) -> PageNumber {
    let page = world.command(Kind::Feature(OnFeature::Open {
        feature: FEATURE,
        what: Parcel::new(snapshot),
    }));
    world.command(Kind::Feature(OnFeature::OnTop(Some(page))));
    world.command(Kind::Feature(OnFeature::Restored));
    goes_on(world, 1);
    page
}

fn field() -> WritingField {
    WritingField::Feature {
        feature: FEATURE.into(),
        form: FORM.into(),
        name: FIELD.into(),
    }
}

fn input(world: &mut World, page: PageNumber, input: Input) {
    world.command(Kind::Feature(OnFeature::Input(page, Parcel::new(input))));
}

#[test]
fn form_dictation_survives_old_snapshots_and_never_switches_computers() {
    for seed in 0..15 {
        let screen = Arc::new(Mutex::new(Screen::default()));
        let (mut world, _) = about_to_talk(2, 1, 1500 + seed);
        let screen_for_core = screen.clone();
        world.features = Arc::new(move || {
            vec![Boxed::new(Form {
                page: None,
                screen: screen_for_core.clone(),
            })]
        });
        world.speaks_with(2);
        world.open();
        goes_on(&mut world, 5);
        let before = Snapshot::default();
        let page = opens(&mut world, before.clone());
        assert!(world.facts_of(&field()).unwrap().has_button);
        let recording = world.says_into(field(), None);
        input(&mut world, page, Input::Hire);
        input(&mut world, page, Input::PickAnotherComputer);
        world.half_settle(1);
        world.screens_follow();
        if let Some(facts) = world.facts_of(&field()).filter(|its| its.strip.is_some()) {
            assert_eq!(
                facts.recording_on.as_ref().map(|key| key.as_str()),
                Some(key_of(0).as_str())
            );
        }
        let during = screen.lock().unwrap().last.clone();
        let delay = world.random.below(35);
        for _ in 0..delay {
            world.half_settle(1);
            world.screens_follow();
            world.run_the_world(180);
        }
        assert!(screen.lock().unwrap().hires.is_empty());
        let saved = if seed % 2 == 0 {
            before.clone()
        } else {
            screen.lock().unwrap().last.clone()
        };
        world.the_app_ends();
        world.go_front_unopened();
        world.open();
        // The core can run for a while without knowing whether Android will restore any form.
        if seed % 3 == 1 {
            goes_on(&mut world, 5);
        }
        opens(&mut world, saved);
        // If the app ended before it persisted the release of the microphone, the recording is offered as interrupted.
        world.command(Kind::Voice(phone_core::OnVoice::Use(recording)));
        goes_on(&mut world, 20);
        assert_eq!(screen.lock().unwrap().last.words, ["spoken1"]);
        assert!(
            world.recordings_on_the_disk().is_empty(),
            "the sound is gone once the words are durable"
        );
        assert_eq!(
            world.speaker.studios[&0].jobs.len(),
            1,
            "the first recording belongs on {}",
            key_of(0)
        );
        assert!(world.speaker.studios[&1].jobs.is_empty());

        let after = screen.lock().unwrap().last.clone();
        let mut page = 0;
        for saved in [before, during, after] {
            world.the_app_ends();
            world.go_front_unopened();
            world.open();
            page = opens(&mut world, saved);
            assert_eq!(screen.lock().unwrap().last.words, ["spoken1"]);
        }

        world.says_into(field(), None);
        if seed % 3 == 0 {
            world.command(Kind::Feature(OnFeature::Close(page)));
        } else {
            goes_on(&mut world, 20);
            assert_eq!(screen.lock().unwrap().last.words, ["spoken1", "spoken2"]);
            input(&mut world, page, Input::Hire);
            goes_on(&mut world, 1);
            assert_eq!(screen.lock().unwrap().hires, [vec!["spoken1", "spoken2"]]);
            if seed % 3 == 1 {
                world.command(Kind::Feature(OnFeature::Close(page)));
            } else {
                world.the_app_ends();
                world.go_front_unopened();
                world.open();
                goes_on(&mut world, 5);
                world.command(Kind::Feature(OnFeature::Restored));
            }
        }
        goes_on(&mut world, 20);
        assert!(world.recordings_on_the_disk().is_empty());
        assert!(world.facts_of(&field()).is_none());
        world.the_app_ends();
        world.go_front_unopened();
        world.open();
        opens(&mut world, Snapshot::default());
        assert!(screen.lock().unwrap().last.words.is_empty());
    }
}
