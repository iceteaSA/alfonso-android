//! What is sent, and what each of its ends means. There is one tap at a time.

use phone_merge::{ComputerKey, Millis};
use phone_notes::VerdictEnd;
use phone_wire::Json;
use serde_json::Value;

use crate::{
    answer::Answer,
    events::{Action, AnswerError, Command, NotSent, Offers, Progress, Recorded, TapEnd, TapId},
    form::Kind,
    half::AskedBack,
    limits::{TAP, UNWATCHED},
    machine::Question,
    page::{HowFar, Notice, What, Why},
    record::{Record, kept, read_record, thread},
};

/// Something that is on its way, or of which nobody knows whether it has arrived.
#[derive(Clone, Debug)]
pub(crate) struct Tap {
    pub number: TapId,
    pub what: What,
    pub until: Millis,
    /// It has ended, and nobody knows how.
    pub in_doubt: bool,
    pub progress: Progress,
    /// When it first had to wait for a move.
    pub moving_since: Option<Millis>,
    /// How far its photos are.
    pub how_far: Option<HowFar>,
}

impl Question {
    pub(crate) fn sends_the_answer(&mut self) {
        let answer = |record: &Record| self.half.answer(record, self.mark);
        if let Some(answer) = self.record.as_ref().and_then(answer) {
            self.sends_this_answer(answer);
        }
    }

    pub(crate) fn sends_this_answer(&mut self, answer: Answer) {
        let Some(record) = &self.record else {
            return;
        };
        let Some(revision) = record.revision else {
            return;
        };
        let photos = match answer {
            Answer::Proposal { .. } => Vec::new(),
            Answer::Words(_) | Answer::Form(_) => self.half.answer_photos.clone(),
        };
        let review = record.review.clone();
        self.half.sends(&answer, record, revision);
        self.refused.clear();
        self.photos.have_no_problems();
        let command = Command::Answer {
            question: self.id.clone(),
            revision,
            answer,
            at: self.turn.now.real,
            photos,
            notes: None,
        };
        match review.filter(|_| self.notes_go_along()) {
            Some(review) => self.waits_for_the_notes(review, command),
            None => self.sends(What::Answer, command),
        }
    }

    pub(crate) fn dismisses(&mut self) {
        let revision = self.record.as_ref().and_then(|record| record.revision);
        let Some(revision) = revision else {
            return;
        };
        self.sends(
            What::Dismiss,
            Command::Dismiss {
                question: self.id.clone(),
                revision,
                at: self.turn.now.real,
            },
        );
    }

    pub(crate) fn asks_back(&mut self) {
        if self.can().ask_back.is_err() {
            return;
        }
        let text = self.half.back.trim().to_owned();
        let mut at = self.turn.now.real;
        // The entry is recognized by its words and its moment, so no two may have both.
        while (self.record.as_ref()).is_some_and(|record| record.has_said(&text, at)) {
            at += 1;
        }
        self.half.back.clear();
        self.photos.have_no_problems();
        let photos = std::mem::take(&mut self.half.back_photos);
        self.half.asked_back.push(AskedBack {
            text: text.clone(),
            at,
            photos: photos.clone(),
            is_given_up: false,
        });
        self.sends(
            What::AskBack,
            Command::AskBack {
                question: self.id.clone(),
                text,
                at,
                photos,
            },
        );
    }

    /// Puts the question off, or takes that back.
    pub(crate) fn keeps(&mut self, for_later: bool) {
        let is_kept = (self.record.as_ref()).is_some_and(|record| record.kept.is_some());
        if self.can().keep.is_err() || is_kept == for_later {
            return;
        }
        let question = self.id.clone();
        if for_later {
            let note = self.half.note.trim();
            let note = (!note.is_empty()).then(|| note.to_owned());
            self.sends(What::Keep, Command::Keep { question, note });
        } else {
            self.sends(What::TakeBack, Command::TakeBack { question });
        }
    }

    pub(crate) fn sends(&mut self, what: What, command: Command) {
        if let Some(number) = self.begins(what) {
            self.goes_out(number, command);
        }
    }

    pub(crate) fn goes_out(&mut self, tap: TapId, command: Command) {
        if let Some(computer) = self.place.clone() {
            self.turn.act(Action::Send {
                tap,
                computer,
                command,
            });
        }
    }

