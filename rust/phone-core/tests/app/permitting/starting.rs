//! A computer that has just started. It answers before all its parts are there, and says so. Its list is read again soon, by itself, but
//! only while somebody looks at the page.

use serde_json::json;

use super::*;

/// The computer has something for its Fonso, and can't name it yet. The page of the Fonso is open.
fn with_one_that_starts() -> (World, String) {
    let (mut world, fonso) = at_rest_with(1);
    let id = world.truth.allowed.allow("vault", &[0], Some(&fonso));
    world.truth.allowed.starting.insert(0);
    world.forget_the_past();
    let holder = HolderKey::Fonso(fonso.as_str().into());
    world.open_permissions(PermissionsForm::Holder(holder));
    world.run(SECOND);
    (world, id)
}

impl World {
    /// What stands in the place of the permissions, and what isn't known beside that.
    fn says_of_the_empty_page(&self) -> (Option<String>, Vec<String>) {
        let words = &self.permissions().words;
        let list = words.list.as_ref().and_then(|list| list.empty.as_ref());
        let holder = words.holder.as_ref().and_then(|its| its.empty.as_ref());
        assert_eq!(words.notes.len(), self.page_notes().len());
        let notes = words.notes.iter().map(|note| sentences::text(&note.title));
        (list.or(holder).map(sentences::text), notes.collect())
    }

    fn is_called_starting(&self) -> bool {
        let (empty, notes) = self.says_of_the_empty_page();
        let is_it = |says: &String| says.contains("is still starting, so some of its permissions");
        empty.iter().chain(&notes).any(is_it)
    }

    /// Runs in short steps until another list is read, and says how long that took.
    fn until_the_next_list(&mut self) -> Millis {
        let (before, since) = (self.lists_read(), self.now());
        while self.lists_read() == before {
            self.run(100);
            assert!(self.now() - since < HOUR, "nothing is read");
        }
        assert_eq!(self.lists_read(), before + 1, "one is enough");
        self.now() - since
    }
}

#[test]
fn a_computer_that_starts_is_read_again_after_five_seconds_and_then_less_often() {
    let (mut world, id) = with_one_that_starts();
    assert_eq!(world.lists_read(), 1);
    assert!(world.permission_rows().is_empty());
    world.run(3 * SECOND);
    assert_eq!(world.lists_read(), 1);
    world.run(2 * SECOND);
    assert_eq!(world.lists_read(), 2);
    assert!((8 * SECOND..=11 * SECOND).contains(&world.until_the_next_list()));
    assert!((18 * SECOND..=21 * SECOND).contains(&world.until_the_next_list()));
    assert!(world.is_called_starting());

    // Its parts are there, and the next list says so.
    world.truth.allowed.starting.clear();
    world.until_the_next_list();
    world.run(SECOND);
    assert_eq!(world.subjects(), BTreeSet::from([id]));
    assert!(!world.is_called_starting());
    assert_eq!(world.page_notes(), []);
    // From now on it's read like every other one.
    let waits = [world.until_the_next_list(), world.until_the_next_list()];
    assert!((28 * SECOND..=32 * SECOND).contains(&waits[1]), "{waits:?}");
}

/// Otherwise the page would say of a computer with permissions that there are none, or the same thing twice.
#[test]
fn an_empty_page_says_once_that_the_computer_is_still_starting() {
    let (mut world, _) = with_one_that_starts();
    for form in [None, Some(PermissionsForm::Holders)] {
        if let Some(form) = form {
            world.on_permissions(OnPermissions::Look(form));
            world.run(0);
        }
        let (empty, notes) = world.says_of_the_empty_page();
        let empty = empty.expect("something stands there");
        assert!(empty.contains("is still starting"), "{empty}");
        assert_eq!(notes, [""; 0]);
    }
    // A search has a sentence of its own for nobody, so there it stands among what isn't known.
    world.on_permissions(OnPermissions::Look(everything()));
    world.run(0);
    let (empty, notes) = world.says_of_the_empty_page();
    assert!(!empty.expect("nobody is found").contains("starting"));
    assert_eq!(notes.len(), 1);
    assert!(world.is_called_starting());
}

#[test]
fn a_computer_that_starts_is_not_read_behind_another_page_or_app() {
    let (mut world, _) = with_one_that_starts();
    world.go_back();
    world.forget_the_past();
    world.run(10 * MINUTE);
    assert_eq!(world.lists_read(), 0, "another app is in front");
    world.go_front();
    world.run(SECOND);
    assert_eq!(world.lists_read(), 1);

    leaves_the_page(&mut world);
    world.forget_the_past();
    world.run(10 * MINUTE);
    assert_eq!(world.lists_read(), 0, "another page is in front");
    assert_eq!(world.core().wake_at(), None);
}

/// The page reads each list anyway when it opens. A moment that has passed meanwhile, or a list that was still on its way, adds nothing to that.
#[test]
fn coming_back_to_the_page_reads_one_list_and_nothing_is_left_over() {
    let (mut world, _) = with_one_that_starts();
    let opens_again = |world: &mut World| {
        leaves_the_page(world);
        world.run(MINUTE);
        world.forget_the_past();
        world.open_permissions(PermissionsForm::Holders);
        world.run(4 * SECOND);
        assert_eq!(world.lists_read(), 1);
        assert!(world.is_called_starting());
    };
    world.run(2 * SECOND);
    opens_again(&mut world);

    world.behave(0, Service::Permissions, Conduct::Slow(3 * SECOND));
    world.until_the_next_list();
    world.run(SECOND);
    opens_again(&mut world);
}

/// After five minutes it isn't called a start any more. No list has to come for that.
#[test]
fn the_page_says_that_a_start_takes_long_without_another_list() {
    let (mut world, _) = with_one_that_starts();
    world.run(4 * MINUTE + 50 * SECOND);
    assert!(world.is_called_starting());
    let mut before = world.lists_read();
    let since = world.now();
    loop {
        world.run(100);
        if !world.is_called_starting() {
            break;
        }
        before = world.lists_read();
        assert!(world.now() - since < 20 * SECOND);
    }
    assert_eq!(world.lists_read(), before);
    let (empty, notes) = world.says_of_the_empty_page();
    let empty = empty.expect("something stands there");
    assert!(empty.contains("hasn’t started everything yet"), "{empty}");
    assert_eq!(notes, [""; 0]);
}

/// A later version of the computer can say it with another word. Then the list counts as it is, and the record has the word's place.
#[test]
fn a_list_with_an_odd_word_about_missing_parts_counts() {
    let (mut world, fonso) = at_rest_with(1);
    let id = world.truth.allowed.allow("vault", &[0], Some(&fonso));
    (world.truth.allowed.says_oddly).insert(0, json!({"since": 7}));
    world.open_permissions(everything());
    world.run(SECOND);
    assert_eq!(world.subjects(), BTreeSet::from([id]));
    assert_eq!(world.page_notes(), []);
    assert!(matches!(
        &world.noted()[..],
        [PermissionsNote::Unreadable(_)]
    ));
    world.run(28 * SECOND);
    assert_eq!(
        world.lists_read(),
        1,
        "it hasn't failed, so nothing is tried again"
    );
}
