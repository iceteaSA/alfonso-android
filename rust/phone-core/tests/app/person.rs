//! What the person does with the app beside reading, and whether the pages tell them the truth about it.
//!
//! Everything they write is written only once, so in the end each thing can be found, or not, in what the computers have
//! recorded.

use std::collections::{BTreeMap, BTreeSet};

use phone_core::phone_approval::{self, By, Checked, Ending};
use phone_core::phone_changes::{
    ClearDnd, CreateRoom, Keep, KeepForLater, Owed, SetDnd, Stop, Tap, Unmute, Whom,
};
use phone_core::phone_question::{
    self, AnsweredBy, Answering, Field as OnPageField, Notice, RecordedWhole, Settled, What, Why,
};
use phone_core::{
    Answer, ApprovalKey, Call, ChangeEnd, ChangeNumber, CommandId, End, Kind, Millis, NotRun,
    OnApproval, OnMessage, OnQuestion, OpenPage, PageInput, Post, Refused, Sequence, Signal, View,
    chat_outbox,
};
use serde_json::Value;

use crate::asked::{How, STRICT_ROOM};
use crate::noting::Item;
use crate::support::{MINUTE, SECOND};
use crate::truth::{At, key_of};
use crate::world::World;

/// What a command was for.
#[derive(Clone, Debug)]
enum Wish {
    /// Something that mustn't run twice, by an operation, a parameter and its value, which is there only once.
    Once(&'static str, &'static str, String),
    Post(At, String),
    /// A post that is sent again, under its own id or under this one.
    Again(At, String, String),
    /// Something that ends a post.
    EndsPost(String),
    Other,
}

/// How often this phone may answer an approval.
#[derive(Clone, Copy, Debug, Default)]
struct Allowed {
    /// How often an option was tapped.
    taps: usize,
    /// How many of them have been used by an answer that has run or may have.
    used: usize,
}

#[derive(Default)]
pub struct Person {
    /// The page that is open, for the next core.
    pub open: Option<OpenPage>,
    last: u64,
    /// Every answer that was typed.
    pub words: BTreeSet<String>,
    wishes: BTreeMap<CommandId, Wish>,
    approvals: BTreeMap<(At, String), Allowed>,
    /// When Android has last said that it's the person, and when the phone was last locked.
    verified_at: Option<Millis>,
    pub locked_at: Option<Millis>,
    /// Small things, with the moment at which they were done.
    owed: Vec<(Millis, At, Owed)>,
    /// Everything that was written on documents.
    pub items: Vec<Item>,
    /// What each set of notes waits for in the library.
    pub lanes_of_notes: Vec<Sequence>,
    /// Commands that more than one core has got. The second one may find that the first has done it.
    given_again: BTreeSet<CommandId>,
    /// For the words of each post: which one it answers, and whether the switch was on.
    chosen: BTreeMap<String, (Option<u64>, bool)>,
}

fn text(call: &Call, name: &str) -> String {
    let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
    params[name].as_str().unwrap_or_default().to_owned()
}

/// The answer in this field or option, if one is given.
pub fn answer_on(page: &phone_question::Page) -> Option<String> {
    let Some(Answering::Plain { options, words }) = &page.answering else {
        return None;
    };
    let chosen = options.iter().find(|option| option.is_chosen);
    let answer = chosen.map_or(&*words.text, |option| &*option.label);
    (!answer.is_empty()).then(|| answer.to_owned())
}

impl World {
    pub fn on_question(&mut self, input: OnQuestion) {
        self.remembers_the_photos(&input);
        if let Some((number, _)) = &self.screens.question {
            self.command(Kind::OnPage(*number, PageInput::Question(input)));
        }
    }

    pub fn on_approval(&mut self, input: OnApproval) {
        if let Some((number, _)) = &self.screens.approval {
            self.command(Kind::OnPage(*number, PageInput::Approval(input)));
        }
    }

    /// The page of the question as it was drawn last.
    pub fn question(&self) -> &phone_question::Page {
        &self.screens.question.as_ref().expect("the page is there").1
    }

    pub fn approval(&self) -> &phone_approval::Page {
        &self.screens.approval.as_ref().expect("the page is there").1
    }

    /// Words that nobody has written before.
    pub fn new_words(&mut self, what: &str) -> String {
        self.person.last += 1;
        format!("{what} {}", self.person.last)
    }

