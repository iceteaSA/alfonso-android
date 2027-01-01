//! The way of every tap through `phone_changes`: from a command of the app or from an open page to its one reply.

use std::collections::BTreeMap;

use phone_changes::{
    Action, AgreeToPost, Answer, ChangeId, Changes, Command as TapCommand, CommandId as TapNumber,
    ComputerId, Event, Given, Kind, Outcome, StorageTrouble, Tap, Untold, WhyNot,
};
use phone_question::{PhotosOf, TapId};
use phone_store::{Error, Known, Start};
use phone_views::{ComputerKey, FonsoId, Input, Millis, NeedsKey, Now, QuestionId, RoomId};
use phone_wire::PRESENCE_REPORT;
use phone_wire::services::CINGULATE;

use super::ends::{outcome_of, refusal_of_the_driver};
use super::moves::Follows;
use super::{Do, Doing, Named, Number};
use crate::calls::Call;
use crate::chatting::{ChatChange, end_of_change};
use crate::driver::{ChangeEnd, ChangeNumber, FilePiece, NotRun, Order};
use crate::kotlin::{CommandId, End, Refused};
use crate::replies;
use crate::storing::Job;
use crate::voicing::VoiceNews;

/// No computer has this number: those of the paired ones begin at 1.
const NOBODY: Number = 0;

/// Who waits for the end of a tap.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Owner {
    /// A command of the app.
    App,
    Question(QuestionId, TapId),
    Approval(phone_approval::AnswerId),
    /// The page of the permissions.
    Revoke(phone_permissions::CallId, ComputerKey),
    /// The commands of a chat. The number of the tap is that of the press.
    Run,
    /// A feature, by its global tap number. Only its own calls can be rechecked before dispatch.
    Feature {
        number: u64,
        recheck: bool,
    },
}

/// What a tap settles when it's done, and with which version.
pub(super) type Settles = Option<(NeedsKey, i64)>;

/// A tap without a reply.
pub(super) struct OpenTap {
    pub owner: Owner,
    /// The computer that it goes to. It can become another one when its Fonso moves.
    pub computer: Number,
    /// The Fonso that it's about, and what is known of its moves.
    pub follows: Follows,
    /// Its line is on the storage, so its end belongs there, too.
    has_line: bool,
    settles: Settles,
    /// It waits for its end at the driver.
    is_out: bool,
    /// It has been out at least once.
    pub has_been_out: bool,
    /// When it went out last.
    sent_at: Millis,
    /// The field whose photos go along, if it can have some.
    pub photos: Option<PhotosOf>,
    /// The room and the number of the post that it agrees to.
    agrees: Option<(RoomId, u64)>,
    /// Nothing of it may leave any more. It was allowed behind a check of the person, and the phone was locked since.
    pub is_void: bool,
}

/// The computer's own words, if there are any.
fn answer_in(end: &ChangeEnd) -> Option<Answer> {
    match end {
        ChangeEnd::Ran(answer) => Some(answer.clone()),
        ChangeEnd::DidNotRun(_) | ChangeEnd::Unknown(_) => None,
    }
}

/// Whose a change at the driver is.
pub(super) enum Out {
    Tap(ChangeId, Option<CommandId>),
    /// It's signed already: a card has to hear that a vault has allowed what it asks for, or a computer gets signed permissions. No
    /// command waits for it.
    Signed(ChangeId),
    /// Where the person is.
    Here(ChangeId),
    /// A post, a message, a set of notes, a call about a file or a registration of the approval key, by its place in the
    /// queue.
    Ticket(phone_changes::Ticket),
    /// Something that the open chat has changed, by the number of its call.
    Chat(phone_chat::Number),
    /// A call about a voice message.
    Voice(phone_voice::CallId),
    Wake(FonsoId),
    WentBackSeen(phone_permissions::SeenWentBack),
}

