//! What no two features may share, and that each of them stays small.

use std::collections::BTreeSet;

use phone_all::{Input, Open, Page, all};
use phone_feature::Parcel;
use phone_wire::operations::{Kind, kind_of};

/// All features together may keep so much. A cheap phone has little room, and the files are read when the app starts.
const ALL_KEEP: usize = 20 * 1_000 * 1_000;

/// And so much for good. All of it is read at each start, before the first page is there.
///
/// Most of it is room that hardly anybody ever needs, above all for signed installations that aren't over. A new feature that only wants to
/// show something sooner gets a few kilobytes.
const ALL_LASTS: usize = 1_056 * 1_024;

/// What a feature keeps, its page and its lanes all stand under its name. So two names that are the same would mix all of it.
#[test]
fn no_two_features_have_the_same_name() {
    let mut names = BTreeSet::new();
    for feature in all() {
        let is_small = |sign: char| sign.is_ascii_lowercase() || sign == '-';
        assert!(!feature.name.is_empty() && feature.name.chars().all(is_small));
        assert!(
            names.insert(feature.name),
            "{} is there twice",
            feature.name
        );
    }
}

/// Two pages with the same button would each show how it stands without knowing of the other one's tap.
#[test]
fn no_two_features_make_the_same_change() {
    let mut changes = BTreeSet::new();
    for feature in all() {
        for change in feature.changes {
            let (service, operation) = *change;
            let kind = kind_of(service, operation);
            assert_eq!(kind, Some(Kind::Change), "{}: {operation}", feature.name);
            assert!(changes.insert(*change), "{operation} is there twice");
        }
    }
}

/// Such a watch takes a place of its service at every computer for the whole time, and a service has only few for all apps.
#[test]
fn one_feature_at_most_has_a_watch_that_always_stands() {
    let all = all();
    let always: Vec<_> = all.iter().filter_map(|feature| feature.always).collect();
    assert!(always.len() <= 1, "{always:?}");
    for (service, operation) in always {
        assert_eq!(
            kind_of(service, operation),
            Some(Kind::Watch),
            "{operation}"
        );
    }
}

/// Two features that tell the app the same kind of thing would overwrite each other, and the whole app would change back and forth.
#[test]
fn what_the_whole_app_hears_belongs_to_one_feature() {
    let mut told = BTreeSet::new();
    for feature in all() {
        for kind in feature.tells {
            assert!(told.insert(*kind), "{kind:?} is told twice");
        }
    }
}

/// Whoever has the phone's key for seals can save something in a vault in its name.
#[test]
fn one_feature_at_most_seals() {
    let all = all();
    let seals: Vec<_> = all.iter().filter(|feature| feature.seals).collect();
    let names: Vec<_> = seals.iter().map(|feature| feature.name).collect();
    assert!(names.len() <= 1, "{names:?}");
}

/// Whoever is in this list has the computers believe that the person still reads the chat below.
#[test]
fn only_the_panel_leaves_the_chat_in_sight() {
    let all = all();
    let over = all.iter().filter(|feature| feature.lies_over_the_chat);
    assert_eq!(over.map(|its| its.name).collect::<Vec<_>>(), ["panel"]);
}

#[test]
fn all_features_together_keep_little() {
    let all = all();
    let keep: usize = all.iter().map(|feature| feature.keeps).sum();
    assert!(keep <= ALL_KEEP, "{keep} bytes");
    let lasts: usize = all.iter().map(|feature| feature.lasts).sum();
    assert!(lasts <= ALL_LASTS, "{lasts} bytes");
}

/// What the screens give goes to the right feature, and what the core gives comes back as its page.
#[test]
fn an_opening_goes_to_its_feature_and_a_page_comes_back() {
    let (name, what) = Open::Small("studio".into()).addressed();
    assert_eq!(name, "small");
    let studio = what.open::<phone_feature::ComputerKey>();
    assert_eq!(studio, Some("studio".into()));
    // The other way round, when a feature opens its page by itself.
    let what = Parcel::new(phone_feature::ComputerKey::from("studio"));
    let Some(Open::Small(studio)) = Open::of("small", what.clone()) else {
        panic!("it opens the example");
    };
    assert_eq!(studio, "studio".into());
    assert!(Open::of("nobody", what).is_none());
    let sort = phone_all::OnSmall::Sort(phone_small::Order::ByTitle);
    let input = Input::Small(sort.clone()).parcel();
    assert_eq!(input.open(), Some(sort));
    let page = phone_small::Page {
        rooms: None,
        order: phone_small::Order::ByTitle,
        ending: None,
        not_done: false,
    };
    let Some(Page::Small(back)) = Page::of("small", Parcel::new(page.clone())) else {
        panic!("it's a page of the example");
    };
    assert_eq!(back, page);
    assert!(Page::of("nobody", Parcel::new(page)).is_none());
    assert!(Page::of("small", Parcel::new("another thing")).is_none());
}
