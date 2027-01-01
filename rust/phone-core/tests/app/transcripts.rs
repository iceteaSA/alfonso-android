//! The transcript of a work: a chat that can only be read, among everything else that a person does.

use std::collections::{BTreeMap, BTreeSet};

use phone_chat::fakes::Chat;
use phone_chat::phone_display::{Opens, Shows as Part};
use phone_chat::{Aim, Edge, Level, Place, Says, Shows, StepPage, Whose, Why, Window};
use phone_core::{
    End, Field, Kind, OnChat, OnDetails, OpenPage, OpenTranscript, Refused, Standing, View,
    WritingField,
};
use serde_json::json;

use crate::chats::{ends_and_opens, ends_well, is_killed, something, talking};
use crate::histories::id_of;
use crate::support::{MINUTE, SECOND, cases};
use crate::talking::words_in;
use crate::truth::{Doing, key_of};
use crate::world::World;

impl World {
    /// This Fonso gives work to somebody, who writes on the computer that the Fonso is on now.
    pub fn gives_work(&mut self, fonso: &str) -> OpenTranscript {
        let at = self.truth.fonsos[fonso].at;
        let session = format!("ses-work-{}", self.talks.works.len());
        let mut chat = Chat::new("broca", &session);
        chat.person(&self.new_word());
        chat.words(&self.new_word());
        self.talks.works.push(chat.key.clone());
        self.puts_a_chat(at, chat);
        OpenTranscript {
            computer: key_of(at).as_str().into(),
            harness: "broca".into(),
            session,
            title: "Compare the coastal gauges".into(),
            fonso: fonso.into(),
        }
    }

    pub fn in_the_work<T>(
        &mut self,
        work: &OpenTranscript,
        what: impl FnOnce(&mut Chat) -> T,
    ) -> T {
        let key = (work.harness.clone(), work.session.clone());
        let mut computers = self.talks.computers.iter();
        let has_it = computers.find(|(_, its)| its.chats.contains_key(&key));
        let at = *has_it.expect("somebody has it").0;
        let computer = self.talks.computers.get_mut(&at).expect("it's there");
        let done = computer.change(&key, what);
        self.tells_of_chats(at);
        done
    }

    pub fn opens_the_work(&mut self, work: &OpenTranscript) -> u64 {
        self.open_page(OpenPage::Transcript(work.clone()))
    }

    /// The transcript that is open, also under something that lies over it.
    fn open_work(&self) -> Option<OpenTranscript> {
        match &self.person.open {
            Some(OpenPage::Transcript(work))
                if matches!(self.view, View::Chat | View::Step | View::Search) =>
            {
                Some(work.clone())
            }
            _ => None,
        }
    }

    fn words_of_the_work(&mut self, work: &OpenTranscript) -> Vec<u64> {
        self.in_the_work(work, |chat| {
            let parts = chat.messages.iter();
            let parts = parts.flat_map(|its| its["parts"].as_array().expect("parts"));
            let texts = parts.filter_map(|part| part["text"].as_str());
            let mut words: Vec<u64> = texts.flat_map(words_in).collect();
            words.extend(chat.live.iter().flat_map(|live| words_in(&live.text)));
            words
        })
    }

    /// The bytes of everything that can be read anew from the computers.
    fn cache_has(&self, what: &str) -> bool {
        let files = std::fs::read_dir(self.folder.path()).expect("the folder");
        let files = files.map(|file| file.expect("a file"));
        let caches = files.filter(|file| file.file_name().to_string_lossy().starts_with("cache"));
        caches.into_iter().any(|file| {
            let bytes = std::fs::read(file.path()).expect("nobody has it open");
            let what = what.as_bytes();
            bytes.windows(what.len()).any(|its| its == what)
        })
    }
}

fn facts(world: &World) -> &phone_chat::Facts {
    &world.screens.chat.as_ref().expect("the page").facts
}

/// A finished call that has given this work away.
fn gives(chat: &mut Chat, id: &str) {
    chat.words("");
    chat.rest();
    let nth = chat.records.len();
    let arguments =
        json!({"action": "run", "title": "Compare them", "prompt": "Compare them.", "iq": 50});
    let key = format!("ck_give_{nth}");
    chat.message(
        "assistant",
        json!([{
            "type": "tool", "tool": "work", "callId": format!("give_{nth}"), "callKey": key,
            "arguments": arguments.to_string(), "argumentsTruncated": false, "partIndex": 0, "partKey": "0",
            "startedAtMs": 6000, "finishedAtMs": 6200, "outputBytes": 20,
        }]),
    );
    let record = json!({"workId": id, "model": "sample/forecast:xhigh", "state": "running"});
    chat.records.insert(key, record);
}

