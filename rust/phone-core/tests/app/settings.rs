//! What the pages "Computers" and "Settings" need of the core, on its way through the whole of it.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::sync::Mutex;

use phone_core::chat_outbox::State;
use phone_core::{
    AccountEnd, Closed, End, Error, Kind, Leaves, OnDocument, OnLeaving, OnRecord, PageNumber,
    RecordFacts, RecordText, Refused, Report, Stage, StorageFacts, StorageRow, View,
};

use crate::library::{file_at, text};
use crate::support::{HOUR, MINUTE, SECOND, cases};
use crate::world::{World, at_rest, member_of};

/// By this name a computer is told that the app on this phone is the genuine one. The person copies it out of the page.
#[test]
fn the_phones_own_fingerprint_stands_on_the_page() {
    let mut world = World::with_an_empty_phone(1);
    let own_device = |world: &World| {
        let facts = world.screens.app.as_ref().expect("a page");
        facts.own_device.clone()
    };
    assert_eq!(own_device(&world), None, "it has no keys before a sign-in");
    world.joins();
    let library = world.net.library().expect("there is a driver");
    let kept = library.own_fingerprint().expect("it can be read");
    drop(library);
    let shown = own_device(&world).expect("it has keys");
    assert_eq!(Some(&shown), kept.as_ref());
    let is_digit = |sign: char| matches!(sign, '0'..='9' | 'a'..='f');
    assert!(shown.len() == 32 && shown.chars().all(is_digit), "{shown}");

    // The next core has it as soon as the keys are open.
    world.end_core();
    world.open();
    world.run(SECOND);
    assert_eq!(own_device(&world), Some(shown));

    // With the account the keys go, too, and no later page may name a phone that isn't there any more.
    world.report(Report::AccountEnded(AccountEnd::DeviceRemoved));
    world.run(MINUTE);
    assert_eq!(own_device(&world), None);
}

/// How many computers the bell lists because they don't answer, and what the switch of each says.
fn silent_and_alerts(world: &World) -> (usize, Vec<bool>) {
    let bell = world.screens.bell.facts.as_ref().expect("a bell");
    let app = world.screens.app.as_ref().expect("a page");
    let alerts = app.computers.iter().map(|its| its.alerts).collect();
    (bell.silent.len(), alerts)
}

#[test]
fn a_computer_whose_alerts_are_off_leaves_the_bell_in_the_same_moment() {
    let mut world = at_rest(1);
    world.vanish(0, 0);
    world.run(3 * MINUTE);
    assert_eq!(silent_and_alerts(&world), (1, vec![true]));

    // What can't be kept isn't shown either.
    world.core().storage_fails(Some(Error::Full));
    let id = world.command_at(0, Kind::AlertsOf(false));
    world.settle();
    let refused = End::Refused(Refused::StorageFull);
    assert_eq!(world.screens.ends.get(&id), Some(&refused));
    assert_eq!(silent_and_alerts(&world), (1, vec![true]));
    world.core().storage_fails(None);

    let id = world.command_at(0, Kind::AlertsOf(false));
    world.settle();
    assert_eq!(world.screens.ends.get(&id), Some(&End::Done));
    assert_eq!(silent_and_alerts(&world), (0, vec![false]));

    world.end_core();
    world.open();
    world.run(3 * MINUTE);
    assert_eq!(silent_and_alerts(&world), (0, vec![false]));
    world.command_at(0, Kind::AlertsOf(true));
    world.settle();
    assert_eq!(silent_and_alerts(&world), (1, vec![true]));
    world.command_at(0, Kind::AlertsOf(false));
    world.settle();

    // It goes with the pairing.
    world.join(member_of([]));
    world.run(SECOND);
    let id = world.command_at(0, Kind::AlertsOf(false));
    world.settle();
    let refused = End::Refused(Refused::NotPaired);
    assert_eq!(world.screens.ends.get(&id), Some(&refused));
    world.join(member_of([0]));
    world.run(SECOND);
    assert_eq!(silent_and_alerts(&world).1, [true]);
}

fn record(world: &World) -> RecordFacts {
    world.screens.record.clone().expect("the page is there")
}

/// The person opens the page, and it's read.
fn shows_the_record(world: &mut World) -> RecordFacts {
    world.show(View::Record);
    world.settle();
    record(world)
}