pub(super) struct Taps {
    changes: Changes,
    lasting_offset: Millis,
    pub open: BTreeMap<CommandId, OpenTap>,
    /// Commands that were given again, until the storage has said what it knows of them.
    again: BTreeMap<CommandId, (ComputerKey, Tap, Option<FonsoId>)>,
    last: u64,
    pub out: BTreeMap<ChangeNumber, Out>,
    /// What is being told just now is the answer to a look, and not to a tap.
    is_a_look: bool,
}

/// A tap of a page.
pub(super) struct PageTap {
    pub id: CommandId,
    pub owner: Owner,
    pub computer: Number,
    /// The Fonso that it's about, if there's one.
    pub fonso: Option<FonsoId>,
    pub tap: Tap,
    /// The moment of the tap as the time of day, if the page has named it.
    pub at: Option<Millis>,
    pub until: Option<Millis>,
    pub settles: Settles,
}

impl Taps {
    pub fn start(
        left: phone_changes::Found,
        now: Now,
        lasting_offset: Millis,
    ) -> (Self, Vec<Action>) {
        let (changes, first) = Changes::start(left, of_changes(now, lasting_offset));
        let taps = Self {
            changes,
            lasting_offset,
            open: BTreeMap::new(),
            again: BTreeMap::new(),
            last: 0,
            out: BTreeMap::new(),
            is_a_look: false,
        };
        (taps, first)
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.changes.wake_at()
    }

    pub fn owed(&self, computer: Number) -> impl Iterator<Item = &phone_changes::Owed> {
        self.changes.owed(ComputerId(computer))
    }

    pub fn resets(&self) -> phone_changes::OpenResets {
        self.changes.resets()
    }

    /// The questions that end with a tap that is under way.
    pub fn settling(&self) -> impl Iterator<Item = &QuestionId> {
        let settled = self.open.values().filter_map(|tap| tap.settles.as_ref());
        settled.filter_map(|(key, _)| match key {
            NeedsKey::Question(question) => Some(question),
            NeedsKey::Approval(_) | NeedsKey::Feature(_) => None,
        })
    }

    /// The computers for which somebody waits.
    pub fn under_way(&self) -> impl Iterator<Item = Number> {
        self.open.values().map(|tap| tap.computer)
    }
}

fn of_changes(now: Now, lasting_offset: Millis) -> phone_changes::Now {
    phone_changes::Now {
        steady: now.steady,
        real: now.real,
        lasting: now.steady.saturating_add(lasting_offset),
    }
}

impl Doing {
    /// The questions with an answer that may have arrived, by the command that carries it.
    pub fn answers_on_their_way(&self) -> Vec<(QuestionId, CommandId)> {
        self.taps
            .open
            .iter()
            .filter_map(|(id, tap)| match (&tap.owner, &tap.settles) {
                (Owner::Question(_, _), Some((NeedsKey::Question(question), _)))
                    if tap.has_been_out =>
                {
                    Some((question.clone(), *id))
                }
                _ => None,
            })
            .collect()
    }

    /// A tap of the app itself. `fonso` is the one that it's about, if there's one.
    pub fn tap(
        &mut self,
        id: CommandId,
        computer: &ComputerKey,
        (tap, fonso): (Tap, Option<FonsoId>),
        again: bool,
        now: Now,
    ) {
        if again {
            // An earlier core may have sent it, and only its line can say so. That comes before everything else: the
            // computer may have been unpaired since, and "not paired" would say that nothing has happened.
            self.taps.again.insert(id, (computer.clone(), tap, fonso));
            return self.act(Do::Job(Job::LookUp(id)));
        }
        let Some(computer) = self.number_of(computer) else {
            return self.act(Do::Reply(id, End::Refused(Refused::NotPaired)));
        };
        self.sleep_tapped(&tap, now);
        self.begins(id, Owner::App, computer, fonso, None);
        self.gives(id, computer, tap, Given::First, None, now);
    }

