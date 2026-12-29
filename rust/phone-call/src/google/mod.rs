//! A call with Google's voices.
//!
//! Google allows one connection for each call. So the computer can't listen in, and the phone alone carries what the voice asks,
//! what it's told, what was said, and what it costs. **Nothing is done or counted twice, and nothing is silently lost.**
//!
//! [`Google`] is what this kind of call has beyond the other one, and `call` holds it from the moment at which the computer has
//! given the first pass. `pass` is that permission, `link` the connection, `said` reads what Google says, `lines` makes whole
//! lines of it, `tools` carries the voice's questions, `outbox` what Google is told, and `reports` what the computer is told.

mod lines;
mod link;
mod outbox;
mod pass;
mod reports;
mod said;
mod tools;

use std::collections::BTreeSet;

use lines::Lines;
use link::{Gone, Link};
use outbox::Outbox;
use pass::Pass;
use said::{Cannot, Cost, Heard};
use tools::Tools;

pub(crate) use reports::Reports;

use crate::errand::Errand;
use crate::events::{
    Action, Answer, AskId, CallNumber, CloseId, ComputerId, How, Message, Millis, Note, Outcome,
    PostId, Request, SayId, Sdp,
};
use crate::limits::{ATTACH_TRIES, ATTACH_TRY, LAST_COUNT, SOON};
use crate::page::{Failure, Why};
use crate::turn::Turn;
use crate::wire::{self, Refusal};
use crate::words::Said;

/// This kind's own part of a call.
#[derive(Debug)]
pub(crate) struct Google {
    call: CallNumber,
    computer: ComputerId,
    /// The call's number, as the computer gets it.
    id: String,
    model: String,
    /// Google's own id of the call.
    interaction: String,
    /// What the computer wants back once the call has begun.
    token_ref: String,
    attach: Errand,
    attach_tries: u32,
    /// The computer has noted that the call has begun. Before that nothing that Google says counts.
    is_attached: bool,
    /// What Google has said before that, and when it came.
    early: Vec<(Millis, Message)>,
    pass: Pass,
    link: Link,
    lines: Lines,
    tools: Tools,
    outbox: Outbox,
    /// The ids of everything that was given to the voice to speak.
    spoken: BTreeSet<String>,
    reports: Reports,
}

/// How far the word went out that the call has begun.
pub(crate) enum Attached {
    NotYet,
    Yes,
    Never(Failure),
}

/// What a message of Google was about, for the call itself.
#[derive(Clone, Debug, Default)]
pub(crate) struct News {
    /// Somebody has said something.
    pub is_word: bool,
    pub why: Option<Why>,
}

impl From<Result<(), Gone>> for News {
    fn from(result: Result<(), Gone>) -> Self {
        Self {
            is_word: false,
            why: result.err().map(|Gone| Why::ProviderLost),
        }
    }
}

impl Google {
    /// The computer has given the first pass. `request` has asked for it, and `sent` is when it left.
    pub fn new(
        (call, computer): (CallNumber, ComputerId),
        model: String,
        pass: wire::Pass,
        (request, sent): (Request, Millis),
        ahead: Option<Millis>,
        turn: &mut Turn,
    ) -> Self {
        let (interaction, token_ref) = (pass.interaction.clone(), pass.token_ref.clone());
        let mut pass = Pass::new(request, pass, sent, turn);
        if let Some(ahead) = ahead {
            pass.clock(ahead);
        }
        Self {
            call,
            computer,
            id: call.id(),
            model,
            interaction,
            token_ref,
            attach: Errand::default(),
            attach_tries: 0,
            is_attached: false,
            early: Vec::new(),
            pass,
            link: Link::new(call, turn),
            lines: Lines::default(),
            tools: Tools::default(),
            outbox: Outbox::default(),
            spoken: BTreeSet::new(),
            reports: Reports::default(),
        }
    }

    // ---- The pass ----

    pub fn clock(&mut self, ahead: Millis) {
        self.pass.clock(ahead);
    }

    /// The end of the pass.
    pub fn until(&self) -> Millis {
        self.pass.until()
    }

    pub fn is_over(&self, turn: &mut Turn) -> bool {
        self.pass.is_over(turn)
    }

    /// Whether sound and pictures may go out, as far as it's about Google.
    pub fn is_open(&self, turn: &Turn) -> bool {
        self.link.stands() && self.pass.holds(turn)
    }

    // ---- The connection ----

    /// Whether the connection carries the call.
    pub fn stands(&self) -> bool {
        self.link.stands()
    }

    /// Whether there is a connection that can be lost. Before the first one, the phone still closes the one for the other kind.
    pub fn is_made(&self) -> bool {
        !self.link.needs_an_address()
    }

    /// The connection is lost, or its channel, or Google wants another one.
    pub fn is_lost(&mut self, turn: &mut Turn) -> Result<(), Gone> {
        self.link.is_lost(turn)
    }

    pub fn closed(&mut self, number: CloseId) {
        if self.link.closed(number) {
            // Until this moment the old connection could still bring the end of a line. Now it's too late for that.
            self.lines.break_all();
            self.outbox.closed();
        }
    }

