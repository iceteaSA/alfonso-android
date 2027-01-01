//! A phone around the machine, invented questions, and small helpers for the tests.

use std::sync::Arc;

use phone_question::{
    Action, Around, Command, Computer, ComputerKey, ComputerName, DecimalMark, Event, Field,
    FormField, FormRow, HalfWritten, Json, KeptPhotos, Listed, Millis, Now, Offers, Opening,
    Output, Page, Photo, Question, Reach, ReadEnd, ReadingId, Recorded, State, TapEnd, TapId,
    TextField,
};
use phone_question::{Answering, Armed};
use serde_json::{Value, json};

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;

pub const ID: &str = "ask-1";
pub const STUDIO: &str = "key-of-studio";
pub const HOME: &str = "key-of-home-pc";

/// A plain question with two options.
pub fn plain(revision: u64) -> Value {
    json!({
        "requestID": ID, "revision": revision, "answerKind": "single", "purpose": "general",
        "question": "Which build?", "askedAt": 1_000, "askerSessionID": "ses_1", "askerAgentID": "agent_mila",
        "blocking": false, "materialDamage": false,
        "options": [{ "label": "Staging" }, { "label": "Production", "recommended": true }],
    })
}

/// A form with a question of each kind.
pub fn form(revision: u64, round: i64) -> Value {
    json!({
        "requestID": ID, "revision": revision, "answerKind": "form", "purpose": "general",
        "question": "Plan the release", "askedAt": 1_000, "askerSessionID": "ses_1", "askerAgentID": "agent_mila",
        "blocking": false, "materialDamage": false, "round": round,
        "rounds": [{ "round": round, "questions": questions() }],
    })
}

pub fn questions() -> Value {
    json!([
        { "id": "the_route", "kind": "single", "title": "Route", "recommended": "b",
          "options": [{ "id": "a", "label": "A" }, { "id": "b", "label": "B" }] },
        { "id": "platforms", "kind": "multi", "title": "Platforms", "recommended": ["x"],
          "options": [{ "id": "x", "label": "X" }, { "id": "y", "label": "Y" }] },
        { "id": "codeName", "kind": "text", "title": "Name", "recommended": "Harbor" },
        { "id": "notes", "kind": "long_text", "title": "Notes", "recommended": "" },
        { "id": "share", "kind": "number", "title": "Share", "recommended": 0.5, "min": 0, "max": 1, "step": 0.25 },
    ])
}

/// A photo in the app's folder.
pub fn photo(id: &str) -> Photo {
    Photo {
        id: id.into(),
        stored_as: format!("stored-{id}.jpg"),
        name: format!("{id}.jpg"),
        mime: "image/jpeg".into(),
        size: 800_000,
        sha256: "c3".repeat(32),
        long_side: Some(2560),
    }
}

/// The record with these members set.
pub fn with(mut record: Value, members: &Value) -> Value {
    let from = members.as_object().expect("members");
    let into = record.as_object_mut().expect("a record");
    into.extend(from.clone());
    record
}

/// A plain question that was answered with these words.
pub fn answered(record: Value, answer: &str) -> Value {
    with(record, &json!({ "answer": answer, "answeredAt": 5_000 }))
}

/// A form whose round has these answers, each by the person. What isn't named was recommended.
pub fn answered_form(record: Value, round: i64, answers: &Value) -> Value {
    let mut record = with(
        record,
        &json!({ "answer": "(as text)", "answeredAt": 5_000 }),
    );
    gives_answers(&mut record, round, answers);
    record
}

pub fn gives_answers(record: &mut Value, round: i64, answers: &Value) {
    let rounds = record["rounds"].as_array_mut().expect("rounds");
    let its = rounds.iter_mut().find(|one| one["round"] == round);
    let its = its.expect("the round");
    let mut recorded = serde_json::Map::new();
    for asked in its["questions"].as_array().expect("questions").clone() {
        let id = asked["id"].as_str().expect("an id");
        let entry = match answers.get(id) {
            Some(value) => json!({ "source": "person", "value": value }),
            None => json!({ "source": "recommended", "value": asked["recommended"] }),
        };
        recorded.insert(id.to_owned(), entry);
    }
    its["answers"] = recorded.into();
}

