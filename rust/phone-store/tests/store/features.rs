//! What the features keep, in both files.

use std::sync::Arc;

use phone_store::{Error, KeptOfFeature, SealedOfFeature, sort};
use phone_views::StoreAction;

use crate::support::*;

fn kept(feature: &str, key: &str, computer: Option<&str>, value: &str) -> KeptOfFeature {
    KeptOfFeature {
        feature: feature.into(),
        key: key.into(),
        computer: computer.map(Into::into),
        value: value.into(),
    }
}

/// Each feature has its own limit and its own keys, and none loses anything because of another one.
#[test]
fn of_a_feature_that_keeps_too_much_what_was_not_used_for_the_longest_goes() {
    let folder = Folder::new();
    let cache = folder.open().cache;
    let read = |feature: &str, key: &str| {
        let value = cache.kept_for_a_feature(feature, key).unwrap();
        value.map(|value| String::from_utf8(value).unwrap())
    };
    let keep = |feature, key, value| {
        let one = kept(feature, key, None, value);
        cache.keep_for_a_feature(&one, 10).unwrap();
    };
    keep("shells", "a", "aaaa");
    keep("context", "a", "0123456789");
    keep("shells", "b", "bbbb");
    // It was read, so the other one is the older one now.
    assert_eq!(read("shells", "a").as_deref(), Some("aaaa"));
    keep("shells", "c", "cccc");
    assert_eq!(read("shells", "a").as_deref(), Some("aaaa"));
    assert_eq!(read("shells", "b"), None);
    assert_eq!(read("shells", "c").as_deref(), Some("cccc"));
    assert_eq!(read("context", "a").as_deref(), Some("0123456789"));
    // One that is too large alone costs nothing but its own place.
    keep("shells", "c", "ccccccccccc");
    assert_eq!(read("shells", "c"), None);
    assert_eq!(read("shells", "a").as_deref(), Some("aaaa"));
    cache.drop_for_a_feature("shells", "a").unwrap();
    assert_eq!(read("shells", "a"), None);
    cache.clear().unwrap();
    assert_eq!(read("context", "a"), None);
}

#[test]
fn what_is_about_a_computer_goes_with_it_in_both_files() {
    let folder = Folder::new();
    {
        let store = folder.open();
        for one in [
            kept("shells", "studio's", Some("studio"), "1"),
            kept("shells", "attic's", Some("attic"), "2"),
            kept("shells", "whose", None, "3"),
        ] {
            store.sent.keep_for_a_feature(&one).unwrap();
            store.cache.keep_for_a_feature(&one, 100).unwrap();
        }
        let (sent, cache) = sort(vec![StoreAction::Forget("studio".into())]);
        store.sent.write_settings(&sent).unwrap();
        store.cache.write(&cache).unwrap();
    }
    let store = folder.open();
    let left = [
        kept("shells", "attic's", Some("attic"), "2"),
        kept("shells", "whose", None, "3"),
    ];
    assert_eq!(store.sent.kept_for_features(), Ok(left.to_vec()));
    let cached = |key| store.cache.kept_for_a_feature("shells", key).unwrap();
    assert_eq!(cached("studio's"), None);
    assert_eq!(cached("attic's"), Some(b"2".to_vec()));
    // A new value takes the place of the old one, and a deleted one is gone.
    let new = kept("shells", "whose", Some("attic"), "4");
    store.sent.keep_for_a_feature(&new).unwrap();
    store.sent.drop_for_a_feature("shells", "attic's").unwrap();
    assert_eq!(store.sent.kept_for_features(), Ok(vec![new]));
}

/// The new version of the app begins a new `cache.db`, and here lies what has to outlive that.
#[test]
fn a_new_version_of_the_app_keeps_what_lasts() {
    let folder = Folder::new();
    let choice = kept("shells", "whose", None, "with workers");
    {
        let store = folder.open();
        store.sent.keep_for_a_feature(&choice).unwrap();
        store.cache.keep_for_a_feature(&choice, 100).unwrap();
    }
    let store = phone_store::open(phone_store::Opening {
        folder: folder.path(),
        app_version: "2.0",
        fresh_cache: false,
    })
    .unwrap();
    assert_eq!(store.cache.kept_for_a_feature("shells", "whose"), Ok(None));
    assert_eq!(store.sent.kept_for_features(), Ok(vec![choice]));
    // The person signs out.
    drop(store.cache);
    let sent = Arc::into_inner(Arc::new(store.sent)).unwrap();
    assert_eq!(
        sent.start_over(None).unwrap().kept_for_features(),
        Ok(vec![])
    );
}

