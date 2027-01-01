//! What the Fonsos of the toy world have made, and the notes on it.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use phone_all::{Artifacts, ArtifactsPage, OnArtifacts, OpenArtifacts};
use phone_artifacts::Phase;
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{
    Call, ComputerKey, Event, Facts, Failure, Feature, FonsoId, Found, Key, Millis, OpenReview,
    Order, QuestionId, Random,
};
use serde_json::{Value, json};

use crate::by_hand::{PAGE, Phone, computer, facts, fonso};

/// The computers of this world give so few rows at once, so that there are often older ones.
const AT_ONCE: usize = 3;

#[derive(Clone)]
struct Review {
    id: String,
    fonso: FonsoId,
    /// The artifact that it's on. Else it's on a file.
    artifact: Option<String>,
    question: Option<QuestionId>,
    notes: usize,
    answered: Option<Millis>,
}

#[derive(Clone)]
struct Made {
    fonso: FonsoId,
    /// All copies of the file, the newest first. The place of a thing in the list is the number in its id.
    copies: Vec<String>,
}

/// What one computer has, the newest first.
#[derive(Clone, Default)]
struct Shelf {
    reviews: Vec<Review>,
    made: Vec<Made>,
}

/// How often the lives of this test have got to what matters. A page that shows nothing would keep every promise, too.
#[derive(Default)]
struct Reached {
    right: AtomicUsize,
    with_older: AtomicUsize,
    new_replies: AtomicUsize,
    seen: AtomicUsize,
    hidden: AtomicUsize,
    failed: AtomicUsize,
}

/// Up to which answer each review was on the screen, by its Fonso.
type Seen = BTreeMap<(FonsoId, String), Millis>;

#[derive(Default)]
struct Computers {
    last: i64,
    shelves: BTreeMap<ComputerKey, Shelf>,
    /// The questions that wait.
    questions: Vec<(FonsoId, QuestionId)>,
    on_the_screen: Option<OpenReview>,
    /// What the phone was told of it.
    seen: Mutex<Seen>,
    is_hidden: AtomicBool,
    /// The page was opened with another tab in front. When the app begins anew, the screen opens it with the same words.
    was_hidden: bool,
    was_wrong: bool,
    reached: Arc<Reached>,
}

fn number(id: &str) -> i64 {
    let number = id.rsplit('-').next().and_then(|number| number.parse().ok());
    number.expect("each id ends with a number")
}

impl Review {
    fn row(&self) -> Value {
        let subject = match &self.artifact {
            Some(id) => json!({"kind": "artifact", "artifact": id, "ask": "ask-of-it"}),
            None => json!({"kind": "file", "path": format!("/garden/{}.md", self.id)}),
        };
        let changed = self.answered.unwrap_or_default().max(number(&self.id));
        json!({
            "id": self.id, "agentId": self.fonso.as_str(), "subject": subject, "title": self.id,
            "askId": self.question.as_ref().map(QuestionId::as_str), "createdAtMs": number(&self.id),
            "updatedAtMs": changed, "notes": self.notes, "openNotes": self.notes,
            "lastAgentReplyAtMs": self.answered,
        })
    }

    fn waits(&self, facts: &Facts) -> bool {
        let its = |question: &QuestionId| {
            let mut waiting = facts.questions.iter();
            waiting.any(|(fonso, its)| *fonso == self.fonso && its == question)
        };
        self.question.as_ref().is_some_and(its)
    }
}

impl Made {
    fn row(&self) -> Value {
        let copies = self.copies.iter().map(|id| json!({ "artifactId": id }));
        json!({
            "artifact_id": self.copies[0], "agentId": self.fonso.as_str(), "title": "a picture",
            "kind": "file", "mime": "image/png", "sealed": true, "created_at": number(&self.copies[0]),
            "copies": copies.collect::<Vec<_>>(),
        })
    }
}

/// A page of the rows of this Fonso, and the way on.
fn page_of(rows: Vec<(i64, Value)>, before: Option<i64>, name: &str) -> Value {
    let rows = rows.into_iter();
    let mut rows = rows.filter(|(at, _)| before.is_none_or(|before| *at < before));
    let page: Vec<_> = rows.by_ref().take(AT_ONCE).collect();
    let next = page.last().filter(|_| rows.next().is_some());
    let next = next.map(|(at, _)| at.to_string());
    let page: Vec<_> = page.into_iter().map(|(_, row)| row).collect();
    json!({ name: page, "nextCursor": next })
}