fn asks_the_record(world: &mut World, page: PageNumber, what: OnRecord) -> End {
    let id = world.command(Kind::OnRecord(page, what));
    world.settle();
    world.screens.ends[&id].clone()
}

/// All pieces of the page, one behind the other.
fn reads_the_record(world: &mut World) -> String {
    let page = record(world);
    let pieces = page.text.expect("it was read").pieces;
    let mut text = String::new();
    for piece in 0..pieces {
        match asks_the_record(world, page.number, OnRecord::Piece(piece)) {
            End::RecordPiece(piece) => text.push_str(&piece),
            end => panic!("{end:?}"),
        }
    }
    text
}

#[test]
fn the_record_is_read_when_its_page_opens_and_shared_as_it_was_shown() {
    let mut world = at_rest(2);
    let begun = world.real();
    world.vanish(0, 0);
    world.run(3 * MINUTE);
    world.lose_network();
    world.run(SECOND);
    let page = shows_the_record(&mut world);
    let text = reads_the_record(&mut world);
    let RecordText {
        from,
        until,
        lines,
        pieces,
    } = page.text.expect("it was read");
    // The world was opened a little earlier.
    assert!(from.is_some_and(|from| from <= begun) && until > from);
    assert!(pieces > 0 && text.ends_with('\n'));
    let is_a_date = |line: &&str| line.len() == 10;
    let (dates, others): (Vec<_>, Vec<_>) = text.lines().partition(is_a_date);
    assert_eq!((dates.len(), others.len()), (1, lines as usize), "{text}");
    assert!(others[0].ends_with(" run 1: the app begins"));
    assert!(text.contains("the phone has no network"));

    // The record goes on, and what the person looks at doesn't.
    world.change_network(0);
    world.run(MINUTE);
    assert_eq!(reads_the_record(&mut world), text);
    let gone = End::Refused(Refused::Gone);
    let ask = |world: &mut World, number, what| asks_the_record(world, number, what);
    assert_eq!(ask(&mut world, page.number, OnRecord::Piece(pieces)), gone);
    assert_eq!(ask(&mut world, page.number + 1, OnRecord::Share), gone);
    let End::Shared(path) = ask(&mut world, page.number, OnRecord::Share) else {
        panic!("there is no file");
    };
    assert_eq!(fs::read_to_string(&path).expect("it's there"), text);
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .expect("a name");
    assert_eq!(name, format!("alfonso-record-{}.txt", dates[0]));
    // Where the file provider for other apps looks.
    let handed = world.config().cache_folder.join("handed");
    assert!(path.starts_with(&handed), "{path:?}");

    // Shown once more it's read anew, and the pages of the first opening are over.
    let next = shows_the_record(&mut world);
    assert_ne!(next.number, page.number);
    let newer = reads_the_record(&mut world);
    assert!(newer.starts_with(&text) && newer.contains("the phone is in another network"));
    assert_eq!(ask(&mut world, page.number, OnRecord::Piece(0)), gone);
    world.show(View::Home);
    assert_eq!(ask(&mut world, next.number, OnRecord::Piece(0)), gone);

    // What has gathered is in the file when the app leaves the front, and the next run goes on behind it.
    world.go_back();
    world.settle();
    world.end_core();
    world.view = View::Record;
    world.open();
    world.run(SECOND);
    let text = reads_the_record(&mut world);
    assert!(text.starts_with(&newer));
    assert!(text.contains("run 1: the app has left the front\n"));
    assert!(text.contains("run 2: the app begins\n"), "{text}");
}

/// Then somebody needs it most.
#[test]
fn the_record_can_be_read_while_nothing_else_opens() {
    let mut world = World::new(1, 1);
    world.open();
    world.core().storage_fails(Some(Error::System("no".into())));
    world.run(MINUTE);
    assert_eq!(
        world.stage(),
        Stage::CantOpen {
            why: Closed::System,
            leaves: None
        }
    );
    shows_the_record(&mut world);
    let text = reads_the_record(&mut world);
    assert!(text.contains("the app begins"), "{text}");
}

/// Everything that has a "Clear".
pub fn clearable() -> Vec<StorageRow> {
    let all = StorageRow::ALL.into_iter();
    all.filter(|row| *row != StorageRow::WaitingToSend)
        .collect()
}

fn opens_the_storage(world: &mut World) -> StorageFacts {
    world.show(View::Storage);
    world.settle();
    world.screens.storage.clone().expect("the page is there")
}