    /// The storage says what it knows of a command that was given again.
    pub fn looked_up(&mut self, id: CommandId, known: Result<Option<Known>, Error>, now: Now) {
        let Some((computer, tap, fonso)) = self.taps.again.remove(&id) else {
            return;
        };
        let given = match known {
            Ok(Some(Known::Ended(reply))) => {
                return self.act(Do::Reply(id, replies::read(&reply)));
            }
            Ok(Some(Known::Started)) => Given::AgainStarted,
            Ok(None) => Given::AgainWithoutLine,
            // Nobody can say whether it has gone out, so it mustn't go again.
            Err(_) => Given::AgainStarted,
        };
        let computer = match self.number_of(&computer) {
            Some(computer) => computer,
            // Nothing goes there. The person only hears that it may have run.
            None if given == Given::AgainStarted => NOBODY,
            None => return self.act(Do::Reply(id, End::Refused(Refused::NotPaired))),
        };
        self.begins(id, Owner::App, computer, fonso, None);
        if given == Given::AgainStarted
            && let Some(tap) = self.taps.open.get_mut(&id)
        {
            tap.has_line = true;
        }
        self.gives(id, computer, tap, given, None, now);
    }

    /// A tap of an open page.
    pub(super) fn page_taps(&mut self, tap: PageTap, now: Now) {
        self.sleep_tapped(&tap.tap, now);
        self.begins(tap.id, tap.owner, tap.computer, tap.fonso, tap.settles);
        if let Some(open) = self.taps.open.get_mut(&tap.id) {
            open.photos = match tap.tap {
                Tap::Answer(_) => Some(PhotosOf::Answer),
                Tap::Clarify(_) => Some(PhotosOf::Back),
                _ => None,
            };
        }
        // The page has named the moment, and recognizes by it later what has arrived.
        let real = tap.at.unwrap_or(now.real);
        let then = Now { real, ..now };
        self.gives(tap.id, tap.computer, tap.tap, Given::First, tap.until, then);
    }

    fn begins(
        &mut self,
        id: CommandId,
        owner: Owner,
        computer: Number,
        fonso: Option<FonsoId>,
        settles: Settles,
    ) {
        let tap = OpenTap {
            owner,
            computer,
            follows: Follows::new(fonso),
            has_line: false,
            settles,
            is_out: false,
            has_been_out: false,
            sent_at: 0,
            photos: None,
            agrees: None,
            is_void: false,
        };
        self.taps.open.insert(id, tap);
    }

    fn gives(
        &mut self,
        id: CommandId,
        computer: Number,
        tap: Tap,
        given: Given,
        until: Option<Millis>,
        now: Now,
    ) {
        if let Tap::AgreeToPost(AgreeToPost { room, post }) = &tap {
            // The post says at once that it's on its way.
            let its = (RoomId::from(room.as_str()), *post);
            if let Some(tap) = self.taps.open.get_mut(&id) {
                tap.agrees = Some(its.clone());
            }
            self.agrees(its, true);
        }
        let command = TapCommand {
            id: TapNumber(id),
            computer: ComputerId(computer),
            given,
            tap,
            until,
        };
        self.tell_changes(Event::Tap(command), None, now);
    }

    /// When it has been done, the room shows it, and nobody has to say anything here.
    fn agrees(&mut self, (room, seq): (RoomId, u64), is_under_way: bool) {
        self.act(Do::Show(Input::Agrees {
            room,
            seq,
            is_under_way,
        }));
    }

    /// The person has read that this command may have run.
    pub fn told(&mut self, id: CommandId, now: Now) {
        self.tell_changes(Event::Told(TapNumber(id)), None, now);
    }

    /// The storage has written the line of a tap, or couldn't.
    pub fn line_started(&mut self, id: CommandId, started: Result<Start, Error>, now: Now) {
        let event = match started {
            Ok(Start::First) => {
                if let Some(tap) = self.taps.open.get_mut(&id) {
                    tap.has_line = true;
                }
                Event::LineStored(TapNumber(id))
            }
            Err(Error::Full) => Event::LineNotStored(TapNumber(id), StorageTrouble::Full),
            // With a line from before, the same command may have gone out already. It never goes a second time.
            Ok(Start::Again(_)) | Err(_) => {
                Event::LineNotStored(TapNumber(id), StorageTrouble::Other)
            }
        };
        self.tell_changes(event, None, now);
    }

