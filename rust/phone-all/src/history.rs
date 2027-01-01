//! Joins [`phone_history`] to the core: who allowed what, when, and from where, on all computers, and deleting it on one.
//!
//! **Nothing of it is kept or written into a record.** A copy on every phone would outlive its deletion.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use card_words::filed;
use permission_words::{App, CheckBy, Device, Heading, Reading, Sentence, history};
use phone_feature::causes::{self, Language, Reasons, Trouble, Wanted};
use phone_feature::{
    Call, Change, CheckFor, Checked, Computer, ComputerKey, Event, Face, Facts, Failure, Feature,
    FonsoId, LONGEST_CHECK, Lane, Millis, Now, Number, Numbers, Offer, Order, PageNumber, Patience,
    Portrait, PortraitSize, Random, Reach, Session, Tap, TapEnd, Whose as Of,
};
use phone_history::{
    Answer, AskId, By, CallId, Came, CardText, Choices, Computer as Told, DELETE, Deleting, End,
    Fonso, HISTORY, History as Rules, Missing, More, Named, Order as Does, Page, Question,
    QuestionId, Row, RowKey, Unexpected, Who, Whose, Why,
};
use phone_wire::services::CINGULATE;
use sentences::{Filling, Of as OfWhat};

use crate::faces::FaceOf;
use crate::reasoned::Reasoned;

type Orders = Vec<Order<OpenHistory, HistoryPage>>;

/// Opens the page "History".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenHistory {
    /// The Fonso whose page it is, or `None` for that of all.
    pub fonso: Option<FonsoId>,
}

/// What the person does on the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnHistory {
    /// They pull the page down to read everything anew.
    Refresh,
    /// They are at the end of the list or close to it. **The screen says it again after each new page while they are there.**
    More,
    /// "Answered by".
    ChooseBy(Whose),
    /// One Fonso, or `None` for all of them. On the page of one Fonso it changes nothing.
    ChooseFonso(Option<FonsoId>),
    /// "Show all".
    ShowAll,
    /// They tap a row, and its answer opens over the list.
    Open(RowKey),
    /// They leave that answer.
    Close,
    /// "Delete history…" for this computer. The question about it is in the next page.
    PressDelete(ComputerKey),
    /// They say yes to this question. Android checks who they are then, and **the page has to stay open meanwhile.**
    Delete(QuestionId),
    /// They say no to it.
    Dismiss,
    /// They have read what became of deleting on this computer.
    PutAway(ComputerKey),
}

/// The page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryPage {
    /// The list and everything around it.
    pub its: Arc<Page>,
    /// What the app says around it, in the person's language.
    pub words: Arc<HistoryWords>,
    /// The answer that lies open over the list.
    pub answer: Option<Arc<OpenAnswer>>,
    /// "Delete the history on studio?"
    pub question: Option<Question>,
    /// The faces of all Fonsos that the page names, in the size of a row, each once. For the list, the answer and the choice above the
    /// list.
    pub faces: Arc<[FaceOf]>,
    /// Why answers are missing or a delete was refused, where a computer has said it. Only what has a reason is here, and each at most
    /// once. **It explains and decides nothing.**
    pub troubles: Arc<[HistoryTrouble]>,
}

/// A reason that a computer gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryTrouble {
    /// What it's about.
    pub about: AboutHistory,
    /// The computer.
    pub computer: ComputerKey,
    /// The reason, below the words about the same thing.
    pub trouble: Trouble,
}

/// What on the page a reason is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AboutHistory {
    /// The note that the answers of the computer [can't be reached](Missing::Unreached), or [can't be shown](Missing::Refused).
    Note,
    /// What became of [deleting](Deleting::Refused) there.
    Deletion,
}

/// One answer in full.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenAnswer {
    /// The answer.
    pub its: Answer,
    /// The face of the Fonso that asked, or whose worker did, in the size of a head. `None` when no Fonso asked.
    pub face: Option<Face>,
    /// What the app says on this page.
    pub words: AnswerWords,
}

/// A line that says who asked, or whom something was for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnswerByline {
    /// A sentence the app can draw in its own language.
    Words {
        /// The words with any names kept separate.
        sentence: Sentence,
    },
    /// The computer's label, when it has no words the app can read.
    AsWritten {
        /// The label as filed.
        text: String,
    },
}