#[test]
fn before_pairing_storage_and_diagnostics_are_available_and_pairing_does_not_close_them() {
    let mut world = World::with_an_empty_phone(1);
    world.joins();
    assert_eq!(world.stage(), Stage::NoComputer);
    let storage = opens_the_storage(&mut world);
    assert!(storage.sum.is_some());
    let diagnostics = shows_the_record(&mut world);
    assert!(diagnostics.text.is_some());

    world.join(member_of([0]));
    world.run(SECOND);
    assert_eq!(world.stage(), Stage::Ready);
    assert_eq!(record(&world), diagnostics);
    assert!(opens_the_storage(&mut world).sum.is_some());
}

#[test]
fn before_pairing_the_phone_can_be_removed_from_settings() {
    let mut world = World::with_an_empty_phone(1);
    world.joins();
    assert_eq!(world.stage(), Stage::NoComputer);
    opens_the_storage(&mut world);
    world.command(Kind::Leave(OnLeaving::Ask));
    world.settle();
    let app = world.screens.app.as_ref().expect("the app page");
    assert_eq!(
        app.leaving.as_ref().map(|leaving| &leaving.what),
        Some(&Leaves::Phone)
    );
}

/// Clears these, and says how that ends.
fn clears(world: &mut World, rows: Vec<StorageRow>) -> End {
    let id = world.command(Kind::Clear(rows));
    world.settle();
    world.screens.ends[&id].clone()
}

fn bytes_of(facts: &StorageFacts, row: StorageRow) -> u64 {
    let mut rows = facts.rows.iter();
    let line = rows.find(|line| line.row == row).expect("it's there");
    line.bytes.expect("it's counted")
}

/// What all files below this folder hold.
fn below(folder: &Path) -> u64 {
    let Ok(files) = fs::read_dir(folder) else {
        return 0;
    };
    let sizes = files.map(|file| {
        let file = file.expect("it can be read");
        let about = file.metadata().expect("it's there");
        match about.is_dir() {
            true => below(&file.path()),
            false => about.len(),
        }
    });
    sizes.sum()
}

/// The page is open and says of each row what is really there. The core ends for it, because it alone may open its files.
fn the_page_is_true(world: &mut World, fonsos: &[String]) {
    let facts = opens_the_storage(world);
    assert!(!facts.is_clearing);
    let messages = fonsos.iter().flat_map(|fonso| {
        let fonso = fonso.as_str().into();
        world.core().messages_of(&fonso)
    });
    let waits = messages.filter(|its| !matches!(its.message.state, State::Taken { .. }));
    let words: u64 = waits.map(|its| its.message.text.len() as u64).sum();
    world.end_core();
    let opening = phone_store::Opening {
        folder: world.folder.path(),
        app_version: "1.0",
        fresh_cache: false,
    };
    let store = phone_store::open(opening).expect("the files are whole");
    assert_eq!(store.cache_start, phone_store::CacheStart::Kept);
    let kept = store.cache.sizes().expect("it can be read");
    drop(store);
    let cached = |folder: &str| below(&world.cache.path().join(folder));
    let expected = [
        (StorageRow::Chats, kept.chats),
        (StorageRow::Files, cached("documents") + cached("handed")),
        (StorageRow::RoomsAndBoards, kept.rooms_and_boards),
        (StorageRow::Creatures, cached("pictures") + kept.genomes),
        (
            StorageRow::WaitingToSend,
            below(world.outgoing.path()) + below(world.recordings.path()) + words,
        ),
        (StorageRow::Record, cached("record")),
    ];
    let shown = facts.rows.iter();
    let shown: Vec<_> = shown.map(|line| (line.row, line.bytes)).collect();
    assert_eq!(shown, expected.map(|(row, bytes)| (row, Some(bytes))));
    assert_eq!(
        facts.sum,
        Some(expected.iter().map(|(_, bytes)| bytes).sum())
    );
    world.go_front_unopened();
    world.open();
    world.run(10 * SECOND);
}