    /// Gives an event to `phone_changes` and does what it says. `answer` is the one that the event has brought.
    pub(super) fn tell_changes(&mut self, event: Event, answer: Option<Answer>, now: Now) {
        let actions = self
            .taps
            .changes
            .handle(event, of_changes(now, self.taps.lasting_offset));
        self.carry_out(actions, answer.as_ref(), now);
    }

    /// The same with the answer to a look. That one says how the thing stands, and isn't what the computer has said to the tap.
    pub(super) fn tell_changes_of_a_look(
        &mut self,
        event: Event,
        answer: Option<Answer>,
        now: Now,
    ) {
        self.taps.is_a_look = true;
        self.tell_changes(event, answer, now);
        self.taps.is_a_look = false;
    }

    pub(super) fn carry_out(&mut self, actions: Vec<Action>, answer: Option<&Answer>, now: Now) {
        for action in actions {
            match action {
                Action::StoreLine { id, kind, computer } => {
                    let run = self.is_kept_with_its_line(id.0, computer.0);
                    let computer = self.key_of(computer.0);
                    self.act(Do::Job(Job::StartCommand {
                        id: id.0,
                        kind: kind.word(),
                        computer,
                        at: now.real,
                        run,
                    }));
                }
                Action::EndLine(id, end) => self.ends_line(id.0, &replies::end_of(end), now),
                Action::Reply(reply) => {
                    let is_kept = matches!(reply.end, phone_changes::End::Done(_));
                    let is_a_hire = self.hires.has_ended(reply.id.0, is_kept);
                    if !is_a_hire && !self.yes_was_handed(reply.id.0, &reply.end, now) {
                        self.replied(reply.id.0, reply.end, answer, now);
                    }
                }
                Action::Send {
                    change,
                    command,
                    computer,
                    order,
                    call,
                    time,
                } => {
                    let call = Call {
                        service: call.service,
                        operation: call.operation,
                        params: call.params,
                    };
                    let command = command.map(|id| id.0);
                    self.sends(change, command, computer.0, order, call, time, now);
                }
                Action::Look {
                    look,
                    computer,
                    call,
                    time,
                } => {
                    let call = Call {
                        service: call.service,
                        operation: call.operation,
                        params: call.params,
                    };
                    if let Some(computer) = self.key_of(computer.0) {
                        self.look_for_a_tap(look, computer, call, time);
                    }
                }
                Action::ForgetLook(look) => self.forget_look_of_a_tap(look),
                Action::WhereIs(id) => self.asks_where(id.0, now),
                Action::Progress(id, progress) => self.has_progress(id.0, progress, now),
                Action::Goes { id, computer } => {
                    if let Some(tap) = self.taps.open.get_mut(&id.0) {
                        tap.computer = computer.0;
                    }
                }
                Action::Bring {
                    id,
                    computer,
                    photos,
                } => self.brings_photos(id.0, computer.0, &photos, now),
                Action::Untold(untold) => self.has_untold(&untold),
                Action::YourTurn(ticket) => self.ticket_is_granted(ticket, now),
                Action::DidNotGo(ticket) => self.ticket_did_not_go(ticket, now),
                Action::StoreOwed(computer, line) => self.owes(computer.0, line, now),
                Action::DeleteOwed {
                    computer,
                    key,
                    gone,
                } => self.owes_no_more(computer.0, key, gone, answer, now),
                Action::KeysHeard(computer, heard) => {
                    self.act(Do::KeysHeard(computer.0, heard));
                }
                Action::HereHeard(computer, heard) => {
                    self.act(Do::HereHeard(computer.0, heard));
                }
                Action::StoreVault(command, line) => self.keeps_a_yes(command, line, now),
                Action::DeleteVault(card) => self.forgets_a_yes(card, now),
                Action::Vault(card, state) => self.yes_stands(card, state, now),
                Action::StoreRecords(line) => self.keeps_records(line, now),
                Action::DeleteRecords(computer, key) => self.forgets_records(computer, key),
                Action::Records {
                    computer,
                    about,
                    state,
                } => self.records_stand(computer, about, state),
                Action::StoreHire {
                    id,
                    line,
                    instead_of,
                } => self.keeps_a_hire(Some(id.0), line, instead_of, now),
                Action::KeepHire(line) => self.keeps_a_hire(None, line, None, now),
                Action::DeleteHire(key) => self.forgets_a_hire(key),
                Action::Hire {
                    key,
                    computer,
                    facts,
                    now,
                } => {
                    if let Some(computer) = self.key_of(computer.0) {
                        self.hires.stands(&key, computer, facts, now);
                    }
                }
                Action::Register(computer) => self.registers_at_the_vault_of(computer.0, now),
            }
        }
    }