/// The app's own words around the list. **What was asked for and what was answered are the computer's words as long as it has some,** and the
/// screen draws them from the [`Page`]. Here stands only what the app says itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryWords {
    /// The name of the page.
    pub title: Sentence,
    /// Above the choice of who answered.
    pub answered_by: Sentence,
    /// What there is to choose there.
    pub by: Vec<(Whose, Sentence)>,
    /// The Fonso that is chosen, or all of them.
    pub fonso: Sentence,
    /// All of them, as the first choice.
    pub all_fonsos: Sentence,
    /// The name of each of [`Page::fonsos`], in the same order.
    pub fonsos: Vec<Sentence>,
    /// What stands in the place of the rows. `None` when there are some.
    pub empty: Option<Sentence>,
    /// The button beside it that takes the choices back, where that helps.
    pub show_all: Option<Sentence>,
    /// Below the last row, while older answers are read.
    pub older: Option<Sentence>,
    /// One for each of [`Page::notes`], in the same order.
    pub notes: Vec<HistoryLines>,
    /// How everything is read once more, below notes with which that can help.
    pub pull: Option<Sentence>,
    /// "Delete history on studio…", one for each of [`Page::can_delete`], in the same order.
    pub delete: Vec<Sentence>,
    /// One for each of [`Page::deletions`], in the same order.
    pub deletions: Vec<HistoryLines>,
    /// One for each of [`Page::rows`], in the same order.
    pub rows: Vec<Arc<HistoryRowWords>>,
    /// Those of [`HistoryPage::question`].
    pub question: Option<HistoryQuestionWords>,
}

/// A line, and what stands below it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryLines {
    /// What stands first.
    pub title: Sentence,
    /// What stands below it.
    pub text: Option<Sentence>,
}

/// What the app says in one row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryRowWords {
    /// What was asked for, when the computer has no words for it.
    pub title: Option<Sentence>,
    /// Who asked and whom it's for, side by side. Empty when it's about no Fonso.
    pub asker: Vec<AnswerByline>,
    /// What was answered, when the computer has no words for it. **It never says "allowed" when nobody knows that.**
    pub answer: Option<Sentence>,
    /// Who answered or from where, and on which computer where two rows would read the same without it.
    pub by: Sentence,
}

/// The question before a history is deleted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryQuestionWords {
    /// "Delete the history on studio?"
    pub title: Sentence,
    /// What goes and what stays, one paragraph for each.
    pub paragraphs: Vec<Sentence>,
    /// The button for the yes. It says how this phone checks the person.
    pub button: Sentence,
}

/// The app's own words on the page of one answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnswerWords {
    /// The title of the page.
    pub page: Sentence,
    /// What was asked for, when the computer has no words for it.
    pub title: Option<Sentence>,
    /// Who asked and where, and whom it was for. A change that the person made has no asker.
    pub byline: Vec<AnswerByline>,
    /// What stands above the allowed part of an answer that also refused something.
    pub allowed_heading: Option<Sentence>,
    /// What stands above the refused part, when there is one.
    pub refused_heading: Option<Sentence>,
    /// Above the answer: whose it is.
    pub heading: Sentence,
    /// What was answered, when the computer has no words for it.
    pub answer: Option<Sentence>,
    /// Beside the moment of the answer.
    pub moment: Sentence,
    /// Where it came from.
    pub from: AnswerFact,
    /// That the person was checked. `None` when nothing is known of it.
    pub verified: Option<AnswerFact>,
    /// That this isn't all of it, one line for each reason.
    pub notes: Vec<Sentence>,
    /// The way to what each of [`Answer::permissions_of`] may do now, in the same order.
    pub permissions: Vec<Sentence>,
}

/// What it is, and beside it how it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnswerFact {
    /// What it is.
    pub label: Sentence,
    /// How it is.
    pub value: Sentence,
}

impl From<(Sentence, Sentence)> for AnswerFact {
    fn from((label, value): (Sentence, Sentence)) -> Self {
        Self { label, value }
    }
}