#[test]
fn what_is_cleared_is_gone_and_what_waits_to_be_sent_stays() {
    let (mut world, ids) = crate::chats::talking(1, 2, 1);
    for id in &ids {
        world.opens_the_chat(id);
        world.run(MINUTE);
    }
    world.lose_network();
    world.run(SECOND);
    world.opens_the_chat(&ids[0]);
    world.run(SECOND);
    world.says(&ids[0]);
    world.run(SECOND);
    let (lines, waits) = (world.lines(), "w5".len() as u64);

    // Nothing is counted while nobody looks.
    assert_eq!(world.screens.storage, None);
    let before = opens_the_storage(&mut world);
    let order: Vec<_> = before.rows.iter().map(|line| line.row).collect();
    assert_eq!(order, StorageRow::ALL);
    for line in &before.rows {
        assert_eq!(line.can_be_cleared, line.row != StorageRow::WaitingToSend);
    }
    assert!(bytes_of(&before, StorageRow::Chats) > 0);
    assert!(bytes_of(&before, StorageRow::Record) > 0);
    assert_eq!(bytes_of(&before, StorageRow::WaitingToSend), waits);
    let batches = world.screens.batches[&View::Storage];
    world.run(10 * MINUTE);
    assert_eq!(world.screens.batches[&View::Storage], batches);

    // One goes, and the others stay.
    let rooms = vec![StorageRow::RoomsAndBoards];
    assert_eq!(clears(&mut world, rooms), End::Done);
    let others = world.screens.storage.clone().expect("the page is there");
    assert!(!others.is_clearing);
    let chats = |facts: &StorageFacts| bytes_of(facts, StorageRow::Chats);
    assert_eq!(chats(&others), chats(&before));

    // Nothing at all is done when what waits is among them.
    for rows in [vec![StorageRow::WaitingToSend], StorageRow::ALL.to_vec()] {
        let refused = End::Refused(Refused::Malformed);
        assert_eq!(clears(&mut world, rows), refused);
    }
    world.show(View::Home);
    let same = opens_the_storage(&mut world);
    assert_eq!(chats(&same), chats(&before));

    // The chat stands on the screen meanwhile, and two taps come one behind the other.
    world.opens_the_chat(&ids[0]);
    world.run(SECOND);
    assert_eq!(world.lines(), lines);
    let first = world.command(Kind::Clear(clearable()));
    assert_eq!(clears(&mut world, clearable()), End::Done);
    assert_eq!(world.screens.ends[&first], End::Done);
    world.run(SECOND);
    assert_eq!(world.lines(), lines);
    let after = opens_the_storage(&mut world);
    assert_eq!(chats(&after), 0);
    assert_eq!(bytes_of(&after, StorageRow::RoomsAndBoards), 0);
    assert_eq!(bytes_of(&after, StorageRow::WaitingToSend), waits);
    the_page_is_true(&mut world, &ids);

    world.change_network(0);
    world.run(MINUTE);
    for id in &ids {
        world.opens_the_chat(id);
        world.run(10 * SECOND);
        world.check_the_chat();
        assert!(!world.lines().is_empty(), "it's loaded again");
    }
    the_page_is_true(&mut world, &ids);
}

/// Another app may still be reading a file that it was given a moment ago.
#[test]
fn a_file_goes_and_its_copy_for_another_app_an_hour_later() {
    let mut world = crate::documents::world(1);
    world.library.has(0, "/w/plan.rs", text(1, 100_000));
    world.open_document(file_at(0, "/w/plan.rs", None));
    world.run(5 * SECOND);
    world.on_document(OnDocument::Copy);
    world.settle();
    let files = |world: &World| {
        let facts = world.screens.storage.as_ref().expect("the page is there");
        bytes_of(facts, StorageRow::Files)
    };
    // The page of the document is open, so its file stays.
    let clear = || vec![StorageRow::Files];
    assert_eq!(clears(&mut world, clear()), End::Done);
    assert_eq!(world.shown_bytes(), text(1, 100_000));
    opens_the_storage(&mut world);
    assert_eq!(files(&world), 200_000);
    assert_eq!(clears(&mut world, clear()), End::Done);
    assert_eq!(files(&world), 100_000);
    the_page_is_true(&mut world, &[]);
    world.run(2 * HOUR);
    assert_eq!(clears(&mut world, clear()), End::Done);
    opens_the_storage(&mut world);
    assert_eq!(files(&world), 0);
    world.end_core();
    crate::documents::the_folder_is_as_its_notes_say(&world);
}