impl Computers {
    fn next(&mut self, kind: &str) -> String {
        self.last += 1;
        format!("{kind}-{}", self.last)
    }

    /// Something is made, noted, asked, answered or looked at.
    fn goes_on(&mut self, dice: &mut Dice) {
        let computer: ComputerKey = format!("{:064x}", dice.below(3) + 1).into();
        let fonso: FonsoId = format!("fonso-{}", dice.below(4)).into();
        let mut shelf = self.shelves.remove(&computer).unwrap_or_default();
        let nth = dice.below(shelf.reviews.len().max(1));
        match dice.below(9) {
            0 | 1 => {
                let copies = vec![self.next("art")];
                shelf.made.insert(0, Made { fonso, copies });
            }
            // The same file is made once more.
            2 if !shelf.made.is_empty() => {
                let mut its = shelf.made.remove(dice.below(shelf.made.len()));
                its.copies.insert(0, self.next("art"));
                shelf.made.insert(0, its);
            }
            3 | 4 => {
                let its = shelf.made.iter().filter(|its| its.fonso == fonso);
                let its: Vec<_> = its.flat_map(|its| its.copies.clone()).collect();
                let question = dice.once_in(3).then(|| self.next("ask").into());
                self.questions
                    .extend(question.clone().map(|its| (fonso.clone(), its)));
                let review = Review {
                    id: self.next("rv"),
                    artifact: dice.one_of(&its).filter(|_| !dice.once_in(4)).cloned(),
                    fonso,
                    question,
                    notes: dice.below(3),
                    answered: None,
                };
                shelf.reviews.insert(0, review);
            }
            5 | 6 => {
                self.last += 1;
                if let Some(its) = shelf.reviews.get_mut(nth) {
                    its.answered = Some(self.last);
                }
            }
            7 if !self.questions.is_empty() => {
                let nth = dice.below(self.questions.len());
                self.questions.remove(nth);
            }
            _ => self.on_the_screen = None,
        }
        self.shelves.insert(computer, shelf);
    }

    /// The person looks at some of the newest notes, and sometimes older ones than those that the computer has stand there.
    fn looks_at_notes(&mut self, computer: &ComputerKey, fonso: &FonsoId, dice: &mut Dice) {
        let shelf = self.shelves.get(computer);
        let its = shelf.into_iter().flat_map(|its| &its.reviews);
        let its: Vec<_> = its
            .filter(|its| its.fonso == *fonso)
            .take(AT_ONCE)
            .collect();
        self.on_the_screen = dice.one_of(&its).map(|its| OpenReview {
            computer: computer.clone(),
            fonso: fonso.clone(),
            review: its.id.as_str().into(),
            answered_at: its.answered.filter(|_| !dice.once_in(4)),
        });
    }

    fn hears_of_the_screen(&self, facts: &Facts) {
        if let Some(open) = &facts.open_review {
            let key = (open.fonso.clone(), open.review.to_string());
            let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
            let until = seen.entry(key).or_default();
            *until = (*until).max(open.answered_at.unwrap_or_default());
        }
    }
}

impl Toy for Computers {
    type Feature = Artifacts;

    fn begins(&self, random: Random) -> Artifacts {
        self.is_hidden.store(self.was_hidden, Ordering::Relaxed);
        Artifacts::new(random)
    }

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<OpenArtifacts> {
        self.was_hidden = dice.once_in(4);
        self.is_hidden.store(self.was_hidden, Ordering::Relaxed);
        let fonso = dice.one_of(&facts.fonsos)?;
        if let Some(computer) = fonso.on.and_then(|on| facts.computer(on)) {
            // They come from there to the list.
            self.looks_at_notes(&computer.key, &fonso.id, dice);
        }
        Some(OpenArtifacts {
            fonso: fonso.id.clone(),
            is_in_front: !self.was_hidden,
        })
    }