    #[allow(clippy::too_many_arguments, reason = "they are those of one action")]
    fn sends(
        &mut self,
        change: ChangeId,
        command: Option<CommandId>,
        computer: Number,
        sequence: phone_changes::Order,
        call: Call,
        time: Millis,
        now: Now,
    ) {
        let approval = command
            .and_then(|id| self.taps.open.get(&id))
            .and_then(|tap| match &tap.owner {
                Owner::Approval(number) => Some(*number),
                _ => None,
            });
        let approval_changed = approval.is_some_and(|number| !self.answer_can_leave(number, now));
        let tap = command.and_then(|id| self.taps.open.get_mut(&id));
        let is_void = tap.map_or(approval_changed, |tap| {
            tap.is_void |= approval_changed;
            tap.sent_at = now.steady;
            tap.is_out = !tap.is_void;
            tap.has_been_out |= tap.is_out;
            tap.is_void
        });
        let key = self.key_of(computer).filter(|_| !is_void);
        let to = computer;
        let Some(computer) = key else {
            let did_not_run = Outcome::DidNotRun(WhyNot::NotReady);
            return self.tell_changes(Event::Ended(change, did_not_run), None, now);
        };
        let number = self.next_change();
        let is_signed = command.is_none()
            && matches!(call.operation, "consent.answer" | "fleet.record_publish");
        let out = match is_signed {
            true => Out::Signed(change),
            false if command.is_none() && call.operation == PRESENCE_REPORT => Out::Here(change),
            false => Out::Tap(change, command),
        };
        self.taps.out.insert(number, out);
        if call.service == CINGULATE {
            self.is_asked_for_the_time(number, to, now);
        }
        self.act(Do::Order(Order::Change {
            report_handoff: false,
            session: None,
            change: number,
            computer,
            sequence,
            call,
            piece: None,
            time,
        }));
    }

    /// The feature tap that can still stop this change, if it is a call of the feature's own.
    pub fn feature_call_of(&self, change: ChangeNumber) -> Option<u64> {
        let Out::Tap(_, Some(command)) = self.taps.out.get(&change)? else {
            return None;
        };
        match self.taps.open.get(command)?.owner {
            Owner::Feature {
                number,
                recheck: true,
            } => Some(number),
            _ => None,
        }
    }

    pub fn change_of_feature_tap(&self, number: u64) -> Option<ChangeNumber> {
        self.taps
            .out
            .keys()
            .copied()
            .find(|change| self.feature_call_of(*change) == Some(number))
    }

    pub fn withdraw_waiting_feature_tap(&mut self, number: u64, now: Now) {
        self.takes_back(
            &Owner::Feature {
                number,
                recheck: true,
            },
            now,
        );
    }

