//! What ends together with a permission, in the person's language: the heading above such permissions on the page, and what a yes to a
//! question also ends.
//!
//! The rules decide what ends with what, and `permission_words` says it. Nothing is asked of a computer for it, and nothing that the page
//! offers depends on it: each of these permissions has a button of its own, and its computer ends it together with the other one by itself.

use std::sync::Arc;

use card_words::filed;
use permission_words::permissions::{Around, LinkedEndSays, also_ends, linked, linked_ends, sheet};
use permission_words::{App, Device};
use phone_feature::Facts;
use phone_permissions::{Asking, Row};
use phone_views::Millis;

use crate::permissions::{
    AlsoEnding, AlsoEndingWords, AlsoEnds, EndsWithChoice, LinkedHeading, PermissionWarning,
    PermissionsShown,
};

use super::reasons;

/// A heading for each permission with others below it. What a search hasn't found has no place on the page, and so nothing stands below it.
pub(super) fn headings(shown: &PermissionsShown, facts: &Facts) -> Arc<[LinkedHeading]> {
    let (own, found) = match shown {
        PermissionsShown::Holder(page) => (&*page.rows, &[][..]),
        PermissionsShown::Search(page) => (&[][..], &*page.found),
        PermissionsShown::Holders(_) | PermissionsShown::Question => (&[][..], &[][..]),
    };
    let lists = std::iter::once(own).chain(found.iter().map(|found| &*found.rows));
    lists
        .flat_map(|rows| headings_in(rows, facts))
        .collect::<Vec<_>>()
        .into()
}

/// The rules put each permission right below the one that it ends with, so one look at the row before is enough.
fn headings_in<'a>(rows: &'a [Row], facts: &'a Facts) -> impl Iterator<Item = LinkedHeading> + 'a {
    rows.windows(2)
        .filter(|both| both[0].parent.is_none() && both[1].parent.as_ref() == Some(&both[0].key))
        .map(|both| LinkedHeading {
            parent: both[0].key.clone(),
            heading: linked(facts.language, &both[0]),
        })
}

/// What a yes also ends, for each choice of the question. `None` if that's nothing with any of them.
pub(super) fn of_the_question(
    asking: Option<&Asking>,
    facts: &Facts,
    now: Millis,
) -> Option<AlsoEnds> {
    let Some(Asking::Ask(question)) = asking else {
        return None;
    };
    if question.also_ends.is_empty() {
        return None;
    }
    let choices: Vec<EndsWithChoice> = with_words(facts, now, |around| {
        let ends = |choice| linked_ends(question, choice, around);
        let choices = question.choices.iter().map(|choice| EndsWithChoice {
            ends: ends(choice).into_iter().map(in_words).collect(),
        });
        choices.collect()
    });
    let has_any = choices.iter().any(|choice| !choice.ends.is_empty());
    has_any.then(|| AlsoEnds {
        question: question.id,
        heading: also_ends(facts.language),
        choices,
    })
}

/// A lift may make an older permission count again on a computer that hasn't been read.
pub(super) fn warnings(
    asking: Option<&Asking>,
    facts: &Facts,
    now: Millis,
) -> Vec<PermissionWarning> {
    let Some(Asking::Sign(shown)) = asking else {
        return Vec::new();
    };
    if shown.not_known.is_empty() {
        return Vec::new();
    }
    with_words(facts, now, |around| {
        sheet(shown, None, around.app)
            .not_known
            .into_iter()
            .map(|warning| PermissionWarning {
                heading: warning.title,
                text: warning.text,
                reasons: warning
                    .reasons
                    .iter()
                    .filter_map(|reason| reasons::of_warning(reason, facts))
                    .collect(),
            })
            .collect()
    })
}

fn in_words(says: LinkedEndSays) -> AlsoEnding {
    let words = match filed::paragraphs(&says.words.text) {
        Some(paragraphs) => AlsoEndingWords::Ours { paragraphs },
        None => AlsoEndingWords::AsWritten {
            text: says.words.as_written.unwrap_or_default(),
        },
    };
    AlsoEnding {
        words,
        places: says.places,
    }
}