    /// The person types an answer to the open question. Returns it.
    pub fn type_answer(&mut self) -> String {
        let words = self.new_words("Answer");
        self.person.words.insert(words.clone());
        let number = match &self.question().answering {
            Some(Answering::Plain { words, .. }) => words.number,
            _ => 1,
        };
        self.on_question(OnQuestion::Typed {
            field: OnPageField::Words,
            number,
            text: words.clone(),
        });
        words
    }

    /// Both taps that send what is there, with a look in between.
    pub fn send_the_answer(&mut self) {
        self.on_question(OnQuestion::Send {
            page: self.question().number,
        });
        self.run(600);
        self.on_question(OnQuestion::Send {
            page: self.question().number,
        });
    }

    /// The person taps an option of the open approval, as it's on the screen.
    pub fn tap_option(&mut self, option: &str) {
        let page = self.approval();
        let (version, choices) = (page.version, page.choices);
        if let Some(OpenPage::Approval(key)) = &self.person.open {
            let at = (0..self.computers.len()).find(|at| key_of(*at) == key.computer.as_str());
            let key = (at.expect("it's of this world"), key.id.to_string());
            if option == "decline" {
                self.truth.guards.said_no.insert(key.clone());
            }
            self.person.approvals.entry(key).or_default().taps += 1;
        }
        self.on_approval(OnApproval::Tap(phone_approval::Tap {
            version,
            choices,
            option: option.to_owned(),
        }));
    }

    /// Android has an answer to the check that is open.
    pub fn answer_the_check(&mut self, checked: Checked) {
        if self.screens.checks.is_empty() {
            return;
        }
        let (number, _) = self.screens.checks.remove(0);
        if checked == Checked::Verified {
            self.person.verified_at = Some(self.now());
        }
        self.command(Kind::Answer(number, Answer::Checked(checked)));
    }

    pub fn lock(&mut self) {
        self.person.locked_at = Some(self.now());
        self.locks_for_commands();
        self.signal(Signal::Locked);
    }

    pub fn open_question(&mut self, id: &str) -> u64 {
        self.open_page(OpenPage::Question {
            question: id.into(),
            sender: None,
        })
    }

    pub fn open_approval(&mut self, at: At, id: &str) -> u64 {
        self.open_page(OpenPage::Approval(ApprovalKey {
            computer: key_of(at).as_str().into(),
            id: id.into(),
        }))
    }

    pub fn post(&mut self, at: At, room: &str) -> u64 {
        let mut text = self.new_words("Post");
        // By its number, so that nothing else of a case depends on it.
        let number = self.person.last;
        if number.is_multiple_of(4) {
            text += " for @Ada";
        }
        let urgent = number.is_multiple_of(2);
        let answers = (!number.is_multiple_of(3)).then_some(number);
        self.person.chosen.insert(text.clone(), (answers, urgent));
        let post = Post {
            edition: 0,
            room: room.into(),
            text,
            urgent,
            answers,
        };
        let id = self.command_at(at, Kind::Post(post));
        self.person
            .wishes
            .insert(id, Wish::Post(at, format!("{id:016x}")));
        id
    }

    pub fn owe(&mut self, at: At, owed: Owed) {
        if self.is_paired(at) {
            self.person.owed.push((self.now(), at, owed.clone()));
        }
        self.command_at(at, Kind::Owe(owed));
    }