/// The works to which the open page of a call has a button.
fn buttons(world: &World) -> Vec<String> {
    let page = &world.screens.step.as_ref().expect("a step").step.page;
    let StepPage::Card(card) = page else {
        panic!("{page:?}");
    };
    let opens = card.parts.iter().filter_map(|part| match &part.shows {
        Part::Opens {
            opens: Opens::Work(id),
            ..
        } => Some(id.clone()),
        _ => None,
    });
    opens.collect()
}

#[test]
fn all_transcripts_have_one_level_and_the_chats_keep_theirs() {
    let (mut world, ids) = talking(1, 1, 1);
    let works = [world.gives_work(&ids[0]), world.gives_work(&ids[0])];
    world.opens_the_work(&works[0]);
    world.run(2 * SECOND);
    assert_eq!(
        facts(&world).level,
        Level::Conversation,
        "as the profile says"
    );
    world.does_in_the_chat(OnChat::Shows(Level::Work));
    world.run(SECOND);
    world.opens_the_work(&works[1]);
    world.run(2 * SECOND);
    assert_eq!(facts(&world).level, Level::Work);
    ends_and_opens(&mut world);
    world.opens_the_work(&works[0]);
    world.run(2 * SECOND);
    assert_eq!(facts(&world).level, Level::Work);
    let chat = phone_core::OpenChat {
        fonso: ids[0].as_str().into(),
        aim: Aim::Usual,
    };
    world.open_page(OpenPage::Chat(chat));
    world.run(2 * SECOND);
    assert_eq!(facts(&world).level, Level::Conversation);
}

#[test]
fn a_failure_of_a_fonso_is_not_seen_in_the_transcript_of_its_work() {
    let (mut world, ids) = talking(1, 1, 2);
    let work = world.gives_work(&ids[0]);
    world.opens_the_work(&work);
    world.run(2 * SECOND);
    let at = phone_chat::fakes::BEGAN;
    world.change_truth(|truth| {
        let fonso = truth.fonsos.get_mut(&ids[0]).expect("it's there");
        fonso.last_failed = Some(at);
        fonso.doing = Doing::Idle(at);
    });
    world.run(5 * SECOND);
    world.show(View::Home);
    world.run(3 * SECOND);
    let standing = |world: &World| world.screens.home.rows[0].standing.clone();
    assert_eq!(standing(&world), Standing::Failed { at });
    world.opens_the_chat(&ids[0]);
    world.run(3 * SECOND);
    world.show(View::Home);
    world.run(3 * SECOND);
    assert_eq!(standing(&world), Standing::Idle { since: Some(at) });
}

#[test]
fn a_transcript_has_no_field_no_commands_and_no_search() {
    let (mut world, ids) = talking(1, 1, 3);
    let ada = ids[0].as_str();
    world.speaks_with(1);
    world.slash.is_open = true;
    let field = WritingField::Message(Field::Fonso(ada.into()));
    world.opens_the_chat(ada);
    world.run(5 * SECOND);
    world.types_a_slash();
    world.run(SECOND);
    assert!(world.facts_of(&field).is_some());
    assert!(world.commands_page().is_some());

    let work = world.gives_work(ada);
    world.opens_the_work(&work);
    world.run(5 * SECOND);
    world.types_a_slash();
    world.run(SECOND);
    assert!(world.screens.fields.fields.is_empty());
    assert!(world.commands_page().is_none());
    let title = work.title.clone();
    assert_eq!(facts(&world).whose, Whose::Work { title });
    let chat = world.chat_number();
    let search = world.command(Kind::Open(OpenPage::Search(chat)));
    world.run(SECOND);
    assert_eq!(world.screens.ends[&search], End::Refused(Refused::Gone));
}