    /// From now on something is under way.
    pub(crate) fn begins(&mut self, what: What) -> Option<TapId> {
        self.place.as_ref()?;
        let number = self.turn.tap_number();
        self.tap = Some(Tap {
            number,
            what,
            until: self.turn.after(TAP),
            in_doubt: false,
            progress: Progress::default(),
            moving_since: None,
            how_far: None,
        });
        self.notice = None;
        self.armed = None;
        self.saves_now();
        Some(number)
    }

    pub(crate) fn has_progress(&mut self, number: TapId, progress: Progress) {
        let now = self.turn.now.steady;
        if let Some(tap) = self.tap.as_mut().filter(|tap| tap.number == number) {
            // At the next computer they begin anew.
            tap.how_far = tap.how_far.filter(|_| progress.brings_photos);
            tap.progress = progress;
            if progress.is_moving {
                tap.moving_since.get_or_insert(now);
            }
        }
    }

    /// The person wants back what is on its way. Its end says whether that was in time.
    pub(crate) fn recalls(&mut self) {
        if let Some(tap) = &self.tap
            && !tap.in_doubt
            && tap.progress.can_be_taken_back
        {
            self.turn.act(Action::Recall(tap.number));
        }
    }

    /// The tap that is on its way has ended.
    pub(crate) fn ended(&mut self, end: TapEnd) {
        let Some(what) = self.tap.as_ref().map(|tap| tap.what) else {
            return;
        };
        match end {
            TapEnd::Recorded(recorded) => self.is_recorded(what, &recorded),
            TapEnd::AgainBlocked(reason) => {
                self.finish_again(Some(Why::AgainBlocked(reason)));
                if let Some(record) = &mut self.record {
                    record.reopen_blocked = Some(reason);
                }
            }
            TapEnd::Refused {
                code,
                record,
                errors,
            } => self.is_refused(what, code, record.as_ref(), errors),
            TapEnd::NotSent(NotSent::TakenBack) => {
                self.is_not_done(Why::Unknown);
                // The person has taken it back, and what they wrote is in its field again.
                if let Some(Notice::NotDone(..)) = self.notice {
                    self.notice = None;
                }
            }
            TapEnd::NotSent(why) => {
                let why = match why {
                    NotSent::Moving => Why::Moving,
                    NotSent::MovedAway => Why::MovedAway,
                    NotSent::WithoutPhotos => Why::WithoutPhotos,
                    NotSent::Unreachable => Why::Unreachable,
                    NotSent::NotPaired => Why::NotPaired,
                    NotSent::Updating => Why::Updating,
                    NotSent::Restoring => Why::Restoring,
                    NotSent::NotStored => Why::NotStored,
                    NotSent::TakenBack => return,
                };
                self.is_not_done(why);
            }
            TapEnd::Unknown { record } => {
                self.doubts();
                self.takes_part(record.as_ref());
                self.takes_what_waits();
                if self.is_in_doubt() {
                    let after = self.turn.after(UNWATCHED);
                    self.looks_for_certainty(Some(after));
                }
            }
        }
    }

    fn is_recorded(&mut self, what: What, recorded: &Recorded) {
        match (what, recorded) {
            (What::OpenAgain, Recorded::Again) | (What::ParkAgain, Recorded::Kept(Some(_))) => {
                // The receipt doesn't have the full question. Keep the buttons locked until the new version is read.
                self.looks_for_certainty(None);
                return;
            }
            (_, Recorded::Question(json)) => self.takes_part(Some(json)),
            (What::AskBack, Recorded::Thread(json)) => self.takes_the_thread(json),
            (What::Keep | What::TakeBack, Recorded::Kept(mark)) => {
                let mark = mark.as_ref().and_then(|mark| {
                    let mark: Value = serde_json::from_str(mark.get()).ok()?;
                    kept(&mark)
                });
                if let Some(record) = &mut self.record
                    && mark.is_some() == (what == What::Keep)
                {
                    record.kept = mark;
                    self.changes += 1;
                    self.is_done();
                }
            }
            _ => {}
        }
        if what == What::Keep || what == What::TakeBack {
            self.sees_the_mark();
        }
        if self.tap.is_some() {
            // The computer says yes, but what it hands back doesn't show it. The question itself has to.
            self.doubts();
            self.takes_what_waits();
            if self.is_in_doubt() {
                self.looks_for_certainty(None);
            }
        } else {
            self.takes_what_waits();
        }
    }