    /// One thing that the person does.
    pub fn does_something(&mut self) {
        if self.truth.notes && self.random.once_in(6) {
            return self.opens_some_notes();
        }
        // Whoever has opened a page mostly stays there for a while.
        if !self.random.once_in(3) {
            if self.person_is_on(View::Question) {
                return self.does_something_with_the_question();
            } else if self.person_is_on(View::Approval) {
                return self.does_something_with_the_approval();
            } else if self.view == View::Notes {
                return self.does_something_with_the_notes();
            }
        }
        let at = self.random.below(self.computers.len());
        match self.random.below(18) {
            0..3 => {
                let open = self.truth.open_questions();
                let mut ids: Vec<String> = open.map(|(id, ..)| id.clone()).collect();
                if ids.is_empty() || self.random.once_in(4) {
                    ids.extend(self.truth.asked.ended.keys().cloned());
                }
                if !ids.is_empty() {
                    let question = ids[self.random.below(ids.len())].as_str().into();
                    let sender = self.random.once_in(2).then(|| key_of(at).as_str().into());
                    self.open_page(OpenPage::Question { question, sender });
                }
            }
            3 | 4 => {
                let mut keys: Vec<_> = self.truth.cards.keys().cloned().collect();
                if keys.is_empty() || self.random.once_in(4) {
                    keys.extend(self.truth.asked.decided.keys().cloned());
                }
                if !keys.is_empty() {
                    let (at, id) = &keys[self.random.below(keys.len())];
                    self.open_approval(*at, id);
                }
            }
            5 => self.show(View::Home),
            6 | 7 => {
                let until = Some(self.real() + 1 + self.now() % 1_000_000);
                let whom = Whom::All;
                let tap = if self.random.once_in(3) {
                    Tap::ClearDnd(ClearDnd { whom })
                } else {
                    Tap::SetDnd(SetDnd { whom, until })
                };
                self.taps(at, tap, Wish::Other);
            }
            8 => {
                // Nothing on these pages shows a mute, so any number will do.
                let mute = self.random.below(1_000) as i64;
                self.taps(at, Tap::Unmute(Unmute { mute }), Wish::Other);
            }
            9 => {
                let title = self.new_words("Room");
                let tap = Tap::CreateRoom(CreateRoom {
                    title: title.as_str().into(),
                    members: Vec::new(),
                    open: false,
                });
                self.taps(at, tap, Wish::Other);
            }
            10 => {
                let run = self.new_words("run");
                let tap = Tap::Stop(Stop {
                    harness: "opencode".into(),
                    session: "ses-1".into(),
                    run,
                });
                self.taps(at, tap, Wish::Other);
            }
            11 => {
                let bell = self.screens.bell.rows.iter();
                let questions = bell.filter_map(|row| match &row.key {
                    phone_core::NeedsKey::Question(id) => Some((id.clone(), row.computer.clone())),
                    phone_core::NeedsKey::Approval(_) | phone_core::NeedsKey::Feature(_) => None,
                });
                let questions: Vec<_> = questions.collect();
                if !questions.is_empty() {
                    let (id, computer) = &questions[self.random.below(questions.len())];
                    let tap = Tap::KeepForLater(KeepForLater {
                        question: id.to_string(),
                        keep: Keep::Yes(None),
                    });
                    let mut command = self.screens.new_command(Kind::Tap(tap));
                    command.computer = Some(computer.clone());
                    self.give(command);
                }
            }
            12 => {
                let notice = self.random.below(1000) as i64;
                self.owe(at, Owed::NoticeRead { notice });
            }
            13 | 14 => {
                let room = format!("rm_{}", self.random.below(4));
                self.post(at, &room);
            }
            15 | 16 => {
                let posts = &self.screens.rooms.posts;
                if !posts.is_empty() {
                    let post = posts[self.random.below(posts.len())].id.clone();
                    let what = self.random.one_of(&[
                        OnMessage::TryNow,
                        OnMessage::SendAgain,
                        OnMessage::Edit,
                        OnMessage::Delete,
                    ]);
                    self.does_with_a_post(post, what);
                }
            }
            _ => {
                let untold = self.screens.app.as_ref().map(|app| app.untold.clone());
                if let Some(untold) = untold.unwrap_or_default().first() {
                    self.command(Kind::Told(untold.id));
                }
            }
        }
    }

    pub fn does_with_a_post(&mut self, post: chat_outbox::MessageId, what: OnMessage) -> u64 {
        let id = self.command(Kind::OnMessage(post.clone(), what));
        let wish = match what {
            OnMessage::Edit | OnMessage::Delete => Wish::EndsPost(post.to_string()),
            // The post can go on under the id of this command.
            OnMessage::SendAgain => {
                let its = self.person.wishes.values().find_map(|wish| match wish {
                    Wish::Post(at, id) if *id == post.as_str() => Some(*at),
                    Wish::Again(at, _, id) if *id == post.as_str() => Some(*at),
                    _ => None,
                });
                match its {
                    Some(at) => Wish::Again(at, post.to_string(), format!("{id:016x}")),
                    None => Wish::Other,
                }
            }
            OnMessage::TryNow => Wish::Other,
        };
        self.person.wishes.insert(id, wish);
        id
    }