    pub fn offered(&mut self, offer: Option<Sdp>, turn: &mut Turn) -> Result<(), Gone> {
        self.link.offered(offer, &mut self.pass, turn)
    }

    /// Google's answer to an offer. Says whether it takes a picture, once there's a connection to be made with it.
    pub fn posted(
        &mut self,
        post: PostId,
        body: Option<&Message>,
        turn: &mut Turn,
    ) -> Result<Option<bool>, Gone> {
        self.link.posted(post, body, turn)
    }

    // ---- The beginning ----

    /// Tells the computer that the call has begun, until it has noted that. The words are the same each time.
    pub fn attach(&mut self, is_here: bool, turn: &mut Turn) -> Attached {
        if let Some(ask) = self.attach.is_lost(turn) {
            self.attach.ended(ask);
        }
        if self.attach.is_out() {
            return Attached::NotYet;
        }
        if self.attach_tries >= ATTACH_TRIES {
            return Attached::Never(Why::CouldNotStart.into());
        }
        if is_here && self.attach.is_due(turn) {
            self.attach_tries += 1;
            let request = wire::call_started(&self.id, &self.token_ref, &self.interaction);
            self.attach
                .send(self.computer, request, How::Change, ATTACH_TRY, turn);
        }
        Attached::NotYet
    }

    fn attach_ended(&mut self, outcome: &Outcome, turn: &Turn) -> Attached {
        match outcome {
            Outcome::Ran(Answer::Body(bytes)) => {
                if !wire::is_started(bytes, &self.id, &self.interaction) {
                    return Attached::Never(Why::CouldNotStart.into());
                }
                self.is_attached = true;
                return Attached::Yes;
            }
            Outcome::Ran(Answer::Refused { code, detail }) => {
                let refusal = Refusal::read(code.clone(), detail.as_deref());
                if !refusal.passes() {
                    return Attached::Never(Failure {
                        why: refusal.why_not_started(),
                        causes: refusal.causes,
                    });
                }
            }
            Outcome::DidNotRun => self.attach_tries -= 1,
            Outcome::Unknown | Outcome::LeftOut => {}
        }
        self.attach.rests_until(turn.after(SOON));
        Attached::NotYet
    }

    /// The call runs from now on. What Google has said meanwhile counts now, in its order.
    pub fn begins(&mut self, turn: &mut Turn) -> News {
        let mut all = News::default();
        for (came, message) in std::mem::take(&mut self.early) {
            let news = self.takes(came, &message, turn);
            all.is_word |= news.is_word;
            all.why = all.why.take().or(news.why);
        }
        all
    }

    // ---- What Google says ----

    /// A message of Google while the call isn't there yet. Says whether it carries the connection now.
    pub fn hears_early(&mut self, message: Message, turn: &Turn) -> bool {
        let heard = said::read(&message, &self.interaction).map(|read| read.heard);
        let is_connected = matches!(heard, Ok(Heard::Connected)) && self.link.connected();
        self.early.push((turn.now.steady, message));
        is_connected
    }

    /// A message of Google while the call runs.
    pub fn hears(&mut self, message: &Message, turn: &mut Turn) -> News {
        self.takes(turn.now.steady, message, turn)
    }

    fn takes(&mut self, came: Millis, message: &Message, turn: &mut Turn) -> News {
        let read = match said::read(message, &self.interaction) {
            Ok(read) => read,
            Err(Cannot::AnotherInteraction) => {
                turn.act(Action::Note(Note::AnotherInteraction));
                return News::default();
            }
            Err(Cannot::Unreadable) => {
                self.lines.loses_something();
                turn.act(Action::Note(Note::Unreadable));
                return News::default();
            }
        };
        self.costs(&read.cost, turn);
        let mut news = News::default();
        match read.heard {
            Heard::Connected => {
                self.link.connected();
            }
            Heard::WantsAnother => return self.is_lost(turn).into(),
            Heard::Over => news.why = Some(Why::ProviderLost),
            Heard::Piece(piece) => {
                news.is_word = true;
                self.takes_line(piece, turn);
            }
            Heard::Question(asked) => {
                let place = self.lines.place();
                self.tools.take(asked, came, place, &mut self.outbox);
            }
            Heard::NoWayToAnswer => turn.act(Action::Note(Note::NoWayToAnswer)),
            Heard::Error => turn.act(Action::Note(Note::GoogleError)),
            Heard::Else => {}
        }
        news
    }

    fn costs(&mut self, cost: &Cost, turn: &mut Turn) {
        let is_told = match cost {
            Cost::Nothing => true,
            Cost::Whole(message) => self.reports.costs(message, turn),
            Cost::Unreadable => false,
        };
        if !is_told {
            turn.act(Action::Note(Note::CostLeftOut));
        }
    }

    fn takes_line(&mut self, piece: said::Piece, turn: &Turn) {
        if let Some(line) = self.lines.take(piece) {
            self.reports.says(&line, turn);
        }
    }

    pub fn said(&self) -> Option<Said> {
        self.lines.said()
    }

