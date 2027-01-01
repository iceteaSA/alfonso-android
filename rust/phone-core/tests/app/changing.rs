//! The way of a change and of a look between the phone and the computers. Answers get lost here, a session breaks while a
//! change is on its way, and a computer tells everybody of an answer while its reply still travels.

use phone_core::phone_changes::Answer;
use phone_core::{
    Call, ChangeEnd, ChangeNumber, FilePiece, LookNumber, Millis, NotRun, PieceForm, Report,
    SessionId, UnknownCause,
};

use crate::asked::refused;
use crate::computer::Service;
use crate::signers::params_of;
use crate::support::SECOND;
use crate::truth::At;
use crate::world::{Conduct, Happening, World};
use crate::writer::is_of_a_chat;

/// How a computer behaves with changes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Manner {
    /// It surely doesn't run.
    DoesNotRun(NotRun),
    /// It never arrives, and nobody can say so.
    Vanishes,
    /// It runs, and nobody can say so.
    LosesTheAnswer,
    /// It's refused with this code.
    Refuses(&'static str),
    /// It's refused with this code and this detail, which is JSON.
    RefusesWith(&'static str, &'static str),
    /// It runs at once, and the reply travels this long.
    Slow(Millis),
    /// It arrives after this time.
    Late(Millis),
    /// The library finds out after a break what became of it.
    FindsOut,
}

/// A change without an end.
pub struct Flying {
    pub at: At,
    session: Option<SessionId>,
    pub call: Call,
    /// The bytes of a file that go with it.
    pub bytes: Vec<u8>,
    form: Option<PieceForm>,
    /// The library gives up then.
    until: Millis,
    manner: Option<Manner>,
    /// It has run.
    has_run: bool,
    /// The answer that travels back.
    answer: Option<Answer>,
}

/// What the driver finds in the app's folder when a piece leaves.
fn read_piece(piece: &FilePiece) -> Option<Vec<u8>> {
    let file = std::fs::read(&piece.path).ok()?;
    let (from, length) = (piece.offset as usize, piece.length as usize);
    Some(file.get(from..from.checked_add(length)?)?.to_vec())
}

/// Whether a card's computer refuses to hear of a yes in a way that the app takes as final.
fn refuses_to_hear(end: &ChangeEnd) -> bool {
    match end {
        ChangeEnd::DidNotRun(NotRun::TooLarge) | ChangeEnd::Ran(Answer::Refused { .. }) => true,
        ChangeEnd::Ran(Answer::Body(body)) => {
            // Approvals was set back to a version that knows no signature for several things.
            let reply: serde_json::Value = serde_json::from_slice(body).unwrap_or_default();
            reply["result"]["code"] == "elicitation_invalid_answer"
        }
        _ => false,
    }
}