    /// Ends a feature's held call without asking the driver to run it.
    pub fn reject_feature_call(&mut self, number: ChangeNumber, now: Now) {
        let Some(Out::Tap(change, command)) = self.taps.out.remove(&number) else {
            return;
        };
        self.change_says_the_time(number, None, now);
        if let Some(tap) = command.and_then(|id| self.taps.open.get_mut(&id)) {
            tap.is_out = false;
        }
        let end = Outcome::DidNotRun(WhyNot::NotDispatched);
        self.tell_changes(Event::Ended(change, end), None, now);
    }

    pub(crate) fn next_change(&mut self) -> ChangeNumber {
        self.taps.last += 1;
        ChangeNumber(self.taps.last)
    }

    /// Gives a message, a post, a set of notes or a call about a file to the driver.
    pub(super) fn sends_a_ticket(
        &mut self,
        ticket: phone_changes::Ticket,
        computer: ComputerKey,
        sequence: phone_changes::Order,
        call: Call,
        piece: Option<FilePiece>,
        time: Millis,
    ) {
        let number = self.next_change();
        self.taps.out.insert(number, Out::Ticket(ticket));
        self.act(Do::Order(Order::Change {
            report_handoff: false,
            session: None,
            change: number,
            computer,
            sequence,
            call,
            piece,
            time,
        }));
    }

    /// The open chat changes something on its computer.
    pub fn chat_changes(&mut self, change: ChatChange) {
        let ChatChange {
            number,
            computer,
            call,
            time,
        } = change;
        let change = self.next_change();
        self.taps.out.insert(change, Out::Chat(number));
        self.act(Do::Order(Order::Change {
            report_handoff: false,
            session: None,
            change,
            computer,
            sequence: phone_changes::Order::Now,
            call,
            piece: None,
            time,
        }));
    }

    /// The driver has read the bytes of this change, and they leave now.
    pub fn change_leaves(&mut self, change: ChangeNumber, now: Now) {
        if let Some(Out::Ticket(ticket)) = self.taps.out.get(&change) {
            self.piece_leaves(*ticket, now);
        }
        if let Some(Out::Voice(call)) = self.taps.out.get(&change) {
            self.act(Do::TellVoice(VoiceNews::Leaves(*call)));
        }
    }

    /// A change at the driver has ended.
    pub fn change_ended(&mut self, change: ChangeNumber, end: ChangeEnd, now: Now) {
        self.change_says_the_time(change, Some(&end), now);
        // Each has one end. Another one for the same finds nothing.
        match self.taps.out.remove(&change) {
            None => {}
            Some(Out::Ticket(ticket)) => self.ticket_ended(ticket, end, now),
            Some(Out::Wake(fonso)) => self.wake_ended(fonso, change, end),
            Some(Out::WentBackSeen(seen)) => self.act(Do::WentBackSeen(
                seen,
                matches!(end, ChangeEnd::Ran(Answer::Body(_))),
            )),
            Some(Out::Voice(call)) => self.act(Do::TellVoice(VoiceNews::Ended(call, end))),
            Some(Out::Chat(number)) => self.act(Do::TellTheChat(end_of_change(number, end))),
            Some(Out::Signed(change)) => {
                let end = match end {
                    // While a computer starts or is updated, its approvals can be missing for a moment. For a tap that's a
                    // refusal, because a person waits for it. This has to be said again: the person has signed it, and after a
                    // vault has allowed something, its Fonso would wait in vain.
                    ChangeEnd::DidNotRun(NotRun::NotOffered) => end,
                    end => refusal_of_the_driver(end, true),
                };
                let answer = answer_in(&end);
                self.tell_changes(Event::Ended(change, outcome_of(end)), answer, now);
            }
            // For a person's tap "not offered" is a refusal. Here the service may only be starting anew, and the next word can go well.
            Some(Out::Here(change)) => {
                let answer = answer_in(&end);
                self.tell_changes(Event::Ended(change, outcome_of(end)), answer, now);
            }
            Some(Out::Tap(change, command)) => {
                let tap = command.and_then(|id| self.taps.open.get_mut(&id));
                let is_approval = tap.as_ref().is_some_and(|tap| {
                    // Nothing else has to be known of it here.
                    matches!(tap.owner, Owner::Approval(_))
                });
                if let Some(tap) = tap {
                    tap.is_out = false;
                }
                let end = refusal_of_the_driver(end, is_approval);
                let answer = answer_in(&end);
                let event = Event::Ended(change, outcome_of(end));
                self.tell_changes(event, answer, now);
            }
        }
    }