/// The names in the history come with it, and it's about nothing else that would need a name from the app.
fn with_app<R>(language: Language, check: CheckBy, says: impl FnOnce(&App<'_>) -> R) -> R {
    says(&App {
        language,
        check,
        device: Device::AndroidPhone,
        computer: &|_| None,
        fonso: &|_| None,
        project: &|_| None,
        workspace: &|_| None,
        provider: &|_| None,
        saved: &|_| None,
    })
}

/// Whether the computer has words of its own there.
fn says_something(text: Option<&CardText>) -> bool {
    text.is_some_and(|its| !its.text.trim().is_empty())
}

/// A shared sentence for something that the computer hasn't said.
fn own_sentence(reading: Reading) -> Option<Sentence> {
    filed::paragraphs(&reading.text)?
        .into_iter()
        .flat_map(|one| one.lines)
        .next()
}

/// The lines of a reading, or only those of its first paragraph.
fn bylines(reading: Reading, is_short: bool) -> Vec<AnswerByline> {
    let Some(paragraphs) = filed::paragraphs(&reading.text) else {
        let text = reading.as_written.into_iter();
        return text.map(|text| AnswerByline::AsWritten { text }).collect();
    };
    let most = if is_short { 1 } else { paragraphs.len() };
    let lines = paragraphs.into_iter().take(most).flat_map(|one| one.lines);
    lines
        .map(|sentence| AnswerByline::Words { sentence })
        .collect()
}

impl From<Heading> for HistoryLines {
    fn from(says: Heading) -> Self {
        Self {
            title: says.title,
            text: says.text,
        }
    }
}

impl HistoryRowWords {
    fn new(row: &Row, app: &App<'_>) -> Self {
        let says = history::row(row, app);
        let asker = says.asker.into_iter();
        Self {
            title: (!says_something(row.asked.as_ref()))
                .then(|| own_sentence(says.title))
                .flatten(),
            asker: asker.flat_map(|one| bylines(one, true)).collect(),
            answer: (!says_something(row.given.answer.as_ref()))
                .then(|| own_sentence(says.answer))
                .flatten(),
            by: says.by,
        }
    }
}

impl AnswerWords {
    /// The words for this answer.
    pub fn new(its: &Answer, language: Language) -> Self {
        let says = with_app(language, CheckBy::ThenVerify, |app| {
            history::answer(its, app)
        });
        let head = says.head.into_iter().flat_map(|one| bylines(one, false));
        let for_whom = says.for_whom.into_iter();
        let for_whom = for_whom.map(|sentence| AnswerByline::Words { sentence });
        // The shared words take the title before the summary, also when it's an empty one.
        let asked = its.title.as_ref().or(its.summary.as_ref());
        Self {
            page: says.page,
            title: (!says_something(asked))
                .then(|| own_sentence(says.title))
                .flatten(),
            byline: head.chain(for_whom).collect(),
            allowed_heading: says.allowed_heading,
            refused_heading: says.refused_heading,
            heading: says.heading,
            answer: (!says_something(its.given.answer.as_ref()))
                .then(|| own_sentence(says.answer))
                .flatten(),
            moment: says.when.0,
            from: says.from.into(),
            verified: says.verified.map(Into::into),
            notes: says.notes,
            permissions: says.permissions,
        }
    }
}

/// The words of the rows that were made last. A long list comes again whole with every page of older answers, and a row that is the same
/// piece as before says the same.
#[derive(Debug, Default)]
struct SaidRows {
    language: Option<Language>,
    /// By where the row lies in memory. It's kept beside its words, so no other one can come to lie there.
    rows: HashMap<usize, (Arc<Row>, Arc<HistoryRowWords>)>,
}

impl SaidRows {
    fn of(&mut self, rows: &[Arc<Row>], app: &App<'_>) -> Vec<Arc<HistoryRowWords>> {
        let mut before = std::mem::take(&mut self.rows);
        if self.language.replace(app.language) != Some(app.language) {
            before.clear();
        }
        let words = rows.iter().map(|row| {
            let place = Arc::as_ptr(row).addr();
            let known = before.remove(&place).map(|(_, words)| words);
            let words = known.unwrap_or_else(|| Arc::new(HistoryRowWords::new(row, app)));
            self.rows.insert(place, (row.clone(), words.clone()));
            words
        });
        words.collect()
    }
}

/// The name of a Fonso by itself, as the shared words put it into the choice above the list.
fn name_alone(its: &Named, app: &App<'_>) -> Sentence {
    let name = its.name.as_deref();
    let name = name.and_then(|name| Filling::name(name, OfWhat::Fonso, Some(its.id.as_str())));
    let Some(name) = name else {
        // They have a word for one without a name, and give it only for the one that is chosen.
        let only = Page {
            rows: Arc::new([]),
            choices: Choices {
                by: Whose::default(),
                fonso: Some(its.id.clone()),
            },
            is_about_one: false,
            fonsos: Arc::new([its.clone()]),
            is_reading: false,
            is_refreshing: false,
            more: More::None,
            empty: None,
            notes: Vec::new(),
            can_delete: Vec::new(),
            deletions: Vec::new(),
        };
        return history::page(&only, app).fonso;
    };
    Sentence {
        language: app.language,
        pieces: name.pieces().to_vec(),
    }
}

impl HistoryWords {
    fn new(page: &Page, question: Option<&Question>, said: &mut SaidRows, app: &App<'_>) -> Self {
        let says = history::page(page, app);
        let (answered_by, by) = says.answered_by;
        let (empty, show_all) = says
            .empty
            .map_or((None, None), |(why, all)| (Some(why), all));
        // The way to read again comes last, without a computer of its own.
        let mut notes: Vec<HistoryLines> = says.notes.into_iter().map(Into::into).collect();
        let pull = (notes.len() > page.notes.len()).then(|| notes.pop());
        let deletions = page.deletions.iter();
        Self {
            title: says.title,
            answered_by,
            by,
            fonso: says.fonso,
            all_fonsos: says.all_fonsos,
            fonsos: page.fonsos.iter().map(|one| name_alone(one, app)).collect(),
            empty,
            show_all,
            older: says.older,
            notes,
            pull: pull.flatten().map(|last| last.title),
            delete: says.delete,
            deletions: deletions
                .map(|one| history::deletion(one, app).into())
                .collect(),
            rows: said.of(&page.rows, app),
            question: question.map(|question| {
                let says = history::question(question, app);
                HistoryQuestionWords {
                    title: says.title,
                    paragraphs: says.paragraphs,
                    button: says.button,
                }
            }),
        }
    }

    /// The words for this page, for a test that has made the page itself.
    #[doc(hidden)]
    pub fn of(
        page: &Page,
        question: Option<&Question>,
        language: Language,
        check: CheckBy,
    ) -> Self {
        with_app(language, check, |app| {
            Self::new(page, question, &mut SaidRows::default(), app)
        })
    }
}

/// What a number of ours stands for. The ids are the crate's own.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ordered {
    Reading(AskId),
    Check(CallId),
    Delete(CallId),
}