#[test]
fn a_work_goes_on_ends_and_its_computer_goes_away_and_comes_back() {
    let (mut world, ids) = talking(1, 1, 4);
    let work = world.gives_work(&ids[0]);
    world.opens_the_work(&work);
    world.run(3 * SECOND);
    assert_eq!(world.words_on_the_page(), world.words_of_the_work(&work));
    assert!(facts(&world).works);
    assert_eq!(facts(&world).stops, None);
    let word = world.new_word();
    world.in_the_work(&work, |chat| chat.words(&word));
    world.run(2 * SECOND);
    assert_eq!(world.words_on_the_page(), world.words_of_the_work(&work));

    world.vanish(0, 0);
    world.run(MINUTE);
    assert!(!facts(&world).works, "nobody looks busy without a computer");
    let word = world.new_word();
    world.in_the_work(&work, |chat| {
        chat.words(&word);
        chat.rest();
    });
    let shown = world.words_on_the_page();
    world.come_back(0);
    world.run(MINUTE);
    let words = world.words_of_the_work(&work);
    assert_eq!(world.words_on_the_page(), words);
    assert_eq!(shown.len() + 1, words.len());
    let page = facts(&world);
    assert!(page.is_current && !page.works);
    // One that has ended opens at its end, too.
    world.show(View::Home);
    world.run(SECOND);
    world.opens_the_work(&work);
    world.run(3 * SECOND);
    let page = world.screens.chat.as_ref().expect("the page");
    let opened = page.batches.iter().find_map(|batch| batch.opens.as_ref());
    assert_eq!(opened.expect("it opens").at, Place::End);
}

#[test]
fn the_chat_is_where_it_was_after_the_way_back() {
    let (mut world, ids) = talking(1, 1, 5);
    let ada = ids[0].as_str();
    let mut words: Vec<String> = (0..60).map(|_| world.new_word()).collect();
    world.in_the_chat(ada, |chat| {
        chat.fill(60, || words.pop().unwrap_or_default())
    });
    world.opens_the_chat(ada);
    world.run(3 * SECOND);
    let rows = &world.screens.chat.as_ref().expect("the page").rows;
    let (first, last) = (rows[4].key.clone(), rows[9].key.clone());
    world.does_in_the_chat(OnChat::Sees(Window {
        first: first.clone(),
        offset: 7,
        last,
        is_at_end: false,
        by_hand: true,
    }));
    world.run(SECOND);
    let work = world.gives_work(ada);
    world.opens_the_work(&work);
    world.run(10 * SECOND);
    assert!(world.talks.watches_session(&work.session));
    assert!(
        world.talks.watches_session(&format!("ses-{ada}")),
        "it stays followed"
    );

    world.opens_the_chat(ada);
    world.run(SECOND);
    assert!(!world.talks.watches_session(&work.session));
    let page = world.screens.chat.as_ref().expect("the page");
    let opened = page.batches[0].opens.as_ref().expect("it opens");
    let place = Place::Row {
        key: first,
        offset: 7,
    };
    assert_eq!(opened.at, place);
}

#[test]
fn nothing_of_a_transcript_is_kept_and_a_new_core_opens_it_from_its_computer() {
    let (mut world, ids) = talking(1, 1, 6);
    let work = world.gives_work(&ids[0]);
    world.opens_the_chat(&ids[0]);
    world.run(MINUTE);
    world.opens_the_work(&work);
    world.run(MINUTE);
    world.go_back();
    world.run(SECOND);
    world.end_core();
    assert!(world.cache_has(&format!("ses-{}", ids[0])));
    assert!(!world.cache_has(&work.session));

    world.vanish(0, 0);
    world.go_front_unopened();
    world.open();
    world.run(10 * SECOND);
    assert_eq!(facts(&world).shows, Shows::Nothing);
    world.come_back(0);
    world.run(MINUTE);
    assert_eq!(world.words_on_the_page(), world.words_of_the_work(&work));
}

#[test]
fn a_transcript_of_a_computer_that_is_not_paired_says_so() {
    let (mut world, ids) = talking(1, 1, 7);
    let mut work = world.gives_work(&ids[0]);
    work.computer = key_of(5).as_str().into();
    let opens = world.opens_the_work(&work);
    world.run(3 * SECOND);
    assert_eq!(world.screens.ends[&opens], End::Done);
    assert_eq!(facts(&world).shows, Shows::Closed(Why::NotPaired));
    // Also in a new core, where nobody hears the end of a command.
    ends_and_opens(&mut world);
    world.run(5 * SECOND);
    assert_eq!(facts(&world).shows, Shows::Closed(Why::NotPaired));
}

/// How often the history of a Fonso was asked for since the last call.
fn asked(world: &mut World) -> u32 {
    let (readings, looks) = crate::histories::asked(world);
    readings + looks
}

