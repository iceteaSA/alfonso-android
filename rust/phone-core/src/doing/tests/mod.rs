//! `Doing` alone. The facts about the computers are written by hand, and what it wants done comes back as short words, so
//! that a test can say in which order things happen.

mod approvals;
mod features;
mod files;
mod messages;
mod moves;
mod notes;
mod posts;
mod proposals;
mod questions;
mod revoking;
mod taps;

use std::sync::Arc;

use chat_outbox::FileId;
use phone_changes::Answer;
use phone_question::{DecimalMark, HalfWritten};
use phone_store::{SentFile, Start};
use phone_views::{ComputerKey, ComputerName, Input, Json, ListedQuestion, Millis, Now, Reach};
use serde_json::{Value, json};

use super::{
    Beginning, Do, Doing, Fact, RevokeEnd, Seen, SeenApprovals, SeenComputer, SeenQuestion,
};
use crate::driver::{ChangeEnd, ChangeNumber, FilePiece, LookNumber, Order};
use crate::kotlin::{Ask, CommandId, End, SmallerPhoto};
use crate::pages::{OnApproval, OnQuestion, OpenPage, PageInput, PageNumber};
use crate::storing::{AfterOutbox, Found, Job, NotesFound, OfMessage};

const SECOND: Millis = 1_000;
const STUDIO: &str = "studio";

/// What the storage is asked, kept until the test lets it answer.
pub(super) struct Bench {
    pub doing: Doing,
    pub now: Now,
    pub seen: Seen,
    /// What it wanted done since the test last looked.
    said: Vec<String>,
    /// The jobs that wait for an answer.
    jobs: Vec<Job>,
    /// The storage answers at once.
    pub stores: bool,
    pub changes: Vec<(ChangeNumber, String, Value)>,
    /// Which changes each of them has to wait for, also of those that have ended.
    pub orders: Vec<phone_changes::Order>,
    looks: Vec<(LookNumber, String)>,
    pub replies: Vec<(CommandId, End)>,
    /// What the pages were told, but for the posts and what was settled.
    pub shown: Vec<Input>,
    /// The pieces that went along with the changes.
    pub pieces: Vec<FilePiece>,
    /// The photos that Android is asked to make smaller.
    pub shrinks: Vec<(FileId, SmallerPhoto)>,
    /// What the storage says that a field has after words have come back to it.
    pub back_in_the_field: Vec<SentFile>,
}

pub(super) fn json(value: &Value) -> Json {
    let raw = serde_json::value::to_raw_value(value).expect("it's JSON");
    raw.into()
}

/// What a service answers.
pub(super) fn ran(body: &Value) -> ChangeEnd {
    let body = json!({ "result": body }).to_string();
    ChangeEnd::Ran(Answer::Body(body.into_bytes()))
}