    fn is_refused(
        &mut self,
        what: What,
        code: String,
        record: Option<&Json>,
        errors: Vec<AnswerError>,
    ) {
        if matches!(what, What::OpenAgain | What::ParkAgain) {
            self.refused_again(what, &code, record);
            return;
        }
        let revision = |question: &Self| question.record.as_ref().and_then(|own| own.revision);
        let before = revision(self);
        self.takes_part(record);
        if self.tap.is_none() {
            // The record has said how it stands: the same answer was there already, or another one.
            return self.takes_what_waits();
        }
        match code.as_str() {
            // Whoever sends has asked the computer that runs the Fonso before it says that the question isn't there.
            "ask_revised" | "conflict" | "not_found" | "ask_not_found" | "review_not_found"
            | "already_answered" | "already_resolved" | "ask_not_open" => {
                if code == "review_not_found" {
                    // If the question turns out to be open all the same, the person can answer it without the notes.
                    self.notes_were_refused(&code);
                }
                self.is_not_done(Why::Ended);
                if revision(self) != before && self.is_open() {
                    self.notice = Some(Notice::Updated);
                } else if self.is_open() {
                    // It isn't the question that the page shows any more, and only a reading says what it is now.
                    if code == "ask_revised" {
                        self.notice = Some(Notice::Updated);
                    }
                    self.checking = true;
                    self.looks_for_certainty(None);
                }
            }
            "invalid_answers" if what == What::Answer => {
                self.is_not_done(Why::NeedsChanges);
                if revision(self) == before && !self.marks_the_answers(errors) {
                    self.notice = Some(Notice::FormChanged);
                    self.checking = true;
                    self.looks_for_certainty(None);
                }
            }
            _ => {
                if NOT_OFFERED.contains(&code.as_str()) {
                    self.is_not_offered(what);
                }
                if what == What::Answer {
                    self.notes_were_refused(&code);
                }
                let why = match code.as_str() {
                    // Whoever sends has brought them anew as often as that is right.
                    "attachment_unknown" | "attachment_expired" | "attachment_incomplete" => {
                        Why::WithoutPhotos
                    }
                    "attachment_not_image" => Why::OnlyPhotos,
                    "attachments_not_supported_for_ask" => {
                        self.photos.are_denied();
                        Why::TakesNoPhotos
                    }
                    _ => Why::Refused(code),
                };
                self.is_not_done(why);
            }
        }
    }

    fn refused_again(&mut self, what: What, code: &str, record: Option<&Json>) {
        if NOT_OFFERED.contains(&code) {
            self.is_not_offered(what);
        }
        let why = match code {
            "agent_move_frozen" | "session_moving" | "agent_moving" => Why::Moving,
            "agent_move_released" | "agent_held_elsewhere" | "session_held_elsewhere" => {
                Why::MovedAway
            }
            "ask_revised" | "ask_not_closed" | "ask_not_open" | "not_found" | "ask_not_found" => {
                Why::Ended
            }
            _ => Why::Refused(code.to_owned()),
        };
        self.finish_again(Some(why));
        self.takes_part(record);
        if matches!(
            code,
            "ask_revised" | "ask_not_closed" | "ask_not_open" | "not_found" | "ask_not_found"
        ) {
            if matches!(code, "ask_revised" | "ask_not_closed") {
                self.notice = Some(Notice::Updated);
            }
            self.checking = true;
            self.looks_for_certainty(None);
        }
    }

    /// Puts the computer's reasons at their questions. `false` if one of them says that the form is another one now.
    fn marks_the_answers(&mut self, errors: Vec<AnswerError>) -> bool {
        let form = self.record.as_ref().and_then(Record::form);
        let mut problems = Vec::new();
        for error in errors {
            let Some(asked) = form.and_then(|form| form.find(&error.question)) else {
                return false;
            };
            let is_choice = matches!(asked.kind, Kind::One(_) | Kind::Several(_));
            let is_another =
                error.reason == "unknown_question" || (error.reason == "wrong_type" && !is_choice);
            if is_another {
                return false;
            }
            problems.push((error.question, asked.refused(error.reason)));
        }
        self.refused = problems.into_iter().collect();
        true
    }