    /// A tap that a computer may do only once, known there by its own id.
    pub fn taps_once(&mut self, at: At, tap: Tap, operation: &'static str) -> u64 {
        let id = self.command_at(at, Kind::Tap(tap));
        let wish = Wish::Once(operation, "sendId", format!("{id:016x}"));
        self.person.wishes.insert(id, wish);
        id
    }

    fn taps(&mut self, at: At, tap: Tap, wish: Wish) {
        let id = self.command_at(at, Kind::Tap(tap));
        self.person.wishes.insert(id, wish);
    }

    pub fn person_is_on(&self, view: View) -> bool {
        match (&self.person.open, view) {
            (Some(OpenPage::Question { question, .. }), View::Question) => {
                let page = self.screens.question.as_ref();
                page.is_some_and(|(_, page)| page.question == *question)
            }
            (Some(OpenPage::Approval(key)), View::Approval) => {
                let page = self.screens.approval.as_ref();
                page.is_some_and(|(_, page)| page.id == key.id.as_str())
            }
            _ => false,
        }
    }

    pub fn does_something_with_the_question(&mut self) {
        if self.truth.notes && self.random.once_in(8) {
            return self.on_question(OnQuestion::WithoutNotes);
        }
        match self.random.below(12) {
            0..4 => {
                self.type_answer();
                let span = self.random.between(0, 700);
                self.run(span);
                self.send_the_answer();
            }
            4 => {
                let option = self.random.one_of(&["Staging", "Production"]).to_owned();
                self.on_question(OnQuestion::Chose {
                    question: None,
                    option,
                });
                self.run(600);
                let page = self.question().number;
                self.on_question(OnQuestion::Send { page });
            }
            5 => {
                let words = self.new_words("Back");
                let number = self.question().back.as_ref().map_or(1, |back| back.number);
                self.on_question(OnQuestion::Typed {
                    field: OnPageField::Back,
                    number,
                    text: words,
                });
                let page = self.question().number;
                self.on_question(OnQuestion::AskBack { page });
            }
            6 => self.on_question(OnQuestion::Keep),
            7 => self.on_question(OnQuestion::TakeBack),
            8 => {
                let page = self.question().number;
                self.on_question(OnQuestion::Dismiss { page });
                self.run(600);
                let page = self.question().number;
                self.on_question(OnQuestion::Dismiss { page });
            }
            9 => {
                self.type_answer();
            }
            10 if self.question().sending.is_some() => self.on_question(OnQuestion::Recall),
            10 => self.on_question(OnQuestion::TryNow),
            _ => {
                let page = self.question().number;
                self.on_question(OnQuestion::DeleteWords { page });
            }
        }
    }

    fn does_something_with_the_approval(&mut self) {
        if self.approval().signed.is_some() || !self.screens.prompts.is_empty() {
            return self.does_something_with_a_signed_card();
        }
        if !self.screens.checks.is_empty() {
            return match self.random.below(6) {
                0..3 => self.answer_the_check(Checked::Verified),
                3 => self.answer_the_check(Checked::Cancelled),
                4 => {
                    // Android's own page is in front, and then the phone is locked.
                    self.answer_the_check(Checked::Verified);
                    self.lock();
                }
                _ => {
                    self.go_back();
                    let span = self.random.between(0, 3 * MINUTE);
                    self.run(span);
                    self.answer_the_check(Checked::Verified);
                    self.go_front();
                }
            };
        }
        match self.random.below(6) {
            0..4 => {
                let span = self.random.between(600, 900);
                self.run(span);
                let option = self.random.one_of(&["allow", "allow", "deny"]);
                self.tap_option(option);
            }
            4 => self.on_approval(OnApproval::LookAgain),
            _ => self.lock(),
        }
    }

    // What is looked at meanwhile

    /// A change has left the core.
    pub fn watch_what_leaves(&mut self, at: At, call: &Call) {
        match call.operation {
            "ask.persist_answer" => {
                let words = text(call, "answer");
                let is_theirs = self.person.words.contains(&words)
                    || ["Staging", "Production"].contains(&words.as_str());
                assert!(is_theirs, "nobody has typed {words}");
            }
            "secret.approve" | "access.approve" => self.watch_a_signature(at, call),
            "consent.answer" if self.is_signed_yes(at, call) => self.watch_a_signature(at, call),
            "consent.answer" => {
                let id = text(call, "elicitationId");
                let its = self.person.approvals.get(&(at, id.clone()));
                let its = its.copied().unwrap_or_default();
                assert!(its.used < its.taps, "{id} is answered without a tap");
                if text(call, "userPresence") == "verified" {
                    let verified = self.person.verified_at.expect("nobody was checked");
                    assert!(self.now() < verified + 10 * SECOND, "the check is too old");
                    let locked = self.person.locked_at.unwrap_or(Millis::MIN);
                    assert!(locked < verified, "the phone was locked since the check");
                }
            }
            "permissions.revoke" => self.a_revoke_leaves(at, call),
            _ => {}
        }
    }