    fn does(&mut self, page: &ArtifactsPage, dice: &mut Dice) -> Option<OnArtifacts> {
        let is_hidden = self.is_hidden.get_mut();
        if *is_hidden || dice.once_in(6) {
            *is_hidden = !*is_hidden;
            return Some(OnArtifacts::InFront(!*is_hidden));
        }
        if page.has_failed {
            return Some(OnArtifacts::TryAgain);
        }
        page.has_more.then_some(OnArtifacts::Older)
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let params: Value = serde_json::from_str(&call.params).expect("JSON");
        self.was_wrong |= params["limit"] != 50 || params.get("include").is_some();
        let before = params["cursor"].as_str();
        let before = before.map(|before| before.parse().expect("one of ours"));
        let shelf = self.shelves.get(computer).cloned().unwrap_or_default();
        let body = if call.operation == "review.list" {
            let its = |review: &&Review| params["agent"] == review.fonso.as_str();
            let its = shelf.reviews.iter().filter(its);
            page_of(
                its.map(|its| (number(&its.id), its.row())).collect(),
                before,
                "reviews",
            )
        } else {
            let its = |made: &&Made| params["agentId"] == made.fonso.as_str();
            let its = shelf.made.iter().filter(its);
            page_of(
                its.map(|its| (number(&its.copies[0]), its.row())).collect(),
                before,
                "items",
            )
        };
        Said::Body(body.to_string().into())
    }

    fn frame(&mut self, _: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        None
    }

    fn changes(&mut self, _: &ComputerKey, _: &Call) -> Said {
        self.was_wrong = true;
        Said::Refused("it_only_reads")
    }

    fn questions(&self) -> Vec<(FonsoId, QuestionId)> {
        self.questions.clone()
    }

    fn open_review(&self) -> Option<OpenReview> {
        self.on_the_screen.clone()
    }

    fn moves(&mut self, dice: &mut Dice) {
        for _ in 0..4 {
            self.goes_on(dice);
        }
    }

    fn holds(&self, page: Option<&ArtifactsPage>, facts: &Facts) -> Result<(), String> {
        self.hears_of_the_screen(facts);
        if self.was_wrong {
            return Err("it has asked for something else than the two lists".to_owned());
        }
        let Some(page) = page else { return Ok(()) };
        let rows = || page.new_replies.iter().chain(&*page.recent);
        let keys: BTreeSet<_> = rows().map(|row| &row.key).collect();
        match keys.len() == rows().count() && keys.len() == page.count as usize {
            true => Ok(()),
            false => Err("something stands there twice".to_owned()),
        }
    }

    fn is_right(
        &self,
        what: &OpenArtifacts,
        page: &ArtifactsPage,
        facts: &Facts,
    ) -> Result<(), String> {
        self.hears_of_the_screen(facts);
        let at = facts.fonso(&what.fonso).and_then(|fonso| fonso.on);
        let Some(at) = at.and_then(|at| facts.computer(at)) else {
            return Ok(());
        };
        if !page.is_there {
            return Err("the tab is gone, and the computer has both lists".to_owned());
        }
        if self.is_hidden.load(Ordering::Relaxed) {
            return Ok(());
        }
        if page.has_failed {
            self.reached.failed.fetch_add(1, Ordering::Relaxed);
            return Ok(());
        }
        if page.phase != Phase::Read {
            return Err("it's still being read".to_owned());
        }
        let shelf = self.shelves.get(&at.key).cloned().unwrap_or_default();
        let new: BTreeSet<&str> = page.new_replies.iter().map(|row| &*row.key).collect();
        let shown: BTreeSet<&str> = page.recent.iter().map(|row| &*row.key).collect();
        let is_shown = |key: &str| new.contains(key) || shown.contains(key);

        // What stands there of each list has no hole, and what was read again is as the computer has it.
        let reviews = shelf.reviews.iter().filter(|its| its.fonso == what.fonso);
        let reviews: Vec<_> = reviews.collect();
        let seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
        let mut is_over = false;
        for (nth, review) in reviews.iter().enumerate() {
            let key = format!("review:{}", review.id);
            if review.waits(facts) {
                self.reached.hidden.fetch_add(1, Ordering::Relaxed);
                if is_shown(&key) {
                    return Err(format!("{key} stands above the list, and here, too"));
                }
                continue;
            }
            is_over |= !is_shown(&key);
            if is_over && (is_shown(&key) || nth < AT_ONCE || !page.has_more) {
                return Err(format!("{key} is missing, or something above it"));
            }
            if nth >= AT_ONCE {
                continue;
            }
            let until = seen.get(&(review.fonso.clone(), review.id.clone()));
            let is_new = review
                .answered
                .is_some_and(|at| until.is_none_or(|until| at > *until));
            if new.contains(&*key) != is_new {
                return Err(format!(
                    "{key} is new: {is_new}, answered at {:?}, seen until {until:?}",
                    review.answered
                ));
            }
            let count = if is_new {
                &self.reached.new_replies
            } else {
                &self.reached.seen
            };
            count.fetch_add(usize::from(review.answered.is_some()), Ordering::Relaxed);
        }
        let made = shelf.made.iter().filter(|its| its.fonso == what.fonso);
        let mut is_over = false;
        for (nth, made) in made.enumerate() {
            let is_on_it = |review: &&&Review| {
                let its = review.artifact.as_ref();
                its.is_some_and(|its| made.copies.contains(its))
            };
            let reviewed: Vec<_> = reviews.iter().filter(is_on_it).collect();
            let key = format!("artifact:{}", made.copies[0]);
            let old = made.copies[1..].iter().map(|id| format!("artifact:{id}"));
            let mut old = old.filter(|old| is_shown(old));
            if nth < AT_ONCE && old.next().is_some() {
                return Err(format!("{key} stands there with an older copy, too"));
            }
            // A review that isn't read yet, nobody can know of.
            let known = reviewed.iter().any(|its| {
                let nth = reviews.iter().position(|one| one.id == its.id);
                nth.is_some_and(|nth| nth < AT_ONCE) || is_shown(&format!("review:{}", its.id))
            });
            if known && is_shown(&key) {
                return Err(format!("{key} stands there beside its review"));
            }
            if !reviewed.is_empty() {
                continue;
            }
            is_over |= !is_shown(&key);
            if is_over && (is_shown(&key) || nth < AT_ONCE || !page.has_more) {
                return Err(format!("{key} is missing, or something above it"));
            }
        }
        self.reached.right.fetch_add(1, Ordering::Relaxed);
        let has_older = page.count as usize > 2 * AT_ONCE;
        self.reached
            .with_older
            .fetch_add(usize::from(has_older), Ordering::Relaxed);
        Ok(())
    }
}

