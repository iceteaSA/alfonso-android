//! "Mark all read": one tap reads what the person could see at every computer, and nothing that comes or changes later.

use phone_notices::ReadUpTo;

use crate::support::*;

fn up_to(at: usize, id: i64) -> ReadUpTo {
    ReadUpTo {
        computer: key(at),
        through: SENT + id,
    }
}

fn all(through: i64, unread: &[i64]) -> Owed {
    on_its_way(through, unread, HowRead::AtOnce)
}

fn on_its_way(through: i64, unread: &[i64], how: HowRead) -> Owed {
    Owed::NoticesRead(AllRead {
        through: SENT + through,
        unread: unread.to_vec(),
        how,
    })
}

fn read_already(id: i64) -> Value {
    with(notice(id), json!({"state": "read"}))
}

/// The person taps the words as they are drawn now.
fn taps(phone: &mut Phone) {
    let seen = phone.page().read_all.to_vec();
    phone.does(Does::ReadAll(seen));
}

/// The newest notice of all counts, also when it's read already. A muted one is like every other.
#[test]
fn each_computer_with_an_unread_notice_gets_one_call() {
    let muted = with(notice(2), json!({"muted": true}));
    let mut phone = Phone::with_pages(&[
        page(&[read_already(7), notice(3), muted], None),
        page(&[read_already(9)], None),
    ]);
    assert_eq!(phone.page().read_all[..], [up_to(0, 7)]);
    taps(&mut phone);
    assert_eq!(phone.owed, [(key(0), all(7, &[3, 2]))]);
    phone.is_owed(&[(0, all(7, &[3, 2]), false)]);
    let page = phone.page();
    assert_eq!((phone.unread(), page.first_unread.len()), (vec![], 0));
    assert_eq!(page.read_all[..], [], "the words go with the last of them");
    assert_eq!(phone.rows().len(), 4, "all of them are still listed");
}

/// The finger is down while a third notice comes, so the tap has the page that was drawn before it.
#[test]
fn a_notice_that_comes_or_changes_after_the_press_stays_unread() {
    let mut phone = Phone::with_pages(&[page_of(&[2, 1], None), page_of(&[1], None)]);
    let seen = phone.page().read_all.to_vec();
    assert_eq!(seen, [up_to(0, 2), up_to(1, 1)]);
    phone.is_told(0, &page_of(&[3, 2, 1], None));
    phone.does(Does::ReadAll(seen.clone()));
    let owed = [(0, all(2, &[2, 1]), false), (1, all(1, &[1]), false)];
    let wanted = owed.clone().map(|(at, what, _)| (key(at), what));
    assert_eq!(phone.owed, wanted);
    phone.is_owed(&owed);
    assert_eq!(phone.unread(), [(0, 3)]);

    // One of them changes before its computer has heard anything.
    let changed = with(notice(1), json!({"updatedAt": SENT + 4}));
    phone.is_told(0, &page(&[changed, notice(3), notice(2)], None));
    assert_eq!(phone.unread(), [(0, 1), (0, 3)]);

    // The same tap once more has nothing left to read.
    phone.does(Does::ReadAll(seen));
    assert_eq!(phone.owed.len(), 2);
}

/// It reads a number whatever its version. So the list says first which ones are still as the person saw them.
#[test]
fn an_older_computer_gets_only_the_numbers_of_what_was_seen() {
    let mut phone = Phone::with_pages(&[page_of(&[3, 2, 1], None)]);
    let changed = with(notice(1), json!({"updatedAt": SENT + 4}));
    let now = page(&[changed, notice(3), notice(2)], None);
    let needs_numbers = on_its_way(3, &[3, 2, 1], HowRead::NeedsNumbers);
    phone.is_owed(&[(0, needs_numbers.clone(), false)]);
    assert_eq!(phone.unread(), []);
    let numbers = on_its_way(3, &[3, 2, 1], HowRead::OneByOne);
    assert_eq!(phone.owed, [(key(0), numbers.clone())]);
    phone.goes_on();
    assert_eq!(phone.owed.len(), 1, "it's said once");
    // It changes while the first one is on its way.
    phone.is_owed(&[(0, numbers, false)]);
    phone.is_told(0, &now);
    assert_eq!(phone.unread(), [(0, 1)]);
    let numbers = on_its_way(3, &[3, 2], HowRead::OneByOne);
    assert_eq!(phone.owed[1..], [(key(0), numbers.clone())]);

    // With the page closed nobody knows it, and the next time it opens the list comes first.
    let mut phone = Phone::new(1);
    phone.is_owed(&[(0, needs_numbers, false)]);
    assert_eq!(phone.owed, []);
    phone.notices.open(None);
    phone.goes_on();
    assert_eq!(phone.owed, []);
    phone.reads(0, &now);
    assert_eq!(phone.unread(), [(0, 1)]);
    assert_eq!(phone.owed, [(key(0), numbers)]);
}