    /// A tap has its reply.
    fn replied(
        &mut self,
        id: CommandId,
        end: phone_changes::End,
        answer: Option<&Answer>,
        now: Now,
    ) {
        let Some(tap) = self.taps.open.remove(&id) else {
            return;
        };
        self.needs_no_photos(id, now);
        if tap.has_line {
            self.ends_line(id, &replies::end_of(end.clone()), now);
        }
        let is_done = matches!(end, phone_changes::End::Done(_));
        if is_done
            && let Some((key, version)) = tap.settles
            && let Some(computer) = self.key_of(tap.computer)
        {
            self.was_settled(key, computer, version, now);
        }
        if let Some(its) = tap.agrees.filter(|_| !is_done) {
            self.agrees(its, false);
        }
        match tap.owner {
            Owner::App => self.act(Do::Reply(id, replies::end_of(end))),
            Owner::Question(question, number) => {
                let is_updating = self.updating.contains(&tap.computer);
                self.question_tap_ended(&question, number, end, answer, is_updating, now);
            }
            Owner::Approval(number) => {
                if is_done && let Some(computer) = self.key_of(tap.computer) {
                    self.act(Do::PermissionsMayDiffer(computer));
                }
                self.approval_was_answered(number, end, answer, tap.sent_at, now);
            }
            Owner::Revoke(call, computer) => self.revoke_ended(call, computer, &end, answer),
            Owner::Run => self.run_ended(id, end, answer),
            Owner::Feature { number, .. } => {
                let answer = answer.filter(|_| !self.taps.is_a_look);
                self.feature_tap_ended(number, &end, answer);
            }
        }
    }

    fn ends_line(&mut self, id: CommandId, end: &End, now: Now) {
        self.act(Do::Job(Job::EndCommand(id, replies::write(end), now.real)));
        self.tidies_soon(now);
    }

    /// Nothing of these answers may leave any more, unless it's out already. Gives those that surely won't.
    pub(super) fn voids(
        &mut self,
        answers: &[phone_approval::AnswerId],
    ) -> Vec<phone_approval::AnswerId> {
        let mut stopped = Vec::new();
        for tap in self.taps.open.values_mut() {
            if let Owner::Approval(number) = tap.owner
                && answers.contains(&number)
            {
                tap.is_void = true;
                if !tap.is_out {
                    stopped.push(number);
                }
            }
        }
        stopped
    }

    fn has_untold(&mut self, untold: &[Untold]) {
        let computers: Named = self.computers.iter().cloned().collect();
        // What became of a run stands in its chat.
        let untold = untold.iter().filter(|it| it.kind != Kind::RunCommand);
        self.app.untold = untold
            .map(|it| crate::pages::MayHaveRun {
                id: it.id.0,
                kind: it.kind,
                computer: it.computer.and_then(|it| computers.get(&it.0)).cloned(),
            })
            .collect();
        self.app.has_news = true;
    }

    /// The approval that is open has a last word about what may have run before the start.
    pub(super) fn told_by_the_card(&mut self, mark: u32, computer: &ComputerKey, now: Now) {
        let is_it = |it: &&crate::pages::MayHaveRun| {
            it.kind == Kind::Approve
                && it.computer.as_ref() == Some(computer)
                && super::approvals::mark_in(it.id) == mark
        };
        let told: Vec<CommandId> = (self.app.untold.iter().filter(is_it))
            .map(|it| it.id)
            .collect();
        for id in told {
            self.told(id, now);
        }
    }
}