/// Hands on what the app knows. A name that it doesn't know stays unknown, and then the shared words have a neutral one.
pub(super) fn with_words<R>(facts: &Facts, now: Millis, says: impl FnOnce(&Around<'_>) -> R) -> R {
    let computer = |id: &str| {
        let mut all = facts.computers.iter();
        let its = all.find(|its| its.key.as_str() == id)?;
        Some(its.name.name.to_string())
    };
    let fonso = |id: &str| {
        let mut all = facts.fonsos.iter();
        let its = all.find(|its| its.id.as_str() == id)?;
        its.name_at_home.as_ref().map(ToString::to_string)
    };
    let project = |id: &str| facts.projects.get(id).map(ToString::to_string);
    says(&Around {
        app: &App {
            language: facts.language,
            check: facts.check_by,
            device: Device::AndroidPhone,
            computer: &computer,
            fonso: &fonso,
            project: &project,
            workspace: &|_| None,
            provider: &|_| None,
            saved: &|_| None,
        },
        several_computers: facts.computers.len() > 1,
        now,
    })
}

#[cfg(test)]
pub(super) mod tests {
    use phone_permissions::{
        Change, Choice, ComputerName, HolderKey, LinkedEnd, Mail, MailRule, MailTo, OtherRow,
        Question, QuestionId, TheirWords,
    };

    use super::*;

    fn words(text: &str) -> TheirWords {
        TheirWords::of(text, 200).expect("something to read")
    }

    /// A question about a permission with which a rule about mail ends.
    pub(in crate::meeting) fn question(change: Change) -> Question {
        let computer = Arc::new(ComputerName {
            key: "studio".into(),
            name: "studio".into(),
            mark: None,
        });
        let rule = MailRule {
            account: "mila@harbour.example".into(),
            from: ["walks@harbour.example".into()].into(),
            to: MailTo::Address("anna@harbour.example".into()),
            connection: None,
            sent_from: None,
            reads_like_another: true,
        };
        Question {
            id: QuestionId(3),
            change,
            row: "mail".into(),
            holder: HolderKey::Programs,
            holder_name: None,
            needs_id: false,
            held_by: None,
            subject: words("Send mail as Mila"),
            sentence: None,
            names_actions: false,
            read: None,
            mail: None,
            removal_note: None,
            asks_again: false,
            counts_again: Vec::new(),
            also_ends: vec![LinkedEnd {
                row: OtherRow {
                    row: "more".into(),
                    holder: HolderKey::Programs,
                    words: words("Send mail"),
                    names_actions: false,
                    mail: Some(Mail::Rule(rule)),
                },
                on: vec![computer.clone()],
            }],
            choices: vec![Choice::Only(computer)],
            fleet_targets: Vec::new(),
            silent: Vec::new(),
            elsewhere: Vec::new(),
        }
    }

    /// The computer's own words can say less than the rule, so every line of the rule stands there.
    #[test]
    fn a_rule_about_mail_that_ends_is_there_with_all_of_its_lines() {
        let asking = Asking::Ask(Box::new(question(Change::Revoke)));
        let ends = of_the_question(Some(&asking), &Facts::default(), 0).expect("something ends");
        assert_eq!(ends.question, QuestionId(3));
        let AlsoEndingWords::Ours { paragraphs } = &ends.choices[0].ends[0].words else {
            panic!("the app says it");
        };
        let lines = paragraphs.iter().flat_map(|one| &one.lines);
        let lines: Vec<String> = lines.map(sentences::text).collect();
        assert_eq!(lines.len(), 4, "{lines:?}");
        for part in ["mila@", "walks@", "anna@"] {
            assert!(lines.iter().any(|line| line.contains(part)), "{lines:?}");
        }
    }

    #[test]
    fn a_refusal_that_is_taken_back_ends_nothing_else() {
        let asking = Asking::Ask(Box::new(question(Change::AllowAgain)));
        assert_eq!(of_the_question(Some(&asking), &Facts::default(), 0), None);
        assert_eq!(
            of_the_question(Some(&Asking::Reading), &Facts::default(), 0),
            None
        );
    }
}