/// A reading that the rules wait for.
#[derive(Debug)]
struct ListReading {
    id: AskId,
    computer: ComputerKey,
    params: String,
    /// It waits for a session until then.
    until: Millis,
    /// In which session it was asked, and when. `None` while it waits.
    asked: Option<(Session, Millis)>,
}

/// The rules, and what they needn't know: numbers, sessions, pictures and the number of the page.
#[derive(Debug, Default)]
pub struct History {
    rules: Rules,
    numbers: Numbers<Ordered>,
    readings: Vec<ListReading>,
    /// How long each computer may take. One that is slow doesn't change what the others get.
    patience: BTreeMap<ComputerKey, Patience>,
    /// Why the history couldn't be asked on a computer that is there. When the computer has refused, the rules have the reason.
    not_there: Reasoned,
    /// The checks of the person that are open, each with the computer that it's for.
    checks: Vec<(CallId, ComputerKey)>,
    page: Option<PageNumber>,
    was_seen: bool,
    /// The last facts that were looked at. Below them is what the rules were told out of them, and the sessions of the computers.
    facts: Option<Arc<Facts>>,
    told: Vec<Told>,
    fonsos: Vec<Fonso>,
    own_device: Option<Arc<str>>,
    sessions: BTreeMap<ComputerKey, Session>,
    /// The pictures that were asked for, and those that the facts had when the page was made.
    portraits: Vec<Portrait>,
    drawn: Arc<[(Portrait, Face)]>,
    /// The language and the check that the page was put into words with, and the words of its rows.
    speaks: Option<(Language, CheckBy)>,
    said: SaidRows,
    shown: Option<HistoryPage>,
    /// Something has happened that can have changed the page.
    is_news: bool,
}

fn told_of(computer: &Computer) -> Told {
    Told {
        key: computer.key.clone(),
        name: computer.name.name.clone(),
        machine: computer.machine.clone(),
        keeps_history: match computer.offers.of(CINGULATE, HISTORY) {
            Offer::Yes => Some(true),
            Offer::No => Some(false),
            Offer::NotKnownYet => None,
        },
    }
}

/// A Fonso without a name isn't told. The computers' answers may have one for it.
fn fonsos_of(facts: &Facts) -> Vec<Fonso> {
    let fonso = |its: &phone_feature::Fonso| {
        let on = its.on.and_then(|on| facts.computer(on));
        Some(Fonso {
            id: its.id.clone(),
            name: its.name.clone()?,
            on: on.map(|on| on.key.clone()),
        })
    };
    facts.fonsos.iter().filter_map(fonso).collect()
}

/// Whether a computer without a session may have one within seconds.
fn may_come(reach: Reach) -> bool {
    match reach {
        Reach::Answering | Reach::Connecting { .. } | Reach::Updating => true,
        Reach::Silent { .. }
        | Reach::Refused { .. }
        | Reach::NotPaired { .. }
        | Reach::TooOld { .. } => false,
    }
}

/// The Fonso that asked, or whose worker did.
fn asker(who: &Who) -> Option<&Named> {
    match who {
        Who::Fonso(fonso) | Who::Worker { of: fonso, .. } => Some(fonso),
        Who::Part(_) | Who::Other(_) | Who::NotNamed => None,
    }
}