#[test]
fn the_artifacts_keep_every_promise() {
    let reached = Arc::new(Reached::default());
    let computers = |dice: &mut Dice| {
        let mut computers = Computers {
            reached: reached.clone(),
            ..Computers::default()
        };
        (0..300).for_each(|_| computers.goes_on(dice));
        computers
    };
    run(computers, 0..1_000);
    let counts = [
        &reached.right,
        &reached.with_older,
        &reached.new_replies,
        &reached.seen,
        &reached.hidden,
    ];
    let counts = counts.map(|count| count.load(Ordering::Relaxed));
    assert!(counts.iter().all(|count| *count > 50), "{counts:?}");
    let failed = reached.failed.load(Ordering::Relaxed);
    assert!(
        failed * 10 < counts[0],
        "{failed} pages have failed, and {} are right",
        counts[0]
    );
}

/// The person comes from the notes back to the list, and what they have read there isn't new any more.
#[test]
fn a_review_that_was_on_the_screen_is_not_new_when_the_person_comes_back() {
    let studio = computer(1, "studio", Some(5));
    let known = Facts {
        fonsos: Arc::new([fonso("ada", "Ada", Some(studio.id))]),
        ..facts(std::slice::from_ref(&studio))
    };
    let mut phone = Phone::new(Artifacts::new(Random::system()), known.clone());
    phone.hears(Event::Found(Key::lasting("seen"), Found::Nothing));
    let open = OpenArtifacts {
        fonso: "ada".into(),
        is_in_front: true,
    };
    let orders = phone.hears(Event::Opened(PAGE, open));
    let asked = orders.iter().filter_map(|order| match order {
        Order::Ask {
            number,
            session,
            call,
            ..
        } => Some((*number, *session, call.operation)),
        _ => None,
    });
    let asked: Vec<_> = asked.collect();
    let [
        (reviews, 5, "review.list"),
        (made, 5, "artifact.list_for_user"),
    ] = asked[..]
    else {
        panic!("{asked:?}")
    };
    let review = Review {
        id: "rv-1".to_owned(),
        fonso: "ada".into(),
        artifact: None,
        question: None,
        notes: 1,
        answered: Some(70),
    };
    let body = page_of(vec![(1, review.row())], None, "reviews");
    phone.hears(Event::Answered(reviews, Ok(body.to_string().into())));
    let body = page_of(Vec::new(), None, "items");
    phone.hears(Event::Answered(made, Ok(body.to_string().into())));
    assert_eq!(phone.page().new_replies.len(), 1);

    phone.hears(Event::Input(PAGE, OnArtifacts::InFront(false)));
    let open_review = Some(OpenReview {
        computer: studio.key.clone(),
        fonso: "ada".into(),
        review: "rv-1".into(),
        answered_at: Some(70),
    });
    let orders = phone.learns(Facts {
        open_review,
        ..known.clone()
    });
    assert!(
        matches!(&orders[..], [Order::Keep { about: None, .. }]),
        "{orders:?}"
    );
    phone.learns(known);
    phone.hears(Event::Input(PAGE, OnArtifacts::InFront(true)));
    assert_eq!(
        (phone.page().new_replies.len(), phone.page().recent.len()),
        (0, 1)
    );
}