#[test]
fn a_full_phone_says_so_and_the_page_waits_for_the_store() {
    let mut world = World::new(1, 3);
    world.view = View::Storage;
    world.open();
    world.run(MINUTE);
    let facts = world.screens.storage.clone().expect("the page is there");
    assert!(facts.sum.is_some());

    world.core().storage_fails(Some(Error::Full));
    let refused = End::Refused(Refused::StorageFull);
    assert_eq!(clears(&mut world, vec![StorageRow::Chats]), refused);
    let facts = world.screens.storage.clone().expect("the page is there");
    assert_eq!(facts.sum, None, "it can't be read either");
    // The record doesn't need that file.
    assert_eq!(clears(&mut world, vec![StorageRow::Record]), End::Done);
    world.core().storage_fails(None);
    assert_eq!(clears(&mut world, clearable()), End::Done);
    let facts = world.screens.storage.clone().expect("the page is there");
    assert!(facts.sum.is_some());
}

/// The person looks at the page, clears something or everything, once or twice, and the app may end at any point of it.
fn something_about_the_storage(world: &mut World, seen: &mut BTreeSet<&'static str>) -> bool {
    if !world.has_a_core() {
        return false;
    }
    let what = world.random.below(6);
    if what < 4 {
        world.show(View::Storage);
        seen.insert("opened");
    }
    if what > 0 {
        let few = world.random.once_in(2);
        let mut rows = clearable();
        rows.retain(|_| !few || world.random.once_in(2));
        world.command(Kind::Clear(rows));
        seen.insert("cleared");
    }
    if what == 3 {
        world.command(Kind::Clear(clearable()));
        seen.insert("cleared twice");
    }
    let ends = what == 1 || what == 5;
    if ends {
        let steps = world.random.below(25);
        world.half_settle(steps);
        if !world.screens.open.is_empty() {
            seen.insert("ended in the middle");
        }
    }
    if let Some(facts) = &world.screens.storage {
        let is_whole = facts.rows.iter().all(|line| line.bytes.is_some());
        assert_eq!(facts.sum.is_some(), is_whole);
        if facts.is_clearing {
            seen.insert("clearing");
        }
    }
    ends
}

fn all_was_seen(seen: Mutex<BTreeSet<&'static str>>) {
    if std::env::var_os("PHONE_CORE_CASE").is_none() {
        let seen = seen.into_inner().expect("nobody panics with it");
        assert!(seen.len() >= 4, "not everything has come up: {seen:?}");
        assert!(seen.contains("ended in the middle"));
    }
}

#[test]
fn whenever_the_storage_is_cleared_the_chats_stay_right() {
    let seen = Mutex::new(BTreeSet::new());
    cases(
        "whenever_the_storage_is_cleared_the_chats_stay_right",
        40,
        |case| {
            let mut here = BTreeSet::new();
            let (mut world, ids) = crate::chats::talking(2, 2, case);
            for id in &ids {
                world.in_the_chat(id, |chat| chat.gives_back = true);
            }
            world.opens_the_chat(&ids[0]);
            for _ in 0..100 {
                if world.random.once_in(4) {
                    if something_about_the_storage(&mut world, &mut here) {
                        crate::chats::is_killed(&mut world);
                    }
                } else {
                    crate::chats::something(&mut world, &ids);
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
            }
            crate::chats::ends_well(&mut world, &ids);
            the_page_is_true(&mut world, &ids);
            let mut seen = seen.lock().expect("nobody panics with it");
            seen.extend(here);
        },
    );
    all_was_seen(seen);
}

#[test]
fn whenever_the_storage_is_cleared_every_message_and_file_arrives() {
    let seen = Mutex::new(BTreeSet::new());
    cases(
        "whenever_the_storage_is_cleared_every_message_and_file_arrives",
        30,
        |case| {
            let mut here = BTreeSet::new();
            let mut world = crate::writing::writing(2, 2, case);
            for _ in 0..80 {
                if world.random.once_in(4) {
                    if something_about_the_storage(&mut world, &mut here) {
                        crate::writing::ends_and_opens(&mut world);
                    }
                } else {
                    crate::writing::something(&mut world);
                }
                let span = match world.random.below(6) {
                    0 => 0,
                    1..5 => world.random.between(0, 5 * SECOND),
                    _ => world.random.between(0, 10 * MINUTE),
                };
                world.run(span);
            }
            // All messages and files are somewhere.
            crate::writing::ends_well(&mut world, 2 * HOUR);
            let fonsos = world.writer.fonsos.clone();
            the_page_is_true(&mut world, &fonsos);
            let mut seen = seen.lock().expect("nobody panics with it");
            seen.extend(here);
        },
    );
    all_was_seen(seen);
}