fn word(what: &Do) -> Option<String> {
    Some(match what {
        Do::Order(Order::Change { call, .. }) => format!("change {}", call.operation),
        Do::Order(Order::Look { call, .. }) => format!("look {}", call.operation),
        Do::Order(Order::ForgetLook(_)) => "forget the look".into(),
        Do::HasItsOwnPage(kind, _) => format!("open the page for {kind}"),
        Do::Order(other) => panic!("that's no order of this half: {other:?}"),
        Do::Job(job) => match job {
            Job::StartCommand { kind, .. } => format!("line {kind}"),
            Job::EndCommand(..) => "end of the line".into(),
            Job::LookUp(_) => "look up the line".into(),
            Job::Outbox(_, changes) => {
                let words = changes.iter().map(|change| match change {
                    OfMessage::Begin { field: Some(_), .. } => "begin with the draft",
                    OfMessage::Begin { field: None, .. } => "begin",
                    OfMessage::TakeIn { .. } => "take in",
                    OfMessage::BeginShared { .. } => "begin one of a share",
                    OfMessage::IsShared { .. } => "the share was sent",
                    OfMessage::Keep(..) => "keep",
                    OfMessage::Bare(..) => "bare",
                    OfMessage::HandBack { .. } => "hand back",
                    OfMessage::Forget(_) => "forget",
                });
                format!("outbox: {}", words.collect::<Vec<_>>().join(", "))
            }
            Job::Files(_) => "files".into(),
            Job::ReadAnswer(_) => "read the half".into(),
            Job::KeepAnswer(_, Some(_)) => "keep the half".into(),
            Job::KeepAnswer(_, None) => "delete the half".into(),
            Job::Owe(owed) => format!("owe {}", owed.key),
            Job::NotOwed(_, key) => format!("not owed {key}"),
            Job::Tidy => "tidy".into(),
            Job::DepositKey => "read the key for deposits".into(),
            Job::DepositSecret(number) => format!("read the key for the seal {number}"),
            Job::KeepYes { .. } => "keep the yes".into(),
            Job::ForgetYes(..) => "forget the yes".into(),
            Job::KeepHire { key, .. } => format!("keep the hire {key}"),
            Job::ForgetHire(key) => format!("forget the hire {key}"),
            Job::ReadNotes(_) => "read the notes".into(),
            Job::KeepNotes(..) => "keep the notes".into(),
            Job::ReadReview(_) => "read the review".into(),
            _ => panic!("that's no job of this half"),
        },
        Do::Reply(id, end) => format!("reply {id}: {end:?}"),
        Do::TellTheChat(_) => "tell the chat".into(),
        // Voice messages have tests of their own.
        Do::TellVoice(_) => return None,
        Do::Ask(Ask::Check { .. }) => "check the person".into(),
        Do::Ask(other) => panic!("{other:?}"),
        Do::TakeBack => "take the check back".into(),
        Do::MakeSmaller(file, _) => format!("make {file} smaller"),
        Do::NotSmaller(file) => format!("{file} needn't be smaller"),
        Do::Show(Input::Settled(settled)) => {
            let questions = settled
                .questions
                .iter()
                .map(|(id, its)| format!("{id}@{its}"));
            let approvals = settled.approvals.iter();
            let approvals = approvals.map(|(key, its)| format!("{}@{its}", key.id));
            let all: Vec<_> = questions.chain(approvals).collect();
            format!("settled {}", all.join(" "))
        }
        // Each of these has a test of its own.
        Do::Show(
            Input::Posts(_)
            | Input::Agrees { .. }
            | Input::ReadIsTold(_)
            | Input::ReadIsRefused(_)
            | Input::NoticesRead(..),
        ) => return None,
        Do::Show(other) => panic!("{other:?}"),
        Do::Read(_) => "read a document".into(),
        Do::Keep(computers, find) if find.is_empty() => format!("stay with {computers:?}"),
        Do::Keep(computers, find) => format!("stay with {computers:?}, ask {find:?}"),
        Do::Sign { what, .. } => format!("sign for {what:?}"),
        Do::EndSign(_) => "take the prompt back".into(),
        Do::AskForTheApprovalKey => "make the approval key".into(),
        Do::SignByTap(..) => "sign without a prompt".into(),
        Do::EndSignByTap(_) => "that signature isn't needed".into(),
        Do::SignTheStatement(_) => "sign the statement".into(),
        Do::DeleteTheSecondKey => "delete the second key".into(),
        Do::PlaceIsOld(fonso) => format!("where is {fonso}"),
        Do::PlacesAreOld => "where is everybody".into(),
        Do::KeysHeard(computer, heard) => format!("{computer} says {heard:?}"),
        Do::HereHeard(computer, heard) => {
            format!("{computer} hears where the person is: {heard:?}")
        }
        Do::RoomWasRead(read) => format!("{} was read up to {}", read.room, read.through),
        Do::Revoked(_, computer, end) => match end {
            RevokeEnd::Answered(body) => {
                format!("{computer} said {}", String::from_utf8_lossy(body))
            }
            RevokeEnd::Refused(code, None) => format!("{computer} refused: {code}"),
            RevokeEnd::Refused(code, Some(why)) => {
                format!("{computer} refused: {code}, because {}", why.json())
            }
            RevokeEnd::NotSent => format!("nothing went to {computer}"),
            RevokeEnd::NotKnown => format!("nobody knows about {computer}"),
        },
        Do::WentBackSeen(seen, answered) => {
            format!(
                "{} answered restore acknowledgement: {answered}",
                seen.computer
            )
        }
        Do::RunEnded(id, end) => format!("run {id} has ended: {end:?}"),
        Do::RunIsInDoubt(id, is) => format!("run {id} is in doubt: {is}"),
        Do::DetailsCame(_, answer) => format!("details came: {}", answer.is_some()),
        Do::ReadFleetAfterWake(computer) => format!("read fleet {computer} after wake"),
        Do::PermissionsSigner(signer) => match signer {
            Some(signer) => format!("may sign permissions: {}", signer.key.is_ok()),
            None => "signs no permissions".into(),
        },
        Do::PermissionsSigned(..) => "a permission was signed or not".into(),
        Do::Published(computer, _, state) => format!("{computer} has records: {state:?}"),
        Do::Prepared(_, computer, answer) => {
            format!("{computer} has prepared something: {}", answer.is_some())
        }
        // Only the page of the permissions wants to know it.
        Do::PermissionsMayDiffer(_) => return None,
        Do::FeatureTapped(number, end) => format!("tap {number} of a feature: {end:?}"),
        Do::FeatureRegistered(number, end) => format!("{number} was registered: {end:?}"),
    })
}