impl World {
    /// The core orders a change. It gets exactly one end.
    pub fn change_begins(
        &mut self,
        number: ChangeNumber,
        at: At,
        (call, piece): (Call, Option<FilePiece>),
        time: Millis,
        required: Option<phone_core::SessionId>,
    ) {
        assert!(self.ever_changed.insert(number), "a number came twice");
        if matches!(
            call.operation,
            "dnd.clear" | "session.enqueue_user_message" | "session.send"
        ) {
            self.writer.handoffs.push(call.operation);
        }
        if call.operation == "session.enqueue_user_message" {
            let body = params_of(&call);
            let id = body["clientMessageId"].as_str().expect("an id");
            self.writer
                .enqueue_handoffs
                .push((id.to_owned(), body["ageMs"].as_i64()));
        }
        self.watch_what_leaves(at, &call);
        self.a_run_leaves(number, at, &call);
        // The phone tells each new session by itself which key signs for it. That's nothing that the person has done.
        let is_about_the_key = ["callosum", "claustrum"].contains(&call.service)
            && call.operation.ends_with("_register");
        self.tally.changes += u32::from(!is_about_the_key);
        *self
            .tally
            .operations
            .entry(call.operation.to_owned())
            .or_default() += 1;
        let manner = match call.operation {
            "page.bundle" => self.library.seals,
            _ => self.manners.get(&at).copied(),
        };
        let session = self
            .living_session(at)
            .filter(|id| required.is_none_or(|needed| needed == *id));
        let flying = Flying {
            at,
            session,
            call,
            bytes: Vec::new(),
            form: piece.as_ref().map(|piece| piece.form),
            until: self.now() + time,
            manner,
            has_run: false,
            answer: None,
        };
        self.flying.insert(number, flying);
        if session.is_none() {
            let end = ChangeEnd::DidNotRun(NotRun::NoConnection);
            return self.change_ends(number, end, self.delay);
        }
        if let Some(piece) = piece {
            let Some(bytes) = read_piece(&piece) else {
                let end = ChangeEnd::DidNotRun(NotRun::NotReadable);
                return self.change_ends(number, end, 0);
            };
            self.tally.pieces.push(piece.length);
            if let Some(flying) = self.flying.get_mut(&number) {
                flying.bytes = bytes;
            }
            self.report(Report::ChangeLeaves(number));
        }
        let after = match manner {
            Some(Manner::DoesNotRun(why)) => {
                return self.change_ends(number, ChangeEnd::DidNotRun(why), 2 * self.delay);
            }
            Some(Manner::Vanishes) => {
                return self.change_ends(
                    number,
                    ChangeEnd::Unknown(UnknownCause::DeadlinePassed),
                    time,
                );
            }
            Some(Manner::Late(after)) => after,
            _ => 0,
        };
        self.put(
            self.now() + self.delay + after,
            Happening::ChangeArrives(number),
        );
    }

    pub fn change_ends(&mut self, number: ChangeNumber, end: ChangeEnd, after: Millis) {
        if let Some(flying) = self.flying.get(&number)
            && flying.call.operation == "consent.answer"
            && self.is_signed_yes(flying.at, &flying.call)
            && refuses_to_hear(&end)
        {
            let params = params_of(&flying.call);
            let id = params["elicitationId"].as_str().expect("an id");
            let card = (flying.at, id.to_owned());
            self.truth.guards.deaf.insert(card);
        }
        let at = self.now() + after;
        self.put(at, Happening::ChangeEnds(number, end));
    }

    /// The change is at the computer, if the session has lived that long.
    pub fn change_arrives(&mut self, number: ChangeNumber) {
        let Some(flying) = self.flying.get(&number) else {
            return;
        };
        let (at, until, manner) = (flying.at, flying.until, flying.manner);
        let left = (until - self.now()).max(0);
        let lives = flying
            .session
            .is_some_and(|session| self.living_session(at) == Some(session));
        if !lives {
            // It broke on the way. Sometimes the library knows that nothing has left.
            return if self.random.once_in(2) {
                self.change_ends(number, ChangeEnd::DidNotRun(NotRun::NoConnection), 0);
            } else {
                self.change_ends(
                    number,
                    ChangeEnd::Unknown(UnknownCause::ConnectionEnded),
                    left,
                );
            };
        }
        if let Some(Manner::Refuses(code)) = manner {
            return self.change_ends(number, ChangeEnd::Ran(refused(code)), self.delay);
        }
        if let Some(Manner::RefusesWith(code, detail)) = manner {
            let refusal = Answer::Refused {
                code: code.to_owned(),
                detail: Some(detail.into()),
                message: None,
            };
            return self.change_ends(number, ChangeEnd::Ran(refusal), self.delay);
        }
        // A run can wait for the person at the computer. Then its answer comes with that word.
        if let Some(answer) = self.run_change(number) {
            self.is_answered(number, answer);
        } else {
            let end = ChangeEnd::Unknown(UnknownCause::DeadlinePassed);
            self.change_ends(number, end, left);
        }
    }

    pub fn approval_has_come(&mut self, number: ChangeNumber) {
        if let Some(answer) = self.is_approved(number)
            && self.flying.contains_key(&number)
        {
            self.is_answered(number, answer);
        }
    }