/// Everybody that a row or an answer names.
fn named<'a>(who: &'a Who, for_whom: &'a [Named], by: &'a By) -> impl Iterator<Item = &'a FonsoId> {
    let answered = match by {
        By::Fonso(fonso) => Some(fonso),
        By::You(_) | By::NotKnown => None,
    };
    let all = asker(who).into_iter().chain(for_whom).chain(answered);
    all.map(|fonso| &fonso.id)
}

fn portrait(fonso: &FonsoId, size: PortraitSize) -> Portrait {
    Portrait {
        of: Of::Fonso(fonso.clone()),
        size,
    }
}

/// The pictures that this page needs, each once: first the open answer, which lies on top, then the rows from the top down, and
/// then the choice above the list, which mostly isn't open.
fn portraits_of(page: &Page, answer: Option<&Answer>) -> Vec<Portrait> {
    let rows = page.rows.iter();
    let rows = rows.flat_map(|row| named(&row.who, &row.for_whom, &row.by));
    let in_answer = answer.into_iter();
    let in_answer = in_answer.flat_map(|its| named(&its.who, &its.for_whom, &its.by));
    let to_choose = page.fonsos.iter().filter(|_| !page.is_about_one);
    let all = in_answer
        .chain(rows)
        .chain(to_choose.map(|fonso| &fonso.id));
    let mut known = BTreeSet::new();
    let all = all.filter(|fonso| known.insert(*fonso));
    let head = answer.and_then(|its| asker(&its.who));
    let head = head.map(|fonso| portrait(&fonso.id, PortraitSize::Head));
    let all = all.map(|fonso| portrait(fonso, PortraitSize::Row));
    head.into_iter().chain(all).collect()
}

fn note(unexpected: Option<Unexpected>) -> Option<Order<OpenHistory, HistoryPage>> {
    unexpected.map(|why| Order::Note(why.to_string()))
}

impl History {
    /// Tells the rules what is new in the facts. It comes before everything else, because facts can be newer than their last event.
    fn looks_around(&mut self, facts: &Arc<Facts>, now: Now) -> Orders {
        if (self.facts.as_ref()).is_some_and(|known| Arc::ptr_eq(known, facts)) {
            return Vec::new();
        }
        self.facts = Some(facts.clone());
        let mut orders = self.loses_what_was_asked(facts, now);
        self.rules.set_language(facts.language);
        let speaks = Some((facts.language, facts.check_by));
        self.is_news |= self.speaks != speaks;
        self.speaks = speaks;
        let computers: Vec<Told> = facts.computers.iter().map(told_of).collect();
        if computers != self.told {
            self.told.clone_from(&computers);
            self.rules.set_computers(computers, now.steady);
            self.is_news = true;
        }
        let fonsos = fonsos_of(facts);
        if fonsos != self.fonsos {
            self.fonsos.clone_from(&fonsos);
            self.rules.set_fonsos(fonsos);
            self.is_news = true;
        }
        if facts.own_device != self.own_device {
            self.own_device.clone_from(&facts.own_device);
            self.rules.set_own_device(facts.own_device.clone());
            self.is_news = true;
        }
        let here = facts.computers.iter();
        let here = here.filter_map(|its| Some((its.key.clone(), its.session?)));
        let sessions: BTreeMap<_, _> = here.collect();
        let before = std::mem::replace(&mut self.sessions, sessions);
        for (computer, session) in &self.sessions {
            if before.get(computer) != Some(session) {
                // What was wrong in the last one says nothing about this one.
                self.not_there.knows(computer, None);
                self.rules.is_there(computer, now.steady);
                self.is_news = true;
            }
        }
        let is_paired = |key: &ComputerKey| facts.computer_with_key(key).is_some();
        self.patience.retain(|computer, _| is_paired(computer));
        let gone = (self.checks).extract_if(.., |(_, computer)| !is_paired(computer));
        for (id, _) in gone {
            let number = self.numbers.take_its(&Ordered::Check(id));
            orders.extend(number.map(Order::Forget));
        }
        let is_seen = self.page.is_some_and(|page| facts.is_seen(page));
        if is_seen && !self.was_seen {
            self.rules.came_back(now.steady);
            self.is_news = true;
        }
        self.was_seen = is_seen;
        orders
    }