    /// The channel has taken a message.
    pub fn told(&mut self, say: SayId, turn: &Turn) {
        if let Some(say_id) = self.outbox.told(say) {
            self.reports.spoke(&say_id, turn);
        }
    }

    // ---- What the computer says ----

    /// The Fonso wants something spoken. The computer says it again whenever the watch is opened anew, until a report names it.
    pub fn say(&mut self, say_id: Option<String>, text: &str, turn: &mut Turn) {
        let Some(say_id) = say_id else {
            return turn.act(Action::Note(Note::SayWithoutId));
        };
        if self.spoken.insert(say_id.clone()) {
            self.outbox.speaks(say_id, text);
        }
    }

    pub fn session_up(&mut self) {
        self.pass.try_again();
        self.attach.needs_no_pause();
        self.tools.try_again();
        self.reports.try_again();
    }

    /// Takes the end of a question or a change. `None` if it isn't one of these.
    pub fn ended(&mut self, ask: AskId, outcome: &Outcome, turn: &mut Turn) -> Option<Attached> {
        let after = |failure: Option<Failure>| failure.map_or(Attached::NotYet, Attached::Never);
        let pass = (self.pass).ended(ask, outcome, &self.model, &self.interaction, turn);
        if let Some(why) = pass {
            return Some(after(why));
        }
        if self.attach.ended(ask).is_some() {
            return Some(self.attach_ended(outcome, turn));
        }
        if self.tools.ended(ask, outcome, &mut self.outbox, turn) {
            return Some(Attached::NotYet);
        }
        // Without reports nobody would count what the call costs.
        let report = self.reports.ended(ask, outcome)?;
        Some(after(report.is_err().then(|| Why::ComputerForgot.into())))
    }

    // ---- What is due ----

    /// Does what is due. The connection can be gone for good.
    pub fn go_on(&mut self, is_here: bool, turn: &mut Turn) -> Result<(), Gone> {
        if let Some(ask) = self.pass.is_lost(turn) {
            let _ = self.ended(ask, &Outcome::Unknown, turn);
        }
        if self.is_attached {
            let (lines, outbox) = (&mut self.lines, &mut self.outbox);
            self.tools.look(is_here, lines, outbox, turn);
            // What Google is told goes before what the computer is asked, because the voice waits for it.
            if self.link.stands() && !self.outbox.go_on(self.call, turn) {
                self.outbox.stalls()?;
                self.is_lost(turn)?;
            }
            let until = self.tools.passes_on_at();
            while let Some(line) = self.lines.next(until) {
                self.reports.says(&line, turn);
            }
            let (id, computer) = (&self.id, self.computer);
            let (lines, reports) = (&self.lines, &mut self.reports);
            self.tools
                .go_on(id, computer, is_here, lines, reports, turn);
            self.reports.go_on(id, computer, is_here, turn);
        }
        self.link.go_on(&self.pass, turn)?;
        let is_needed = self.link.needs_an_address();
        self.pass.go_on(self.computer, is_here, is_needed, turn);
        Ok(())
    }

    // ---- The end ----

    /// Whether Google can still be asked for its last count. Not without a connection, and not without a pass.
    pub fn can_say_farewell(&self, turn: &Turn) -> bool {
        self.is_attached && self.is_open(turn)
    }

    /// Nothing is asked or answered any more. Returns the question that nobody waits for now.
    pub fn close(&mut self) -> Option<AskId> {
        self.lines.close();
        self.tools.close();
        self.pass.give_up()
    }

    /// Says to Google that the call is over. Returns until when its last count is waited for.
    pub fn says_farewell(&mut self, turn: &mut Turn) -> Millis {
        let say = turn.say_number();
        turn.act(Action::Say {
            call: self.call,
            say,
            message: outbox::complete(),
        });
        turn.after(LAST_COUNT).min(self.until())
    }

    /// A message of Google after that. Only the cost still counts, and the end of a line that had begun before. Says whether
    /// Google is done.
    pub fn hears_last(&mut self, message: &Message, turn: &mut Turn) -> bool {
        let Ok(read) = said::read(message, &self.interaction) else {
            return false;
        };
        self.costs(&read.cost, turn);
        match read.heard {
            Heard::Piece(piece) => self.takes_line(piece, turn),
            Heard::Over => return true,
            _ => {}
        }
        false
    }

    /// Everything that the computer doesn't have yet. `None` if it never knew that the call has begun: then it takes none.
    pub fn into_reports(mut self, turn: &Turn) -> Option<Last> {
        if !self.is_attached {
            return None;
        }
        // Whoever was still speaking wasn't heard to the end, so their line is no line. All others have nothing to wait for.
        self.lines.break_all();
        while let Some(line) = self.lines.next(None) {
            self.reports.says(&line, turn);
        }
        self.reports.close_the_last();
        Some(Last {
            until: self.until(),
            reports: self.reports,
        })
    }
}

/// What the end of a call still has to tell the computer. It's only in memory.
#[derive(Debug)]
pub(crate) struct Last {
    pub reports: Reports,
    /// The computer takes them as long as the last pass holds. After that it has closed its count.
    pub until: Millis,
}