    /// The computer's answer travels back.
    fn is_answered(&mut self, number: ChangeNumber, answer: Answer) {
        let (manner, until) = (self.flying[&number].manner, self.flying[&number].until);
        let left = (until - self.now()).max(0);
        let travels = match manner {
            Some(Manner::LosesTheAnswer) => {
                return self.change_ends(
                    number,
                    ChangeEnd::Unknown(UnknownCause::ConnectionEnded),
                    left,
                );
            }
            Some(Manner::Slow(span)) => span.min(left),
            _ => 0,
        };
        let arrives = self.now() + self.delay + travels;
        self.put(arrives, Happening::ReplyArrives(number));
        if let Some(flying) = self.flying.get_mut(&number) {
            flying.answer = Some(answer);
        }
    }

    /// The computer does it, and tells everybody who watches it. `None` if it has to wait with that.
    fn run_change(&mut self, number: ChangeNumber) -> Option<Answer> {
        let flying = &self.flying[&number];
        let (at, call) = (flying.at, flying.call.clone());
        self.watch_what_runs(at, &call);
        let (mut bytes, mut form) = (Vec::new(), None);
        if let Some(flying) = self.flying.get_mut(&number) {
            flying.has_run = true;
            (bytes, form) = (std::mem::take(&mut flying.bytes), flying.form);
        }
        if call.operation == "commands.run" {
            return self.a_run_arrives(number, at, &call);
        }
        Some(self.changes(at, &call, (bytes, form)))
    }

    fn changes(
        &mut self,
        at: At,
        call: &Call,
        (bytes, form): (Vec<u8>, Option<PieceForm>),
    ) -> Answer {
        self.truth.asked.now = self.now();
        if crate::caller::is_of_calls(call) {
            return self.serves_a_call(at, call);
        }
        if ["colliculus", "striatum"].contains(&call.service) {
            let now = self.now();
            let studio = self.speaker.studios.entry(at).or_default();
            return studio.serves(call, &bytes, now);
        }
        // The driver writes base64, and here it's as if the computer had read it already.
        let as_they_are = (form == Some(PieceForm::Raw)).then_some(&bytes[..]);
        let as_a_text = matches!(form, Some(PieceForm::Base64(_))).then_some(&bytes[..]);
        if let Some(answer) = (self.truth).takes_a_photo(at, call, (as_they_are, as_a_text)) {
            return answer;
        }
        if let Some(answer) = self.is_said_in_a_chat(at, call) {
            return answer;
        }
        if is_of_a_chat(call) {
            return self.runs_in_a_chat(at, call, &bytes);
        }
        if call.operation == "page.bundle" {
            let answer = self.library.serve(at, call);
            if let Answer::Body(body) = &answer {
                self.library.bytes.1 += body.len();
            }
            return answer;
        }
        if call.operation == "push.sender_key_ack" {
            return self.hears_an_acknowledgement(at, call);
        }
        if call.operation == phone_wire::PRESENCE_REPORT {
            return self.hears_where_the_person_is(at, call);
        }
        self.truth.guards.real = self.real();
        let answer = self.truth.change_at(at, call);
        self.tell_truth();
        answer
    }

    /// The reply is at the phone, if the session has lived that long. Otherwise the library asks in the next one.
    pub fn reply_arrives(&mut self, number: ChangeNumber) {
        let Some(flying) = self.flying.get(&number) else {
            return;
        };
        let lives = flying
            .session
            .is_some_and(|session| self.living_session(flying.at) == Some(session));
        let left = (flying.until - self.now()).max(0);
        let answer = flying.answer.clone().expect("it has run");
        let finds_out = flying.manner == Some(Manner::FindsOut) || self.random.once_in(2);
        if lives {
            self.change_ends(number, ChangeEnd::Ran(answer), 0);
        } else if finds_out && left > SECOND {
            self.change_ends(number, ChangeEnd::Ran(answer), SECOND);
        } else {
            self.change_ends(
                number,
                ChangeEnd::Unknown(UnknownCause::ConnectionEnded),
                left,
            );
        }
    }

    pub fn change_has_ended(&mut self, number: ChangeNumber, end: ChangeEnd) {
        if self.flying.contains_key(&number) {
            self.watch_the_end(number, &end);
            self.a_run_has_ended(number, &end);
            let call = self.flying[&number].call.clone();
            self.a_call_has_ended(&call, matches!(end, ChangeEnd::Ran(_)));
            self.flying.remove(&number);
            self.report(Report::ChangeEnded(number, end));
            self.the_next_page_is_sealed(number);
        } else if let Some(place) = self.library.behind.iter().position(|its| its.0 == number) {
            // Its time was over before it had its turn.
            self.library.behind.remove(place);
            self.report(Report::ChangeEnded(number, end));
        }
    }