    fn is_not_offered(&mut self, what: What) {
        let Some(place) = self.place.clone() else {
            return;
        };
        let offers = self.denied.entry(place).or_insert(Offers::ALL);
        match what {
            What::Answer => {}
            What::AskBack => offers.ask_back = false,
            What::Keep | What::TakeBack => offers.keep = false,
            What::OpenAgain => offers.reopen = false,
            What::ParkAgain => offers.park_closed = false,
            What::Dismiss => offers.dismiss = false,
        }
    }

    /// A reading that was begun after the doubt shows the question.
    pub(crate) fn decides(&mut self, read: &Record) {
        let is_older = (self.record.as_ref()).is_some_and(|record| read.is_older_than(record));
        if is_older {
            return self.looks_for_certainty(Some(self.turn.after(UNWATCHED)));
        }
        // A row may have come meanwhile and be older than this reading. What it lacks is taken from here.
        let is_about_the_mark =
            self.is_on_its_way(What::Keep) || self.is_on_its_way(What::TakeBack);
        if let Some(record) = &mut self.record
            && record.revision == read.revision
            && record.is_open()
        {
            if read.thread.len() > record.thread.len() {
                record.thread.clone_from(&read.thread);
            }
            if is_about_the_mark {
                record.kept.clone_from(&read.kept);
            }
            self.sees_what_arrived();
        }
        if self.is_in_doubt() {
            if self.is_on_its_way(What::Answer) {
                // This was read after the doubt, and the question is still open. If the answer arrives after all, the
                // review shows its notes, and the phone recognizes them there.
                self.notes_ended(VerdictEnd::NotTaken);
            }
            self.gives_up(Why::Unknown);
        }
        self.takes_what_waits();
    }

    /// No computer has the question any more. It can turn up again, for example after a move, so what is in doubt stays so, and
    /// everything that is half written stays with its photos.
    pub(crate) fn is_gone(&mut self) {
        self.finish_again(None);
        if matches!(
            self.notice,
            Some(Notice::NotDone(What::OpenAgain | What::ParkAgain, _))
        ) {
            self.notice = None;
        }
        if self.waits_with_the_answer() {
            self.is_not_done(Why::Ended);
            self.notice = None;
        }
        if self.tap.is_some() {
            self.gives_up(Why::Ended);
            // The page itself says that it's gone.
            self.notice = None;
        }
        self.waiting = None;
    }

    /// It surely wasn't done.
    pub(crate) fn is_not_done(&mut self, why: Why) {
        let what = self.tap.as_ref().map(|tap| tap.what);
        if what == Some(What::Answer) {
            self.notes_ended(VerdictEnd::NotTaken);
        }
        self.gives_up(why);
        // Only this tap is certain. An earlier one in doubt could still arrive.
        match what {
            Some(What::Answer) => drop(self.half.sent.pop()),
            Some(What::AskBack) => drop(self.half.asked_back.pop()),
            Some(What::OpenAgain | What::ParkAgain) => {
                self.half.pending_again = None;
                self.saves_now();
            }
            _ => {}
        }
        self.takes_what_waits();
    }

    /// Nobody waits for the tap any more. What was sent is remembered, because it could still arrive.
    fn gives_up(&mut self, why: Why) {
        let Some(tap) = self.tap.take() else {
            return;
        };
        if tap.what == What::AskBack
            && let Some(asked) = self.half.asked_back.last_mut()
        {
            asked.is_given_up = true;
            self.half.back.clone_from(&asked.text);
            self.half.back_photos.clone_from(&asked.photos);
        }
        if (self.record.as_ref()).is_some_and(|record| !record.is_open()) {
            self.photos_go();
        }
        self.notice = Some(Notice::NotDone(tap.what, why));
        self.saves_now();
    }

    fn is_done(&mut self) {
        if let Some(tap) = self.tap.take()
            && tap.what == What::Keep
        {
            self.half.note.clear();
        }
        self.settled_down();
        self.saves_now();
    }

    fn doubts(&mut self) {
        if let Some(tap) = &mut self.tap {
            tap.in_doubt = true;
            self.notice = Some(Notice::Settling(tap.what));
            if tap.what == What::Answer {
                self.notes_ended(VerdictEnd::Unknown);
            }
        }
    }

    fn takes_part(&mut self, record: Option<&Json>) {
        if let Some(record) = record.and_then(|json| read_record(json, self.mark)) {
            self.takes(record, false);
        }
    }