#[test]
fn the_page_of_a_call_leads_to_a_work_that_the_details_can_show() {
    let (mut world, ids) = talking(1, 1, 8);
    let ada = ids[0].clone();
    world.change_truth(|truth| truth.fonsos.get_mut(&ada).expect("it's there").steps = 100);
    let (new, old) = (id_of(&ada, 99), id_of(&ada, 3));
    world.in_the_chat(&ada, |chat| {
        gives(chat, &old);
        gives(chat, &new);
    });
    world.opens_the_chat(&ada);
    world.run(3 * SECOND);
    world.forget_the_past();
    let calls = world.calls_on_the_page();
    world.opens_a_step(&calls[1]);
    world.run(5 * SECOND);
    assert_eq!(buttons(&world), [&*new]);
    assert_eq!(asked(&mut world), 1);

    // The other one was given away long ago. Nobody asks again so soon.
    world.opens_a_step(&calls[0]);
    world.run(5 * SECOND);
    assert_eq!((buttons(&world).len(), asked(&mut world)), (0, 0));
    world.run(MINUTE);
    world.opens_a_step(&calls[0]);
    world.run(5 * SECOND);
    assert_eq!((buttons(&world).len(), asked(&mut world)), (0, 1));

    // The button leads to the card over the details.
    world.show_details(&ada);
    world.on_details(OnDetails::Work(new.clone()));
    world.run(SECOND);
    let card = world.details().facts().card.clone().expect("it's open");
    assert_eq!(*card.row.key.id, *new);
}

/// The person comes to the details from an earlier core, so nothing is known when they ask for the card.
#[test]
fn a_card_that_is_asked_for_by_its_id_opens_when_its_work_is_there() {
    let (mut world, ids) = talking(1, 1, 9);
    let ada = ids[0].clone();
    world.change_truth(|truth| truth.fonsos.get_mut(&ada).expect("it's there").steps = 100);
    world.show_details(&ada);
    let id = id_of(&ada, 99);
    world.on_details(OnDetails::Work(id.clone()));
    world.settle();
    assert_eq!(world.details().facts().card, None);
    world.run(3 * SECOND);
    let card = world.details().facts().card.clone().expect("it's open");
    assert_eq!(*card.row.key.id, *id);
}

#[test]
fn a_reading_of_the_works_that_brings_nothing_is_no_button_and_no_second_try() {
    let (mut world, ids) = talking(1, 1, 10);
    let ada = ids[0].clone();
    world.change_truth(|truth| truth.fonsos.get_mut(&ada).expect("it's there").steps = 100);
    let new = id_of(&ada, 99);
    world.in_the_chat(&ada, |chat| gives(chat, &new));
    world.opens_the_chat(&ada);
    world.run(3 * SECOND);
    world.forget_the_past();
    world.looks_get_lost = true;
    let calls = world.calls_on_the_page();
    world.opens_a_step(&calls[0]);
    world.run(50 * SECOND);
    world.opens_a_step(&calls[0]);
    world.run(5 * SECOND);
    assert_eq!((buttons(&world).len(), asked(&mut world)), (0, 1));
}

/// A runner restart can discard the live reply. Until the next transcript update
/// arrives, the phone can still show the last verified page of this same work.
fn check(world: &mut World, works: &[OpenTranscript], last: &mut BTreeMap<String, Vec<u64>>) {
    if !world.has_a_core() || world.is_stopped() || world.is_slow || world.storage_hangs {
        return;
    }
    let open = world.open_work();
    for work in works {
        let is_open = open.as_ref() == Some(work);
        let is_watched = world.talks.watches_session(&work.session);
        assert!(is_open || !is_watched, "{work:?} was left");
    }
    let page = world.screens.chat.as_ref();
    let Some((work, page)) = open.zip(page).filter(|_| world.front) else {
        return;
    };
    let title = work.title.clone();
    if page.facts.whose != (Whose::Work { title }) {
        // Its first batch hasn't come yet.
        return;
    }
    assert_eq!(page.facts.stops, None);
    for row in &page.rows {
        match &row.says {
            Says::Own(own) => panic!("a message of this phone: {own:?}"),
            Says::Person(person) => {
                assert!(
                    !person.offers_delete && person.offers.is_empty(),
                    "{person:?}"
                );
            }
            _ => {}
        }
    }
    let current = page.facts.is_current;
    let words = world.words_on_the_page();
    let its: BTreeSet<u64> = world.words_of_the_work(&work).into_iter().collect();
    let once: BTreeSet<u64> = words.iter().copied().collect();
    assert_eq!(once.len(), words.len(), "a word is there twice: {words:?}");
    if once.is_subset(&its) {
        last.insert(work.session, words);
    } else {
        assert!(!current, "{words:?} aren't all of {its:?}");
        assert_eq!(last.get(&work.session), Some(&words), "{work:?}");
    }
}