    /// Ends the readings of sessions that are over, before the rules hear of a new session. The core ends them, too, but only behind the
    /// new facts. The rules read a computer again when its next session comes, and only if they know by then that something is missing.
    fn loses_what_was_asked(&mut self, facts: &Facts, now: Now) -> Orders {
        let is_over = |reading: &mut ListReading| {
            let its = facts.computer_with_key(&reading.computer);
            let session = its.and_then(|its| its.session);
            (reading.asked).is_some_and(|(asked, _)| session != Some(asked))
        };
        let over: Vec<ListReading> = self.readings.extract_if(.., is_over).collect();
        let mut orders = Vec::new();
        for ListReading { id, .. } in over {
            self.numbers.take_its(&Ordered::Reading(id));
            orders.extend(self.heard(id, Came::NoAnswer, now));
        }
        orders
    }

    fn heard(&mut self, id: AskId, came: Came<'_>, now: Now) -> Orders {
        self.is_news = true;
        let unexpected = self.rules.heard(id, came, now.steady);
        note(unexpected).into_iter().collect()
    }

    /// Does what the rules want, until they want nothing more.
    fn does_what_they_want(&mut self, facts: &Facts, now: Now) -> Orders {
        let mut orders = Vec::new();
        loop {
            for its in self.rules.orders() {
                orders.extend(self.order(its, facts, now));
            }
            orders.extend(self.forgets_old_readings());
            let mut missed = Vec::new();
            for reading in &mut self.readings {
                if reading.asked.is_some() {
                    continue;
                }
                let computer = facts.computer_with_key(&reading.computer);
                let Some(session) = computer.and_then(|its| its.session) else {
                    let may_wait = computer.is_some_and(|its| may_come(its.reach));
                    if !may_wait || reading.until <= now.steady {
                        missed.push(reading.id);
                    }
                    continue;
                };
                reading.asked = Some((session, now.steady));
                orders.push(Order::Ask {
                    number: self.numbers.give(Ordered::Reading(reading.id)),
                    session,
                    call: Call {
                        service: CINGULATE,
                        operation: HISTORY,
                        params: reading.params.clone(),
                    },
                    patience: patience_for(&self.patience, &reading.computer),
                });
            }
            if missed.is_empty() {
                return orders;
            }
            self.readings.retain(|its| !missed.contains(&its.id));
            for id in missed {
                orders.extend(self.heard(id, Came::NoAnswer, now));
            }
        }
    }

    fn order(
        &mut self,
        its: Does,
        facts: &Facts,
        now: Now,
    ) -> Option<Order<OpenHistory, HistoryPage>> {
        match its {
            Does::Ask {
                id,
                computer,
                params,
            } => {
                let patience = patience_for(&self.patience, &computer);
                self.readings.push(ListReading {
                    id,
                    computer,
                    params,
                    until: now.steady.saturating_add(patience),
                    asked: None,
                });
                None
            }
            Does::Check { id, computer } => {
                let name = facts.computer_with_key(&computer.key)?.name.clone();
                self.checks.push((id, computer.key.clone()));
                Some(Order::Check {
                    number: self.numbers.give(Ordered::Check(id)),
                    what: CheckFor::DeleteHistory(name),
                })
            }
            Does::Delete {
                id,
                computer,
                params,
                until,
            } => Some(Order::Tap(Tap {
                // The rules know these facts, so the computer is there.
                computer: facts.computer_with_key(&computer)?.id,
                number: self.numbers.give(Ordered::Delete(id)),
                change: Change::Call {
                    expects: &[],
                    call: Call {
                        service: CINGULATE,
                        operation: DELETE,
                        params,
                    },
                    // The rules let nobody delete on a computer while another delete is under way there.
                    lane: Lane::Free,
                    check: Some(LONGEST_CHECK),
                },
                until: Some(until),
            })),
        }
    }

    /// The rules drop a reading without a word, for example when the person chooses something else above the list. It would keep a place
    /// at its computer, and the new list would wait behind it.
    fn forgets_old_readings(&mut self) -> Orders {
        let rules = &self.rules;
        let is_old = |reading: &mut ListReading| !rules.waits_for(reading.id);
        let old: Vec<ListReading> = self.readings.extract_if(.., is_old).collect();
        let number = |its: ListReading| self.numbers.take_its(&Ordered::Reading(its.id));
        old.into_iter()
            .filter_map(number)
            .map(Order::Forget)
            .collect()
    }

    fn does(&mut self, input: OnHistory, now: Now) {
        self.is_news = true;
        let (rules, now) = (&mut self.rules, now.steady);
        match input {
            OnHistory::Refresh => rules.refresh(now),
            OnHistory::More => rules.more(now),
            OnHistory::ChooseBy(by) => rules.choose_by(by, now),
            OnHistory::ChooseFonso(fonso) => rules.choose_fonso(fonso, now),
            OnHistory::ShowAll => rules.show_all(now),
            // When the row isn't there any more, no answer is in the next page.
            OnHistory::Open(row) => {
                rules.open_answer(&row);
            }
            OnHistory::Close => rules.close_answer(),
            OnHistory::PressDelete(computer) => rules.press_delete(&computer),
            // When the question isn't asked any more, nothing is deleted, and the next page has none.
            OnHistory::Delete(question) => {
                rules.confirm(question);
            }
            OnHistory::Dismiss => rules.dismiss(),
            OnHistory::PutAway(computer) => rules.put_away(&computer),
        }
    }