/// The second round of a form whose first one has these answers.
pub fn second_round(first: Value, revision: u64, questions: &Value) -> Value {
    let mut record = first;
    let members = record.as_object_mut().expect("a record");
    members.remove("answer");
    members.remove("answeredAt");
    record["revision"] = revision.into();
    record["round"] = 2.into();
    let rounds = record["rounds"].as_array_mut().expect("rounds");
    rounds.push(json!({ "round": 2, "questions": questions }));
    record
}

pub fn raw(value: &Value) -> Json {
    serde_json::value::to_raw_value(value)
        .expect("a value")
        .into()
}

pub fn listed(computer: &str, record: &Value) -> Listed {
    Listed {
        computer: computer.into(),
        record: raw(record),
        moving: false,
    }
}

pub fn computer(key: &str, reach: Reach) -> Computer {
    let name = if key == STUDIO { "studio" } else { "home-pc" };
    Computer {
        key: key.into(),
        name: named(name),
        reach,
        offers: Offers::ALL,
    }
}

pub fn named(name: &str) -> Arc<ComputerName> {
    Arc::new(ComputerName {
        name: name.into(),
        mark: None,
    })
}

pub fn around(computers: &[(&str, Reach)]) -> Around {
    Around {
        computers: (computers.iter())
            .map(|(key, reach)| computer(key, *reach))
            .collect(),
        fonso: None,
        recipient: None,
        runs: None,
    }
}

pub const SILENT: Reach = Reach::silent(None);

pub fn opening(listed: Option<Listed>) -> Opening {
    Opening {
        question: ID.into(),
        listed,
        sender: None,
        around: around(&[(STUDIO, Reach::Answering)]),
        kept: None,
        decimal_mark: DecimalMark::Point,
        in_back: false,
    }
}

/// The app on a phone. It keeps what is to be kept, and hands back everything else.
pub struct Phone {
    pub question: Question,
    pub now: Now,
    pub stored: Option<HalfWritten>,
    /// The lines of its photos.
    pub photos: KeptPhotos,
    /// Everything that was to be done since it was looked at last.
    pub actions: Vec<Action>,
    pub has_changed: bool,
}

impl Phone {
    /// A page that is opened from the list, and whose first reading has come back with the same record.
    pub fn at(record: &Value) -> Self {
        let mut phone = Self::opens(opening(Some(listed(STUDIO, record))));
        phone.reads(Some(record));
        assert_eq!(phone.actions, []);
        phone
    }

    pub fn opens(opening: Opening) -> Self {
        let now = Now {
            steady: 5_000_000,
            real: 1_800_000_000_000,
        };
        Self::opens_at(opening, now)
    }

    pub fn opens_at(opening: Opening, now: Now) -> Self {
        let stored = opening.kept.clone();
        let (question, output) = Question::open(opening, now);
        let mut phone = Self {
            question,
            now,
            stored,
            photos: KeptPhotos::default(),
            actions: Vec::new(),
            has_changed: false,
        };
        phone.keeps(output);
        phone
    }

    /// Android ends the app, and the person opens the page again with this in the list.
    pub fn starts_again(&mut self, listed: Option<Listed>) {
        let mut opening = opening(listed);
        opening.kept.clone_from(&self.stored);
        let photos = std::mem::take(&mut self.photos);
        let now = Now {
            steady: 7 * SECOND,
            real: self.now.real + MINUTE,
        };
        *self = Self::opens_at(opening, now);
        if self.photos == KeptPhotos::default() && self.stored.is_some() {
            self.photos = photos;
        }
    }

    pub fn does(&mut self, event: Event) -> &mut Self {
        let output = self.question.handle(event, self.now);
        self.keeps(output);
        self
    }

    fn keeps(&mut self, output: Output) {
        self.has_changed = output.has_changed;
        for (place, action) in output.actions.into_iter().enumerate() {
            let is_about_the_store = matches!(action, Action::Keep { .. } | Action::Forget);
            assert!(
                !is_about_the_store || place == 0,
                "the store has to come first"
            );
            match action {
                Action::Keep {
                    content, photos, ..
                } => {
                    self.stored = Some(content);
                    self.photos = photos;
                }
                Action::Forget => {
                    self.photos = KeptPhotos::default();
                    assert!(self.stored.take().is_some(), "there is nothing to forget");
                }
                other => self.actions.push(other),
            }
        }
    }