#[test]
fn a_restart_discards_live_words_only_when_the_transcript_is_read_again() {
    let (mut world, ids) = talking(1, 1, 4);
    let work = world.gives_work(&ids[0]);
    world.opens_the_work(&work);
    world.run(3 * SECOND);
    let previous = world.words_on_the_page();
    assert_eq!(previous.len(), 2);
    assert!(facts(&world).is_current);
    let mut last = BTreeMap::new();
    let works = std::slice::from_ref(&work);
    check(&mut world, works, &mut last);
    world.delay = 100;
    world.chats_restart(0, true);
    world.run(350);
    assert!(!facts(&world).is_current);
    assert_eq!(world.words_on_the_page(), previous);
    check(&mut world, works, &mut last);
    world.run(MINUTE);
    assert!(facts(&world).is_current);
    assert_eq!(world.words_of_the_work(&work), previous[..1]);
    assert_eq!(world.words_on_the_page(), previous[..1]);
    check(&mut world, works, &mut last);
}

fn something_with_a_work(world: &mut World, ids: &[String], works: &mut Vec<OpenTranscript>) {
    let work = world.random.one_of(works);
    match world.random.below(10) {
        0..4 => _ = world.opens_the_work(&work),
        4 if works.len() < 6 => {
            let fonso = world.random.one_of(ids);
            works.push(world.gives_work(&fonso));
        }
        4..7 => {
            let word = world.new_word();
            world.in_the_work(&work, |chat| chat.words(&word));
        }
        7 => world.in_the_work(&work, Chat::rest),
        8 => {
            let level = world.random.one_of(&Level::ALL);
            world.does_in_the_chat(OnChat::Shows(level));
        }
        _ => {
            // Nothing offers it, and still it can be said.
            let rows = world.screens.chat.iter().flat_map(|page| &page.rows);
            let key = rows.map(|row| row.key.clone()).next();
            if let Some(key) = key.filter(|_| world.open_work().is_some()) {
                world.does_in_the_chat(OnChat::TakesBack(key));
            }
        }
    }
}

#[test]
fn transcripts_are_opened_among_everything_else_and_do_nothing_but_show() {
    let name = "transcripts_are_opened_among_everything_else_and_do_nothing_but_show";
    cases(name, 40, |case| {
        let (mut world, ids) = talking(2, 2, 700 + case);
        let mut works = vec![world.gives_work(&ids[0]), world.gives_work(&ids[1])];
        let mut last = BTreeMap::new();
        for _ in 0..120 {
            if world.random.once_in(3) {
                something_with_a_work(&mut world, &ids, &mut works);
            } else {
                something(&mut world, &ids);
            }
            let span = match world.random.below(6) {
                0 => 0,
                1..5 => world.random.between(0, 3 * SECOND),
                _ => world.random.between(0, 2 * MINUTE),
            };
            world.run(span);
            world.settles_what_was_deleted();
            world.goes_on_with_edits();
            world.check_the_chat();
            check(&mut world, &works, &mut last);
        }
        ends_well(&mut world, &ids);
        for work in &works {
            world.opens_the_work(work);
            world.run(10 * SECOND);
            world.does_in_the_chat(OnChat::Shows(Level::Everything));
            world.run(10 * SECOND);
            check(&mut world, &works, &mut last);
            let page = facts(&world);
            assert!(page.is_current && page.below == Edge::Whole, "{page:?}");
            let shown = world.words_on_the_page();
            let all = world.words_of_the_work(work);
            assert!(
                !shown.is_empty() && all.ends_with(&shown),
                "{shown:?} of {all:?}"
            );
        }
        is_killed(&mut world);
        world.run(MINUTE);
        world.end_core();
        assert!(world.cache_has("ses-"));
        for work in &works {
            assert!(!world.cache_has(&work.session), "{work:?} is kept");
        }
    });
}