    /// A computer does what a change says.
    pub fn watch_what_runs(&mut self, at: At, call: &Call) {
        if call.operation == "permissions.revoke" {
            self.a_revoke_runs(at, call);
        }
        let (operation, name) = ("ask.request_clarification", "requestText");
        if call.operation == operation {
            let value = text(call, name);
            let before = self.truth.asked.count(operation, name, &value);
            assert_eq!(before, 0, "{value} runs twice at {at}");
        }
    }

    /// A change has its end, so a tap on an approval is used up, unless nothing has left.
    pub fn watch_the_end(&mut self, number: ChangeNumber, end: &ChangeEnd) {
        let flying = &self.flying[&number];
        let is_refused = matches!(
            end,
            ChangeEnd::Ran(phone_core::Said::Refused { .. })
                | ChangeEnd::DidNotRun(NotRun::NotOffered | NotRun::TooLarge)
        );
        if flying.call.operation == "notice.read" && is_refused {
            // The computer doesn't want to hear it, and then the page shows what the computer says.
            let params: Value = serde_json::from_str(&flying.call.params).expect("it's JSON");
            let (at, refused) = (flying.at, params["noticeId"].as_i64());
            self.person.owed.retain(|(_, its, owed)| {
                let is_it = matches!(owed, Owed::NoticeRead { notice } if Some(*notice) == refused);
                *its != at || !is_it
            });
        }
        let flying = &self.flying[&number];
        if flying.call.operation == "permissions.revoke" {
            let (at, call) = (flying.at, flying.call.clone());
            return self.a_revoke_has_ended(at, &call, end);
        }
        if flying.call.operation != "consent.answer" || matches!(end, ChangeEnd::DidNotRun(_)) {
            return;
        }
        if self.is_signed_yes(flying.at, &flying.call) {
            // The taps on options are counted here, and a signed yes isn't one of them. If it used one up, a no that the person
            // taps after it would look like one that nobody has tapped.
            return;
        }
        let key = (flying.at, text(&flying.call, "elicitationId"));
        if let Some(its) = self.person.approvals.get_mut(&key) {
            its.used += 1;
        }
    }

    /// Some computers aren't paired any more, and nothing is owed to them.
    pub fn owes_only_the_paired(&mut self) {
        let owed = std::mem::take(&mut self.person.owed).into_iter();
        self.person.owed = owed.filter(|(_, at, _)| self.is_paired(*at)).collect();
    }

    /// The process has ended. What it hadn't written down yet, the person will see as not done.
    pub fn the_core_is_gone(&mut self) {
        let settled_at = self.settled_at;
        self.notes_without_an_app();
        (self.person.owed).retain(|(since, ..)| settled_at >= since + SECOND);
        self.person.given_again.extend(self.screens.open.keys());
        self.truth.guards.run += 1;
        // A yes that was on its way is never sent again.
        for its in self.person.approvals.values_mut() {
            its.used = its.taps;
        }
        self.permitted.the_core_is_gone();
    }

    fn has_recorded(&self, operation: &str, name: &str, value: &str) -> bool {
        self.truth.asked.count(operation, name, value) > 0
    }

    /// No page says something else than what the computers have recorded. What a page doesn't know yet, it may leave open.
    pub fn check_that_the_pages_are_honest(&self) {
        if let Some((_, page)) = &self.screens.question
            && self.person_is_on(View::Question)
        {
            self.check_the_question(page);
        }
        if let Some((_, page)) = &self.screens.approval
            && self.person_is_on(View::Approval)
        {
            if page.signed.is_some() {
                self.check_a_signed_page(page);
            } else {
                self.check_the_approval(page);
            }
        }
        self.check_the_notes();
        for (id, wish) in &self.person.wishes {
            if let Some(end) = self.screens.ends.get(id) {
                self.check_the_reply(*id, wish, end);
            }
        }
    }