    pub fn page(&self) -> &Page {
        self.question.page()
    }

    /// Lets the time pass, and wakes the machine whenever it wants to be.
    pub fn waits(&mut self, span: Millis) -> &mut Self {
        let end = self.now.steady + span;
        while let Some(at) = self.question.wake_at().filter(|at| *at <= end) {
            self.passes(at - self.now.steady);
            self.does(Event::Tick);
            let wakes = self.question.wake_at();
            assert!(wakes.is_none_or(|at| at > self.now.steady), "it spins");
        }
        self.passes(end - self.now.steady);
        self
    }

    pub fn passes(&mut self, span: Millis) {
        self.now.steady += span.max(0);
        self.now.real += span.max(0);
    }

    /// The reading that was asked for, and its computer.
    pub fn reading(&mut self) -> (ReadingId, ComputerKey) {
        let is_reading = |action: &Action| matches!(action, Action::Read { .. });
        let place = self.actions.iter().position(is_reading);
        match self.actions.remove(place.expect("it reads")) {
            Action::Read { reading, computer } => (reading, computer),
            _ => unreachable!(),
        }
    }

    /// The computer answers the reading that was asked for: with this, or that there's no such question.
    pub fn reads(&mut self, record: Option<&Value>) -> &mut Self {
        let (reading, _) = self.reading();
        self.does(Event::Read(reading, answer(record)))
    }

    /// What was sent, and nothing else was to be done.
    pub fn sent(&mut self) -> (TapId, Command) {
        let is_reading = |action: &Action| matches!(action, Action::Read { .. });
        let all: Vec<Action> = std::mem::take(&mut self.actions);
        let mut sent: Vec<Action> = all.into_iter().filter(|one| !is_reading(one)).collect();
        assert_eq!(sent.len(), 1, "{sent:?}");
        match sent.remove(0) {
            Action::Send { tap, command, .. } => (tap, command),
            other => panic!("{other:?}"),
        }
    }

    pub fn is_listed(&mut self, record: &Value) -> &mut Self {
        self.does(Event::Listed(listed(STUDIO, record)))
    }

    pub fn types(&mut self, field: Field, text: &str) -> &mut Self {
        let number = field_of(self.page(), &field).number;
        self.does(Event::Typed {
            field,
            number,
            text: text.to_owned(),
        })
    }

    pub fn chooses(&mut self, option: &str) -> &mut Self {
        self.does(Event::Chose {
            question: None,
            option: option.to_owned(),
        })
    }

    pub fn picks(&mut self, question: &str, option: &str) -> &mut Self {
        self.does(Event::Chose {
            question: Some(question.to_owned()),
            option: option.to_owned(),
        })
    }

    pub fn taps_send(&mut self) -> &mut Self {
        let page = self.page().number;
        self.does(Event::Send { page })
    }

    /// Both taps, as slowly as a person makes them.
    pub fn sends(&mut self) -> (TapId, Command) {
        if self.page().armed != Some(Armed::Answer) {
            self.taps_send();
        }
        self.passes(SECOND);
        self.taps_send();
        self.sent()
    }

    /// The person sends the question back that stands on the page.
    pub fn asks_back(&mut self) -> &mut Self {
        let page = self.page().number;
        self.does(Event::AskBack { page })
    }

    pub fn dismisses(&mut self) -> (TapId, Command) {
        for _ in 0..2 {
            let page = self.page().number;
            self.does(Event::Dismiss { page });
            self.passes(SECOND);
        }
        self.sent()
    }

    pub fn ends(&mut self, tap: TapId, end: TapEnd) -> &mut Self {
        self.does(Event::Ended(tap, end))
    }

    pub fn state(&self) -> &State {
        &self.page().state
    }

    /// The text in a field, and nothing for one that isn't there.
    pub fn text_if_any(&self, field: &Field) -> &str {
        find_field(self.page(), field).map_or("", |field| &*field.text)
    }