impl Bench {
    /// One paired computer with a session, and an open store.
    pub fn new() -> Self {
        let mut bench = Self::with(Found::default());
        bench.hear(Fact::SessionUp(1));
        let now = bench.now;
        bench
            .doing
            .unlocked(Vec::new(), Vec::new(), Vec::new(), now);
        bench.said();
        bench
    }

    /// The same after a start on which this was found, still without a session.
    pub fn with(found: Found) -> Self {
        Self::with_record(found, Arc::new(|_| {}))
    }

    fn with_record(found: Found, record: crate::core::Record) -> Self {
        let now = Now {
            steady: 1_000_000,
            real: 1_800_000_000_000,
        };
        let beginning = Beginning {
            lasting_offset: now.real - now.steady,
            found,
            paired: vec![(1, STUDIO.into())],
            decimal_mark: DecimalMark::Point,
            files_folder: "/outgoing".into(),
            seed: 7,
            record,
            in_back: false,
        };
        let mut seen = Seen::default();
        seen.computers.push(SeenComputer {
            key: STUDIO.into(),
            name: Arc::new(ComputerName {
                name: "Studio".into(),
                mark: None,
            }),
            reach: Reach::Answering,
            reopen: true,
            park_closed: true,
            machine: None,
        });
        let mut bench = Self {
            doing: Doing::start(beginning, now),
            now,
            seen,
            said: Vec::new(),
            jobs: Vec::new(),
            stores: true,
            changes: Vec::new(),
            orders: Vec::new(),
            looks: Vec::new(),
            replies: Vec::new(),
            shown: Vec::new(),
            pieces: Vec::new(),
            shrinks: Vec::new(),
            back_in_the_field: Vec::new(),
        };
        bench.doing.is_called(Some("own".into()), now);
        bench.sees();
        bench
    }

    /// Does what is wanted, until nothing is.
    fn goes_on(&mut self) {
        loop {
            // No account is known here, so nobody asks Android for the approval key.
            self.doing.look_at_signing(false, true, self.now);
            self.doing.names_go_on(self.now);
            let list = self.doing.take();
            if list.is_empty() {
                break;
            }
            for what in list {
                self.said.extend(word(&what));
                match what {
                    Do::Order(Order::Change {
                        change,
                        sequence,
                        call,
                        piece,
                        ..
                    }) => {
                        self.orders.push(sequence);
                        self.pieces.extend(piece);
                        let params = serde_json::from_str(&call.params).expect("it's JSON");
                        self.changes.push((change, call.operation.into(), params));
                    }
                    Do::Order(Order::Look { look, call, .. }) => {
                        self.looks.push((look, call.operation.into()));
                    }
                    Do::MakeSmaller(file, Ask::MakeSmaller(photo)) => {
                        self.shrinks.push((file, *photo));
                    }
                    Do::Job(job) => self.jobs.push(job),
                    Do::Reply(id, end) => self.replies.push((id, end)),
                    Do::Show(Input::Posts(_) | Input::Settled(_)) => {}
                    Do::Show(input) => self.shown.push(input),
                    _ => {}
                }
            }
            if self.stores {
                self.stores_all(&Ok(()));
            }
        }
    }