    /// The app is gone. What it had handed to the network can still arrive.
    pub fn changes_without_an_app(&mut self) {
        for (number, flying) in std::mem::take(&mut self.flying) {
            let has_left = flying.session.is_some() && !flying.has_run;
            let can_arrive = !matches!(
                flying.manner,
                Some(
                    Manner::DoesNotRun(_)
                        | Manner::Vanishes
                        | Manner::Refuses(_)
                        | Manner::RefusesWith(..)
                )
            );
            if has_left && can_arrive && self.random.once_in(2) {
                self.flying.insert(number, flying);
                self.run_change(number);
                self.flying.remove(&number);
            }
        }
    }

    // Looks

    pub fn look_begins(&mut self, look: LookNumber, at: At, call: Call, time: Millis) {
        self.asks_nobody_lost(at, &call);
        *self
            .tally
            .looks
            .entry(call.operation.to_owned())
            .or_default() += 1;
        self.looks.insert(look);
        let Some(session) = self.living_session(at) else {
            let nothing = Happening::Looked(look, None, None);
            return self.put(self.now() + self.delay, nothing);
        };
        self.put(self.now() + time, Happening::Looked(look, None, None));
        if self.looks_get_lost {
            return;
        }
        let arrives = self.now() + self.delay;
        self.put(arrives, Happening::LookArrives(look, session, call));
    }

    pub fn look_arrives(&mut self, look: LookNumber, session: SessionId, call: &Call) {
        if let Some(at) = self.at_of(session) {
            let is_for_a_picture = call.operation == "agent.avatar_read";
            let mut back = self.now() + self.delay;
            self.truth.guards.real = self.real();
            let is_about_notes =
                call.operation.starts_with("review.") || call.operation == "artifact.read_range";
            let is_of_a_history = matches!(call.operation, "agent.details" | "work.row");
            if let Some(said) = self.serves_copies(at, call) {
                if let Some(said) = said {
                    self.put(back, Happening::Looked(look, Some(said), Some(session)));
                }
                return;
            }
            let details = match call.operation {
                "session.details" => self.serves_commands(at, call),
                _ => None,
            };
            let mut answer = if let Some(details) = details {
                let Some(details) = details else { return };
                details
            } else if is_of_a_history {
                self.computers[at].history(call, &self.truth)
            } else if call.operation == "realtime.token" {
                let answer = self.serves_a_call(at, call);
                if std::mem::take(&mut self.caller.loses_token_answer) {
                    self.break_session(at, 0);
                    self.has_looked(look, None, None);
                    return;
                }
                answer
            } else if call.operation == "media.prepare" {
                let now = self.now();
                self.speaker
                    .studios
                    .entry(at)
                    .or_default()
                    .serves(call, &[], now)
            } else if is_about_notes {
                self.truth.serves_notes(at, call)
            } else if is_of_a_chat(call) {
                self.runs_in_a_chat(at, call, &[])
            } else {
                self.truth.looked_at(at, call)
            };
            match (self.conduct(at, Service::Pictures)).filter(|_| is_for_a_picture) {
                Some(Conduct::Hangs) => return,
                Some(Conduct::RefusesReadings(_)) => answer = refused("busy"),
                Some(Conduct::LosesReadings) => {
                    return self.put(back, Happening::Looked(look, None, None));
                }
                Some(Conduct::GarbledAnswers) => answer = Answer::Body(b"[{".to_vec()),
                Some(Conduct::Slow(span) | Conduct::LongAnswers(span)) => back += span,
                _ => {}
            }
            self.put(back, Happening::Looked(look, Some(answer), Some(session)));
        }
    }

    pub fn has_looked(
        &mut self,
        look: LookNumber,
        answer: Option<Answer>,
        session: Option<SessionId>,
    ) {
        // The first word about it counts.
        if self.looks.remove(&look) {
            self.report(Report::Looked(look, answer, session));
        }
    }
}