    /// The newer version that came while an answer was on its way.
    fn takes_what_waits(&mut self) {
        if (!self.answer_is_on_its_way() || self.is_in_doubt())
            && let Some(record) = self.waiting.take()
        {
            self.takes(record, false);
        }
    }

    fn takes_the_thread(&mut self, json: &Json) {
        let entries: Option<Vec<Value>> = serde_json::from_str(json.get()).ok();
        if let (Some(record), Some(entries)) = (&mut self.record, entries) {
            let said = thread(&entries);
            if said.len() >= record.thread.len() {
                record.thread = said;
                self.changes += 1;
            }
        }
        self.sees_what_arrived();
    }

    /// Finds in the record what this phone has sent beside an answer.
    pub(crate) fn sees_what_arrived(&mut self) {
        let Some(record) = &self.record else {
            return;
        };
        let is_over = !record.is_open();
        let is_on_its_way = self.is_on_its_way(What::AskBack);
        let last = self.half.asked_back.last().map(|asked| asked.at);
        let before = self.half.asked_back.len();
        let (back, photos) = (&mut self.half.back, &mut self.half.back_photos);
        self.half.asked_back.retain(|asked| {
            let has_arrived = record.has_said(&asked.text, asked.at);
            if has_arrived && back.trim() == asked.text {
                back.clear();
                photos.retain(|photo| !asked.photos.contains(photo));
            }
            // Once the question is over, nothing arrives any more. Only the end of the last one is still to come.
            !has_arrived && (!is_over || !asked.is_given_up)
        });
        if self.half.asked_back.len() != before {
            self.saves_now();
        }
        let is_there = |at| {
            self.half
                .asked_back
                .iter()
                .any(|asked| Some(asked.at) == at)
        };
        if is_on_its_way && !is_there(last) {
            self.is_done();
        }
        if self.is_in_doubt() {
            self.sees_the_mark();
        }
        let Some(record) = &self.record else {
            return;
        };
        if self.is_on_its_way(What::Dismiss) && !record.is_open() {
            self.is_done();
            self.notice = match record_end(self.record.as_ref()) {
                End::Dismissed => None,
                End::Answered => Some(Notice::AlreadyAnswered),
                End::Other => Some(Notice::NotDone(What::Dismiss, Why::Ended)),
            };
        }
    }

    fn sees_the_mark(&mut self) {
        let is_kept = (self.record.as_ref()).is_some_and(|record| record.kept.is_some());
        let is_done = (is_kept && self.is_on_its_way(What::Keep))
            || (!is_kept && self.is_on_its_way(What::TakeBack));
        if is_done {
            self.is_done();
        }
    }

    /// What the computer of the question offers.
    pub(crate) fn offers(&self) -> Offers {
        let none = Offers {
            dismiss: false,
            ask_back: false,
            keep: false,
            reopen: false,
            park_closed: false,
        };
        let is_it = |key: &ComputerKey| self.place.as_ref() == Some(key);
        let computer = self.around.computers.iter().find(|one| is_it(&one.key));
        let offers = computer.map_or(none, |computer| computer.offers);
        let left = self.place.as_ref().and_then(|key| self.denied.get(key));
        let left = left.copied().unwrap_or(Offers::ALL);
        Offers {
            dismiss: offers.dismiss && left.dismiss,
            ask_back: offers.ask_back && left.ask_back,
            keep: offers.keep && left.keep,
            reopen: offers.reopen && left.reopen,
            park_closed: offers.park_closed && left.park_closed,
        }
    }
}

/// The codes with which a computer says that it doesn't have an operation, or not for this phone or this question.
const NOT_OFFERED: [&str; 7] = [
    "unknown_method",
    "fed_not_exposed",
    "fed_unknown_module",
    "fed_bad_call",
    "fed_mutability_stale",
    "ask_not_user_ask",
    "not_user_ask",
];

enum End {
    Dismissed,
    Answered,
    Other,
}

fn record_end(record: Option<&Record>) -> End {
    use crate::record::Closed;
    match record.and_then(|record| record.closed.as_ref()) {
        Some(Closed::Dismissed { .. }) => End::Dismissed,
        Some(Closed::Answered { .. }) => End::Answered,
        _ => End::Other,
    }
}