    fn stores_all(&mut self, end: &Result<(), phone_store::Error>) {
        for job in std::mem::take(&mut self.jobs) {
            let now = self.now;
            let doing = &mut self.doing;
            match job {
                Job::StartCommand { id, .. } => {
                    doing.line_started(id, end.clone().map(|()| Start::First), now);
                }
                Job::LookUp(id) => doing.looked_up(id, end.clone().map(|()| None), now),
                Job::Outbox(number, _) => {
                    let after = AfterOutbox {
                        in_field: self.back_in_the_field.clone(),
                        written_to: None,
                        ..AfterOutbox::default()
                    };
                    doing.outbox_was_stored(number, end.clone().map(|()| after), now);
                }
                Job::Files(write) => doing.files_were_stored(write.number, end, now),
                Job::ReadAnswer(id) => {
                    doing.answer_was_read(&id, end.clone().map(|()| None::<HalfWritten>), now);
                }
                Job::KeepAnswer(id, _) => doing.answer_was_kept(&id, end.clone(), now),
                Job::ReadNotes(document) => {
                    let found = NotesFound {
                        written: None,
                        reviews: Vec::new(),
                    };
                    doing.notes_were_read(&document, end.clone().map(|()| found), now);
                }
                Job::KeepNotes(document, number, _) => {
                    doing.notes_were_kept(&document, number, end.clone(), now);
                }
                Job::Tidy if end.is_err() => doing.not_tidied(now),
                _ => {}
            }
        }
    }

    /// The storage answers what it was asked so far.
    pub fn storage_says(&mut self, end: &Result<(), phone_store::Error>) {
        self.stores_all(end);
        self.goes_on();
    }

    /// What it wanted done since the last look.
    pub fn said(&mut self) -> Vec<String> {
        self.goes_on();
        std::mem::take(&mut self.said)
    }

    pub fn does(&mut self, what: impl FnOnce(&mut Doing, Now)) -> &mut Self {
        what(&mut self.doing, self.now);
        self.goes_on();
        self
    }

    pub fn hear(&mut self, fact: Fact) {
        self.does(|doing, now| doing.hear(fact, now));
    }

    pub fn sees(&mut self) {
        let seen = self.seen.clone();
        self.does(|doing, now| doing.sees(seen, now));
    }

    /// Time goes by.
    pub fn waits(&mut self, span: Millis) {
        let end = self.now.steady + span;
        while let Some(at) = self.doing.wake_at().filter(|at| *at <= end) {
            let step = (at - self.now.steady).max(0);
            self.now.steady += step;
            self.now.real += step;
            self.does(Doing::tick);
        }
        self.now.real += end - self.now.steady;
        self.now.steady = end;
    }

    /// The change that went out last ends.
    pub fn change_ends(&mut self, end: ChangeEnd) {
        let (number, ..) = self.changes.pop().expect("a change is out");
        self.does(|doing, now| doing.change_ended(number, end, now));
    }

    pub fn look_ends(&mut self, body: Option<&Value>) {
        let (look, _) = self.looks.pop().expect("a look is out");
        let body = body.map(|body| json!({ "result": body }).to_string());
        let answer = body.map(|body| Answer::Body(body.into_bytes()));
        self.does(|doing, now| doing.looked(look, answer, None, now));
    }

    // Questions