#[test]
fn review_news_cold_start_uses_two_keys_and_sign_out_has_no_read_history() {
    use phone_views::ReadDocument;

    let known = Facts::default();
    let mut phone = Phone::new(Artifacts::new(Random::system()), known.clone());
    assert!(
        phone
            .hears(Event::Found(Key::lasting("seen"), Found::Nothing))
            .is_empty()
    );
    let orders = phone.hears(Event::Found(
        Key::lasting("opened-documents"),
        Found::Nothing,
    ));
    assert!(
        matches!(orders.as_slice(), [Order::ReviewSeen(seen)] if seen.answers.is_empty() && seen.documents.is_empty())
    );
    let open_review = OpenReview {
        computer: "studio".into(),
        fonso: "ada".into(),
        review: "rv-1".into(),
        answered_at: Some(70),
    };
    let document = ReadDocument {
        fonso: "ada".into(),
        question: "ask-1".into(),
        artifact: "current".into(),
    };
    let shown = Facts {
        in_front: true,
        open_review: Some(open_review.clone()),
        open_question_document: Some(document.clone()),
        ..known.clone()
    };
    let orders = phone.learns(shown.clone());
    let [
        Order::Keep {
            key: first,
            value: Some(answers),
            ..
        },
        Order::Keep {
            key: second,
            value: Some(documents),
            ..
        },
        Order::ReviewSeen(seen),
    ] = orders.as_slice()
    else {
        panic!("{orders:?}");
    };
    assert_eq!(first, &Key::lasting("seen"));
    assert_eq!(second, &Key::lasting("opened-documents"));
    assert_eq!(answers, br#"[["ada","rv-1",70]]"#);
    assert_eq!(seen.documents.as_slice(), std::slice::from_ref(&document));
    assert!(
        phone.learns(shown).is_empty(),
        "no second snapshot for the same display"
    );

    let mut restarted = Phone::new(Artifacts::new(Random::system()), known.clone());
    let orders = restarted.hears(Event::Found(
        Key::lasting("opened-documents"),
        Some(documents.clone()).into(),
    ));
    assert!(
        orders.is_empty(),
        "one key alone must not publish the history"
    );
    let orders = restarted.hears(Event::Found(
        Key::lasting("seen"),
        Some(answers.clone()).into(),
    ));
    let [Order::ReviewSeen(seen)] = orders.as_slice() else {
        panic!("{orders:?}");
    };
    assert_eq!(seen.until(&"ada".into(), "rv-1"), Some(70));
    assert_eq!(seen.until(&"bo".into(), "rv-1"), None);
    assert_eq!(seen.documents, [document]);
    let older = OpenReview {
        answered_at: Some(69),
        ..open_review
    };
    assert!(
        restarted
            .learns(Facts {
                open_review: Some(older),
                ..known.clone()
            })
            .is_empty(),
        "an older cached review cannot lower the watermark"
    );

    let mut after_sign_out = Phone::new(Artifacts::new(Random::system()), known);
    after_sign_out.hears(Event::Found(Key::lasting("seen"), Found::Nothing));
    let orders = after_sign_out.hears(Event::Found(
        Key::lasting("opened-documents"),
        Found::Nothing,
    ));
    assert!(
        matches!(orders.as_slice(), [Order::ReviewSeen(seen)] if seen.answers.is_empty() && seen.documents.is_empty())
    );
}

/// A computer that is paired and can't be asked says nothing about its lists.
#[test]
fn a_lost_answer_is_no_word_about_the_tab() {
    let studio = computer(1, "studio", Some(5));
    let known = Facts {
        fonsos: Arc::new([fonso("ada", "Ada", Some(studio.id))]),
        ..facts(&[studio])
    };
    let mut phone = Phone::new(Artifacts::new(Random::system()), known);
    let open = OpenArtifacts {
        fonso: "ada".into(),
        is_in_front: true,
    };
    for order in phone.hears(Event::Opened(PAGE, open)) {
        if let Order::Ask { number, .. } = order {
            phone.hears(Event::Answered(number, Err(Failure::Lost)));
        }
    }
    let page = phone.page();
    assert!(page.is_there && page.has_failed && page.phase == Phase::Reading);
}