    fn check_the_question(&self, page: &phone_question::Page) {
        let answer = |words: &str| self.has_recorded("ask.persist_answer", "answer", words);
        if let phone_question::State::Settled(Settled::Answered {
            by: Some(by),
            answer: Some(RecordedWhole::Words(words)),
            ..
        }) = &page.state
        {
            match by {
                AnsweredBy::Here => assert!(answer(words), "{words} was never recorded"),
                AnsweredBy::Elsewhere => {
                    assert!(!self.person.words.contains(&**words), "{words} was ours");
                }
                AnsweredBy::AnotherFonso => {
                    let went_there = &self.truth.asked.for_others;
                    assert!(went_there.contains_key(page.question.as_str()));
                }
            }
        }
        if page.notice == Some(Notice::AnswerSent) {
            let words = self.person.words.iter().map(String::as_str);
            let mut all = words.chain(["Staging", "Production"]);
            assert!(all.any(answer), "nothing was recorded");
        }
        // Surely not sent is a promise.
        if let Some(Notice::NotDone(
            What::Answer,
            Why::Unreachable
            | Why::Updating
            | Why::Restoring
            | Why::NotStored
            | Why::Moving
            | Why::MovedAway
            | Why::WithoutPhotos,
        )) = page.notice
            && let Some(words) = answer_on(page)
            && self.person.words.contains(&words)
        {
            assert!(!answer(&words), "{words} was sent all the same");
        }
        self.check_that_it_has_not_only_moved(page);
    }

    /// "This was answered already" is never said of a question that still waits on another computer in the version that the
    /// person sees.
    fn check_that_it_has_not_only_moved(&self, page: &phone_question::Page) {
        let Some(Notice::NotDone(_, Why::Ended)) = page.notice else {
            return;
        };
        let open = self.truth.open_question(page.question.as_str());
        let shown = page
            .about
            .as_ref()
            .and_then(|about| about.question.as_ref());
        if let (Some((_, _, revision)), Some(shown)) = (open, shown) {
            let is_shown = shown.plain().ends_with(&format!("version {revision}?"));
            assert!(!is_shown, "{} is still open", page.question);
        }
    }

    /// No answer was recorded twice, on whatever computer.
    pub fn check_that_no_answer_was_taken_twice(&self) {
        for (which, requests) in &self.truth.asked.tried {
            // The notes with it, too: a repeat without them would leave them behind.
            assert_eq!(requests.len(), 1, "{which:?} has changed: {requests:?}");
        }
        let mut seen = BTreeSet::new();
        for (question, revision, words, at) in &self.truth.asked.answers {
            assert!(
                seen.insert((question, revision)),
                "{question} has two answers"
            );
            let is_unique = self.person.words.contains(words);
            let times = self.truth.asked.answers.iter();
            let times = times.filter(|(_, _, its, _)| its == words).count();
            assert!(!is_unique || times == 1, "{words} is at {at} and elsewhere");
        }
    }

    fn check_the_approval(&self, page: &phone_approval::Page) {
        let phone_approval::State::Settled(settled) = &page.state else {
            return;
        };
        let is_it = |(_, operation, params): &&(At, &'static str, Value)| {
            *operation == "consent.answer" && params["elicitationId"] == page.id.as_str()
        };
        let mut done = self.truth.asked.done.iter().filter(is_it);
        let ours = done.next().map(|(_, _, params)| params["choiceId"].clone());
        assert!(done.next().is_none(), "{} was answered twice", page.id);
        if settled.by == By::ThisPhone {
            let ours = ours.expect("this phone has recorded nothing");
            match &settled.how {
                // With the second one something is allowed for good. Only the cards about email have it.
                Ending::Allowed(_) => assert!(ours == "allow" || ours == "always", "{ours}"),
                Ending::Declined(_) => assert_eq!(ours, "deny"),
                other => panic!("this phone can't have done {other:?}"),
            }
        } else {
            assert_eq!(ours, None, "it was this phone: {settled:?}");
        }
    }

    fn check_the_reply(&self, id: CommandId, wish: &Wish, end: &End) {
        match (wish, end) {
            (Wish::Once(operation, name, value), End::Done | End::Did(_)) => {
                assert!(
                    self.has_recorded(operation, name, value),
                    "{value} never ran"
                );
            }
            (Wish::Once(operation, name, value), End::NotSent | End::Refused(_)) => {
                assert!(
                    !self.has_recorded(operation, name, value),
                    "{value} ran all the same"
                );
            }
            // It's nowhere, neither here nor there.
            (Wish::Post(at, post), End::Refused(Refused::Storage | Refused::StorageFull))
                if format!("{id:016x}") == *post =>
            {
                assert!(!self.is_posted(*at, post), "{post} was posted all the same");
            }
            _ => {}
        }
    }