    /// The list has this record of the question, or no list has it any more.
    pub fn lists(&mut self, id: &str, record: Option<&Value>) {
        self.seen.questions.retain(|its| its.id != id.into());
        self.seen.questions.push(SeenQuestion {
            id: id.into(),
            listed: record.map(|record| ListedQuestion {
                computer: STUDIO.into(),
                record: Some(json(record)),
                moving: false,
                fonso: None,
            }),
            all_read: true,
            fonso: None,
            recipient: None,
            runs: None,
        });
        self.sees();
    }

    pub fn opens(&mut self, id: &str) -> PageNumber {
        self.does(|doing, now| {
            let page = OpenPage::Question {
                question: id.into(),
                sender: None,
            };
            doing.opens(page, now).expect("it can be opened");
        });
        self.doing.questions.number().expect("it's open")
    }

    /// Opens a question that is listed, and lets its first reading end.
    pub fn opens_listed(&mut self, id: &str) -> PageNumber {
        self.lists(id, Some(&question(id, 1)));
        let number = self.opens(id);
        while !self.looks.is_empty() {
            self.look_ends(Some(&question(id, 1)));
        }
        self.said();
        number
    }

    pub fn page(&self) -> phone_question::Page {
        self.doing.questions.page().expect("it's there").1.clone()
    }

    pub fn on_question(&mut self, number: PageNumber, input: OnQuestion) {
        self.does(|doing, now| doing.on_page(number, PageInput::Question(input), now));
    }

    /// Types these words, and taps "send" twice.
    pub fn answers(&mut self, number: PageNumber, words: &str) {
        self.on_question(
            number,
            OnQuestion::Typed {
                field: phone_question::Field::Words,
                number: 0,
                text: words.into(),
            },
        );
        self.waits(SECOND);
        for _ in 0..2 {
            let page = self.page().number;
            self.on_question(number, OnQuestion::Send { page });
            self.waits(600);
        }
    }

    // Approvals

    pub fn lists_cards(&mut self, cards: &[Value]) {
        self.seen.approvals = Some(SeenApprovals {
            computer: ComputerKey::from(STUDIO),
            cards: cards.iter().map(json).collect(),
            asked: self.now.steady,
        });
        self.sees();
    }

    pub fn opens_card(&mut self, id: &str) -> PageNumber {
        self.does(|doing, now| {
            let key = phone_views::ApprovalKey {
                computer: STUDIO.into(),
                id: id.into(),
            };
            let opened = doing.opens(OpenPage::Approval(key), now);
            opened.expect("its computer is paired");
        });
        self.doing.approvals.number().expect("it's open")
    }

    pub fn card_page(&self) -> phone_approval::Page {
        self.doing.approvals.page().expect("it's there").1.clone()
    }

    pub fn taps_option(&mut self, number: PageNumber, option: &str) {
        let page = self.card_page();
        let tap = phone_approval::Tap {
            version: page.version,
            choices: page.choices,
            option: option.into(),
        };
        let input = PageInput::Approval(OnApproval::Tap(tap));
        self.does(|doing, now| doing.on_page(number, input, now));
    }

    /// What the page `App` would say.
    pub fn app(&mut self) -> crate::app::AppFacts {
        let mut page = crate::app::AppPage::new();
        self.doing.app.write(page.change());
        page.change().clone()
    }
}

/// An open question.
pub(super) fn question(id: &str, revision: u64) -> Value {
    json!({
        "requestID": id, "question": "Which build?", "revision": revision, "askerAgentID": "ada",
        "blocking": false, "askedAt": 1_000, "answerKind": "single", "purpose": "general",
        "options": [{ "label": "Staging" }, { "label": "Production" }],
    })
}

/// The same, answered with these words.
pub(super) fn answered(id: &str, revision: u64, words: &str) -> Value {
    let mut record = question(id, revision);
    record["answer"] = words.into();
    record["answeredAt"] = 5_000.into();
    record
}

/// How a computer says that it has recorded an answer.
pub(super) fn recorded(id: &str, words: &str) -> ChangeEnd {
    ran(&json!({"ok": true, "alreadyAnswered": false, "request": answered(id, 1, words)}))
}