/// Nobody knows whether the call has arrived. Until a list from after it has come they stay as read, and then that list counts.
#[test]
fn after_a_call_without_an_answer_the_next_list_decides() {
    let mut phone = Phone::with_pages(&[page_of(&[2, 1], None)]);
    phone.waits(60 * SECOND);
    let old = phone.takes(0, &json!({}));
    phone.is_owed(&[(0, all(2, &[2, 1]), false)]);
    let unsure = on_its_way(2, &[2, 1], HowRead::Unanswered(1));
    phone.is_owed(&[(0, unsure.clone(), false)]);
    let old_page = page_of(&[2, 1], None).to_string();
    phone.hears(old, Came::Answer(old_page.as_bytes()));
    phone.is_told(0, &page_of(&[2, 1], None));
    assert_eq!(phone.unread(), [], "both can be from before it");
    let id = phone.takes(0, &json!({}));
    phone.hears(id, Came::NoAnswer);
    assert_eq!((phone.unread(), phone.owed.len()), (vec![], 0));
    phone.waits(5 * SECOND);
    // The frame of the watch has made the first of these answers an older one.
    while !phone.asks(0).is_empty() {
        phone.reads(0, &page(&[notice(2), read_already(1)], None));
    }
    assert_eq!(phone.unread(), [(0, 2)]);
    let ends = on_its_way(2, &[2, 1], HowRead::Listed);
    assert_eq!(phone.owed, [(key(0), ends)], "nothing goes again");
    phone.is_owed(&[(0, unsure, true)]);
    assert_eq!(phone.unread(), [(0, 2)]);
    assert_eq!(phone.asks(0).len(), 0, "the list has said it already");
}

/// One that is away hears it later, and it counts all the same. One that isn't paired any more hears nothing.
#[test]
fn a_computer_that_is_away_is_owed_it() {
    let mut phone = Phone::with_pages(&[page_of(&[1], None), page_of(&[1], None)]);
    phone.changes(1, computer(1, None));
    taps(&mut phone);
    assert_eq!(phone.owed[1], (key(1), all(1, &[1])));
    phone.is_owed(&[(0, all(1, &[1]), true), (1, all(1, &[1]), false)]);
    assert_eq!(phone.unread(), []);
    let nobody = ReadUpTo {
        computer: "nobody".into(),
        through: SENT,
    };
    phone.does(Does::ReadAll(vec![nobody]));
    assert_eq!(phone.owed.len(), 2);
}

#[test]
fn after_a_refusal_they_are_unread_again() {
    let mut phone = Phone::with_pages(&[page_of(&[2, 1], None), page_of(&[1], None)]);
    phone.is_owed(&[(0, all(2, &[2, 1]), false), (1, all(1, &[1]), false)]);
    assert_eq!(phone.unread(), []);
    phone.is_owed(&[(1, all(1, &[1]), false)]);
    phone.is_refused(1, 0, all(2, &[2, 1]), "not_allowed");
    assert_eq!(phone.unread(), [(0, 2), (0, 1)]);
    assert_eq!(phone.page().told, None);
    assert_eq!(phone.owed, [], "nothing goes again by itself");
    assert_eq!(phone.asks(0).len(), 1, "and the list is read again");
}

/// As soon as the computer has done it, its list is asked for. That says which notifications are over.
#[test]
fn the_list_from_after_it_was_heard_is_right_by_itself() {
    let mut phone = Phone::with_pages(&[page_of(&[2, 1], None)]);
    phone.saw.clear();
    phone.is_owed(&[(0, all(2, &[2, 1]), false)]);
    assert_eq!(phone.asks(0).len(), 0);
    phone.is_owed(&[(0, all(2, &[2, 1]), true)]);
    phone.is_told(0, &page_of(&[2, 1], None));
    assert_eq!(phone.unread(), [], "the watch has said this before that");
    // A notice that has the moment of an old one, because somebody has set the clock of the computer back.
    let new = page(&[read_already(2), read_already(1), notice(0)], None);
    while !phone.asks(0).is_empty() {
        phone.reads(0, &new);
    }
    assert_eq!(phone.unread(), [(0, 0)]);
    assert_eq!(phone.saw[0].settled, [2, 1]);
}

/// Notices on an older page stay as they were read, although only the newest page comes anew.
#[test]
fn what_was_read_on_an_older_page_stays_read() {
    let mut phone = Phone::with_pages(&[page_of(&[4, 3], Some("a"))]);
    phone.does(Does::More);
    phone.answers(0, &json!({"cursor": "a"}), &page_of(&[2, 1], None));
    taps(&mut phone);
    let what = all(4, &[4, 3, 2, 1]);
    assert_eq!(phone.owed, [(key(0), what.clone())]);
    phone.is_owed(&[(0, what.clone(), false)]);
    phone.is_owed(&[(0, what.clone(), true)]);
    phone.reads(0, &page(&[read_already(4), read_already(3)], Some("a")));
    assert_eq!((phone.rows().len(), phone.unread()), (4, vec![]));

    // The page was closed, and everything that comes from then on is from after that.
    phone.notices.close();
    phone.notices.open(None);
    phone.goes_on();
    phone.reads(0, &page_of(&[4], None));
    assert_eq!(phone.unread(), [(0, 4)]);
}