    pub fn text(&self, field: &Field) -> &str {
        &field_of(self.page(), field).text
    }

    pub fn number(&self, field: &Field) -> u32 {
        field_of(self.page(), field).number
    }

    /// The own words without a field.
    pub fn own_words(&self) -> Vec<&str> {
        (self.page().own_words.iter())
            .map(|own| &*own.text)
            .collect()
    }
}

pub fn answer(record: Option<&Value>) -> ReadEnd {
    let body = json!({ "result": record });
    ReadEnd::Answered(body.to_string().into_bytes())
}

pub fn recorded(record: &Value) -> TapEnd {
    TapEnd::Recorded(Recorded::Question(raw(record)))
}

pub fn refused(code: &str, record: Option<&Value>) -> TapEnd {
    TapEnd::Refused {
        code: code.to_owned(),
        record: record.map(raw),
        errors: Vec::new(),
    }
}

pub fn unknown(record: Option<&Value>) -> TapEnd {
    TapEnd::Unknown {
        record: record.map(raw),
    }
}

pub fn rows(page: &Page) -> &[FormRow] {
    match &page.answering {
        Some(Answering::Form { questions, .. }) => questions,
        other => panic!("no form: {other:?}"),
    }
}

pub fn row<'a>(page: &'a Page, id: &str) -> &'a FormRow {
    let row = rows(page).iter().find(|row| row.id == id);
    row.expect("the question")
}

/// The ids or labels that are chosen.
pub fn chosen(page: &Page, id: &str) -> Vec<String> {
    match &row(page, id).field {
        FormField::Options { options, .. } => (options.iter())
            .filter(|option| option.is_chosen)
            .map(|option| option.id.clone())
            .collect(),
        other => panic!("no options: {other:?}"),
    }
}

pub fn chosen_option(page: &Page) -> Option<&str> {
    match &page.answering {
        Some(Answering::Plain { options, .. }) => (options.iter())
            .find(|option| option.is_chosen)
            .map(|option| &*option.label),
        _ => None,
    }
}

/// A field that is on the page now.
pub fn find_field<'a>(page: &'a Page, field: &Field) -> Option<&'a TextField> {
    let row = |id: &str| match &page.answering {
        Some(Answering::Form { questions, .. }) => questions.iter().find(|row| row.id == id),
        _ => None,
    };
    match field {
        Field::Back => page.back.as_ref(),
        Field::Note => page.note.as_ref(),
        Field::AgainNote => match page.closed_actions.as_ref()? {
            phone_question::ClosedActions::Offered { note, .. } => note.as_ref(),
            phone_question::ClosedActions::Blocked(_) => None,
        },
        Field::Words => match &page.answering {
            Some(Answering::Plain { words, .. }) => Some(words),
            _ => None,
        },
        Field::Reply => match &page.answering {
            Some(Answering::Proposal { reply, .. }) => Some(reply),
            _ => None,
        },
        Field::Question(id) => match &row(id)?.field {
            FormField::Text { field, .. } | FormField::Number { field, .. } => Some(field),
            _ => None,
        },
        Field::Own(id) => match &row(id)?.field {
            FormField::Options { own, .. } => Some(own),
            _ => None,
        },
    }
}

fn field_of<'a>(page: &'a Page, field: &Field) -> &'a TextField {
    find_field(page, field).unwrap_or_else(|| panic!("no field {field:?} on {page:#?}"))
}

pub fn of(id: &str) -> Field {
    Field::Question(id.to_owned())
}

pub fn own_of(id: &str) -> Field {
    Field::Own(id.to_owned())
}

/// A sample as the service recorded it.
pub fn sample(path: &str) -> Value {
    let path = format!("{}/fixtures/{path}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).expect(&path);
    serde_json::from_str(&text).expect(&path)
}

/// Numbers that look random and are the same in each run (SplitMix64).
pub struct Random(u64);

impl Random {
    pub fn new(case: u64) -> Self {
        Self(case.wrapping_mul(0x9e37_79b9_7f4a_7c15))
    }

    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn one_of<T: Clone>(&mut self, all: &[T]) -> T {
        all[self.below(all.len())].clone()
    }
}