#[test]
fn old_deposits_are_deleted_on_start_and_after_an_update() {
    for (app_version, operation) in [("1.0", "Secret"), ("2.0", "Service")] {
        let folder = Folder::new();
        let memory = kept(
            "secrets",
            "memory",
            None,
            r#"{"format":1,"vault":"studio","removals":[]}"#,
        );
        let other = kept("another-feature", "savings", None, "a preference");
        {
            let store = folder.open();
            // The old version stored both deposit methods in one value, keyed by their deposit ids.
            let body = format!(
                r#"{{"01HF7YAT000000000000000001":"{{\"format\":1,\"vault\":\"studio\",\"name\":\"example\",\"operation\":\"{operation}\",\"params\":\"illustrative sealed bytes\",\"since\":1700000000000}}"}}"#
            );
            store
                .sent
                .keep_for_a_feature(&kept("secrets", "savings", None, &body))
                .unwrap();
            store.sent.keep_for_a_feature(&memory).unwrap();
            store.sent.keep_for_a_feature(&other).unwrap();
        }
        let store = phone_store::open(phone_store::Opening {
            folder: folder.path(),
            app_version,
            fresh_cache: false,
        })
        .unwrap();
        assert_eq!(store.sent.kept_for_features(), Ok(vec![memory, other]));
    }
}

/// What was sealed is there after the next start, and one whose seal is broken is still known to have been there.
#[test]
fn what_is_sealed_is_read_by_nobody_else_and_a_broken_seal_is_not_nothing() {
    let folder = Folder::new();
    let words = "signed in the garden";
    let sent = folder.open().sent;
    let one = kept("recovery", "a", Some("studio"), words);
    assert_eq!(sent.seal_for_a_feature(&one), Err(Error::Locked));
    unlock(&sent);
    sent.seal_for_a_feature(&one).unwrap();
    sent.seal_for_a_feature(&kept("recovery", "b", None, "2"))
        .unwrap();
    sent.seal_for_a_feature(&kept("shells", "a", Some("attic"), "3"))
        .unwrap();
    sent.shorten().unwrap();
    drop(sent);
    let file = std::fs::read(folder.file("sent.db")).unwrap();
    let is_there = |its: &str| file.windows(its.len()).any(|part| part == its.as_bytes());
    assert!(is_there("recovery") && !is_there(words));

    let read = || {
        let sent = folder.open().sent;
        unlock(&sent);
        let all = sent.sealed_for_features().unwrap().into_iter();
        let its = |one: SealedOfFeature| {
            let value = one.value.map(|value| value.to_vec());
            let value = value.map(|value| String::from_utf8(value).unwrap());
            (one.feature, one.key, value)
        };
        all.map(its).collect::<Vec<_>>()
    };
    let line = |feature: &str, key: &str, value: Option<&str>| {
        (feature.to_owned(), key.to_owned(), value.map(str::to_owned))
    };
    let all = [
        line("recovery", "a", Some(words)),
        line("recovery", "b", Some("2")),
        line("shells", "a", Some("3")),
    ];
    assert_eq!(read(), all);
    // Under another name it doesn't open.
    let connection = folder.sqlite("sent.db");
    let query = "UPDATE sealed_for_features SET key = 'c' WHERE feature = 'recovery' AND key = 'b'";
    assert_eq!(connection.execute(query, []).unwrap(), 1);
    drop(connection);
    let sent = folder.open().sent;
    // It goes without the key, too, and with its computer.
    sent.drop_sealed_for_a_feature("shells", "a").unwrap();
    let forget = sort(vec![StoreAction::Forget("studio".into())]).0;
    sent.write_settings(&forget).unwrap();
    drop(sent);
    assert_eq!(read(), [line("recovery", "c", None)]);
}

/// An installation that gives many Fonsos many plugins for good keeps all of its signed permissions under one key.
#[test]
fn a_sealed_line_can_have_a_megabyte() {
    let folder = Folder::new();
    let large = kept("catalog", "signed-1", None, &"s".repeat(1 << 20));
    let sent = folder.open().sent;
    unlock(&sent);
    sent.seal_for_a_feature(&large).unwrap();
    drop(sent);
    let sent = folder.open().sent;
    unlock(&sent);
    let all = sent.sealed_for_features().unwrap();
    let [one] = &all[..] else {
        panic!("one line: {}", all.len());
    };
    let value = one.value.as_ref().map(|value| value.to_vec());
    assert_eq!(value, Some(large.value));
}