    fn was_answered(
        &mut self,
        number: Number,
        result: Result<Vec<u8>, Failure>,
        now: Now,
    ) -> Orders {
        let Some(Ordered::Reading(id)) = self.numbers.take(number) else {
            return Vec::new();
        };
        let at = self.readings.iter().position(|its| its.id == id);
        if let Some(reading) = at.map(|at| self.readings.remove(at))
            && let Some((_, asked)) = reading.asked
        {
            let not_there = match &result {
                Err(Failure::NotThere(reasons)) => Some(reasons.clone()),
                Ok(_) | Err(_) => None,
            };
            self.is_news |= self.not_there.knows(&reading.computer, not_there);
            let patience = self.patience.entry(reading.computer).or_default();
            match &result {
                Ok(_) | Err(Failure::Refused { .. }) => patience.learn(asked, now.steady),
                Err(Failure::TooSlow) => patience.was_too_short(),
                Err(Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {}
            }
        }
        let why = match &result {
            Err(Failure::Refused { detail, .. }) => detail.as_deref().and_then(Why::of_detail),
            Ok(_) | Err(_) => None,
        };
        let came = match &result {
            Ok(body) => Came::Answer(body),
            Err(Failure::Refused { code, .. }) => Came::Refused(code, why.as_ref()),
            Err(Failure::TooSlow | Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {
                Came::NoAnswer
            }
        };
        self.heard(id, came, now)
    }

    fn was_checked(&mut self, number: Number, end: Checked, now: Now) {
        if let Some(Ordered::Check(id)) = self.numbers.take(number) {
            self.checks.retain(|(its, _)| *its != id);
            self.rules.checked(id, end, now.steady);
            self.is_news = true;
        }
    }

    fn was_tapped(&mut self, number: Number, end: &TapEnd, now: Now) -> Orders {
        let Some(Ordered::Delete(id)) = self.numbers.take(number) else {
            return Vec::new();
        };
        self.is_news = true;
        let why = match end {
            TapEnd::Refused { detail, .. } => detail.as_deref().and_then(Why::of_detail),
            TapEnd::Done(_) | TapEnd::NotSent | TapEnd::NotStored { .. } | TapEnd::MayHaveRun => {
                None
            }
        };
        let end = match end {
            TapEnd::Done(body) => End::Answer(body),
            TapEnd::Refused { code, .. } => End::Refused(code, why.as_ref()),
            TapEnd::NotSent | TapEnd::NotStored { .. } => End::NotSent,
            TapEnd::MayHaveRun => End::NotKnown,
        };
        note(self.rules.ended(id, end, now.steady))
            .into_iter()
            .collect()
    }

    /// The reasons for what this page says.
    fn troubles(&self, page: &Page, facts: &Facts) -> Arc<[HistoryTrouble]> {
        let in_words = |computer: &ComputerKey, wanted: Wanted, why: &Option<Why>| {
            let reasons = Reasons::in_text(why.as_ref()?.json())?;
            causes::say(facts, computer, CINGULATE, wanted, &reasons)
        };
        let of_notes = page.notes.iter().filter_map(|note| {
            let computer = &note.computer.key;
            let trouble = match &note.why {
                Missing::Unreached => self.not_there.show_one(facts, CINGULATE, computer),
                Missing::Refused { why, .. } => in_words(computer, Wanted::Reading, why),
                Missing::NeedsUpdate
                | Missing::Unreadable
                | Missing::Reading
                | Missing::Entries(_) => None,
            };
            Some(HistoryTrouble {
                about: AboutHistory::Note,
                computer: computer.clone(),
                trouble: trouble?,
            })
        });
        let of_deletions = page.deletions.iter().filter_map(|deletion| {
            let Deleting::Refused { why, .. } = &deletion.state else {
                return None;
            };
            let computer = &deletion.computer.key;
            Some(HistoryTrouble {
                about: AboutHistory::Deletion,
                computer: computer.clone(),
                trouble: in_words(computer, Wanted::Change, why)?,
            })
        });
        of_notes.chain(of_deletions).collect()
    }

    /// The page goes behind everything else, whole, and only when it's another one.
    fn with_the_page(&mut self, mut orders: Orders, facts: &Facts) -> Orders {
        let Some(number) = self.page else {
            return orders;
        };
        if !self.is_news && Arc::ptr_eq(&self.drawn, &facts.portraits) {
            return orders;
        }
        self.is_news = false;
        self.drawn = facts.portraits.clone();
        let Some(page) = self.rules.page() else {
            return orders;
        };
        let answer = self.rules.answer();
        let portraits = portraits_of(&page, answer.as_ref());
        if self.portraits != portraits {
            self.portraits.clone_from(&portraits);
            orders.push(Order::Portraits(number, portraits));
        }
        let in_rows = |its: &Portrait| match &its.of {
            Of::Fonso(fonso) if its.size == PortraitSize::Row => {
                let (fonso, face) = (fonso.clone(), facts.face(its));
                Some(FaceOf { fonso, face })
            }
            Of::Fonso(_) | Of::Creature(_) => None,
        };
        let faces = self.portraits.iter().filter_map(in_rows).collect();
        let answer = answer.map(|its| {
            let head = asker(&its.who);
            let face = head.map(|fonso| facts.face(&portrait(&fonso.id, PortraitSize::Head)));
            Arc::new(OpenAnswer {
                words: AnswerWords::new(&its, facts.language),
                its,
                face,
            })
        });
        let question = self.rules.question().cloned();
        let words = with_app(facts.language, facts.check_by, |app| {
            HistoryWords::new(&page, question.as_ref(), &mut self.said, app)
        });
        let page = HistoryPage {
            troubles: self.troubles(&page, facts),
            its: Arc::new(page),
            words: Arc::new(words),
            answer,
            question,
            faces,
        };
        if self.shown.as_ref() != Some(&page) {
            self.shown = Some(page.clone());
            orders.push(Order::Shows(number, page));
        }
        orders
    }
}

fn patience_for(all: &BTreeMap<ComputerKey, Patience>, computer: &ComputerKey) -> Millis {
    all.get(computer).copied().unwrap_or_default().millis()
}

impl Feature for History {
    const NAME: &'static str = "history";
    const CHANGES: &'static [(&'static str, &'static str)] = &[(CINGULATE, DELETE)];
    // Whoever deletes a history wants it gone, and nobody could delete it on a phone that is off.
    const KEEPS: usize = 0;
    type Open = OpenHistory;
    type Input = OnHistory;
    type Page = HistoryPage;

    // It needs no chance: a delete goes once, and after a doubt the computer's list decides.
    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(
        &mut self,
        event: Event<OpenHistory, OnHistory>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut orders = self.looks_around(facts, now);
        match event {
            Event::Opened(number, OpenHistory { fonso }) => {
                self.page = Some(number);
                self.was_seen = facts.is_seen(number);
                (self.shown, self.portraits) = (None, Vec::new());
                self.rules.open(fonso, now.steady);
                self.is_news = true;
            }
            Event::Closed(_) => {
                self.page = None;
                (self.was_seen, self.shown) = (false, None);
                self.said = SaidRows::default();
                self.rules.close();
                // Nothing is deleted any more after a check whose page was closed.
                for (id, _) in std::mem::take(&mut self.checks) {
                    let number = self.numbers.take_its(&Ordered::Check(id));
                    orders.extend(number.map(Order::Forget));
                }
            }
            Event::Input(_, input) => self.does(input, now),
            Event::Answered(number, result) => {
                orders.extend(self.was_answered(number, result, now));
            }
            Event::Checked(number, end) => self.was_checked(number, end, now),
            Event::Tapped(number, end) => orders.extend(self.was_tapped(number, &end, now)),
            Event::Wakes => {
                self.rules.tick(now.steady);
                self.is_news = true;
            }
            // The rules have seen the facts already. When the phone is locked, an open check ends by itself, nothing typed is held here,
            // and a yes that was checked leaves within ten seconds or never.
            Event::Facts
            | Event::Locked
            | Event::WatchStands(_)
            | Event::Frame(..)
            | Event::WatchEnded(..)
            | Event::Signed(..)
            | Event::Android(..)
            | Event::Found(..)
            | Event::Registered(..)
            | Event::Expects(..)
            | Event::ExpectsNoMore(..)
            | Event::DepositKey(..)
            | Event::Said(..)
            | Event::Fetched(..) => {}
        }
        orders.extend(self.does_what_they_want(facts, now));
        self.with_the_page(orders, facts)
    }

    fn wake_at(&self) -> Option<Millis> {
        let waiting = self.readings.iter().filter(|its| its.asked.is_none());
        let waiting = waiting.map(|its| its.until);
        waiting.chain(self.rules.wake_at()).min()
    }
}