    /// Under which ids a post can go on. Each time that it's sent again, it can get that of the command.
    fn all_ids_of(&self, post: &str) -> BTreeSet<String> {
        let mut ids = BTreeSet::from([post.to_owned()]);
        // The commands stand in their order, so one round finds them all.
        for wish in self.person.wishes.values() {
            if let Wish::Again(_, old, new) = wish
                && ids.contains(old)
            {
                ids.insert(new.clone());
            }
        }
        ids
    }

    fn is_posted(&self, at: At, post: &str) -> bool {
        let mut posts = self.truth.asked.posts.iter();
        posts.any(|(its, _, id, _)| *its == at && id == post)
    }

    /// The world has been well for a while: everything that was promised has happened, and nothing twice.
    pub fn check_what_was_done(&self) {
        self.check_that_the_pages_are_honest();
        self.check_that_no_answer_was_taken_twice();
        self.check_that_the_cards_have_heard();
        let open = &self.screens.open;
        assert!(open.is_empty(), "commands without a reply: {open:?}");
        let mut seen = BTreeSet::new();
        for (at, _, post, words) in &self.truth.asked.posts {
            assert!(seen.insert(words), "{words} is there twice");
            let is_ours = self.person.wishes.values().any(|wish| match wish {
                Wish::Post(its, id) | Wish::Again(its, _, id) => its == at && id == post,
                _ => false,
            });
            assert!(is_ours, "{post} is nobody's");
            if let Some((answers, urgent)) = self.person.chosen.get(words) {
                let (its, is_urgent) = self.truth.asked.chosen[post];
                assert_eq!(its, *answers, "{post} answers another one");
                let may_be = *urgent && words.contains("@Ada");
                assert!(!is_urgent || may_be, "{post} wakes somebody for nothing");
            }
        }
        // A post that was confirmed is in its room, or it still stands on the page, or the person has ended it.
        let ended: BTreeSet<&String> = (self.person.wishes.iter())
            .filter_map(|(id, wish)| match wish {
                Wish::EndsPost(post) => match self.screens.ends.get(id)? {
                    End::Done => Some(post),
                    End::Refused(Refused::Gone) if self.person.given_again.contains(id) => {
                        Some(post)
                    }
                    _ => None,
                },
                _ => None,
            })
            .collect();
        for (id, wish) in &self.person.wishes {
            let (Wish::Post(at, post) | Wish::Again(at, post, _)) = wish else {
                continue;
            };
            if self.screens.ends.get(id) != Some(&End::Done) {
                continue;
            }
            let posts = self.all_ids_of(post);
            let waits = &self.screens.rooms.posts;
            let is_known = posts.iter().any(|post| {
                self.is_posted(*at, post)
                    || waits.iter().any(|message| message.id.as_str() == post)
                    || ended.contains(post)
            });
            assert!(is_known, "post {posts:?} is lost");
        }
        for (_, at, owed) in &self.person.owed {
            let Owed::NoticeRead { notice } = owed else {
                continue;
            };
            let done = &self.truth.asked.done;
            let is_heard = done.iter().any(|(its, operation, params)| {
                its == at && *operation == "notice.read" && params["noticeId"] == *notice
            });
            assert!(is_heard, "{owed:?} is lost");
        }
        for (_, room, post, _) in &self.truth.asked.posts {
            assert_ne!(room, STRICT_ROOM, "{post} was refused");
        }
        // Whatever was asked back stands there once.
        for thread in self.truth.asked.threads.values() {
            let words: BTreeSet<_> = thread.iter().map(|(words, _)| words).collect();
            assert_eq!(words.len(), thread.len(), "asked twice: {thread:?}");
        }
        let answers = self.truth.asked.ended.values();
        for ended in answers {
            if let How::Answered(words) = &ended.how {
                let is_known = self.person.words.contains(words)
                    || words.starts_with("Somebody else")
                    || ["Staging", "Production"].contains(&words.as_str());
                assert!(is_known, "nobody has said {words}");
            }
        }
    }
}
