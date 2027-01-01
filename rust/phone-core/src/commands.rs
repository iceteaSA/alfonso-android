//! What the work loop does with each command.

use phone_changes::{Kind as TapKind, Tap, Whom};
use phone_store::{Draft, Error, Field, SentFile};
use phone_views::{DockCommand, FonsoId, NeedsKey, OnRoom, ViewId};

use crate::app::{Closed, Stage, stage_of};
use crate::clock::Time;
use crate::demo::{NOT_IN_THE_DEMO, is_about_the_account};
use crate::doing::files::{clean_name, is_a_name, line_of, visible_name};
use crate::doing::photos::{OnPhoto, PhotoIs, photo_of};
use crate::doing::{Doing, SignFor};
use crate::features::signed;
use crate::fields::{FieldInRoom, StandsThere};
use crate::joining::{AskedFor, OnJoining, OnLeaving, step_of};
use crate::kotlin::{
    Answer, Command, CommandId, End, FileField, Kind, Layout, Note, QuestionNumber, Refused, Reply,
    View,
};
use crate::meeting::TappedRow;
use crate::pages::{OnAccount, OnMessage, OpenPage, PageInput, Post};
use crate::permissions::PermissionsForm;
use crate::storing::{Job, Wish};
use crate::voicing::OnVoice;
use crate::work::{Step, Work};

impl Work {
    /// Does what the app has asked for at the moment `given`.
    pub(crate) fn command(&mut self, command: Command, given: Time, now: Time) {
        let id = command.id;
        if let Kind::Layout(layout) = command.kind {
            return self.changes_layout(layout, now);
        }
        if let Kind::PhoneSpeech(speech) = command.kind {
            self.phone_speech = speech;
            if let Some(doing) = &mut self.doing {
                doing.changes_phone_speech(speech);
            }
            if let Some(meeting) = &mut self.meeting {
                meeting.permissions_name_the_check_anew();
            }
            return self.reply(id, End::Done);
        }
        if self.layout.is_desk() && matches!(command.kind, Kind::Dock(DockCommand::Passes(_))) {
            return self.reply(id, End::Done);
        }
        if !matches!(command.kind, Kind::Dock(DockCommand::Passes(_))) {
            // It may be about the page that the person sees by now.
            self.shows_the_middle(now);
        }
        if let Kind::SendWhatWaits = command.kind {
            // It finds out by itself whether there's anything to do, and has the same end when nothing can be opened.
            return self.begins_a_job(id, command.again, now);
        }
        if command.again && command.seen_revision.is_some() {
            // Its row may be another one by now. The person decides again.
            return self.reply(id, End::NotSent);
        }
        if self.ending.is_some() && !matches!(command.kind, Kind::KeysAgain) {
            // It's about an account that is over. Kotlin forgets the others itself.
            return self.reply(id, End::NotSent);
        }
        if self.is_a_demo() && is_about_the_account(&command.kind) {
            return self.reply(id, End::Refused(Refused::Code(NOT_IN_THE_DEMO.into())));
        }
        if let Kind::Removing(input) = command.kind {
            // It was a tap on what an earlier core has shown, or on nothing that is there yet. It doesn't wait for either.
            if command.again || !self.entrance.is_there() {
                return self.reply(id, End::NotSent);
            }
            return self.on_removal(id, input, now);
        }
        if let Kind::Adding(input) = command.kind {
            if command.again || !self.entrance.is_there() {
                return self.reply(id, End::NotSent);
            }
            return self.on_adding(id, input, now);
        }
        let is_new = matches!(
            command.kind,
            Kind::Tap(_)
                | Kind::Owe(_)
                | Kind::Post(_)
                | Kind::Send(_)
                | Kind::OnMessage(..)
                | Kind::Draft { .. }
                | Kind::AddFile { .. }
                | Kind::RemoveFile { .. }
                | Kind::Stage { .. }
                | Kind::Share(_)
                | Kind::Voice(OnVoice::Begin { .. } | OnVoice::Use(_))
        );
        if is_new && self.is_leaving() {
            // The person has read what would be lost, and this isn't in it.
            return self.reply(id, End::Refused(Refused::NotNow));
        }
        let needs_the_store = matches!(
            command.kind,
            Kind::Dock(_)
                | Kind::BellOrder(_)
                | Kind::AlertsOf(_)
                | Kind::Clear(_)
                | Kind::Draft { .. }
                | Kind::AddFile { .. }
                | Kind::RemoveFile { .. }
                | Kind::ReadDraft(_)
                | Kind::Stage { .. }
                | Kind::Unstage { .. }
                | Kind::ReadStaged { .. }
                | Kind::Share(_)
                | Kind::Voice(_)
                | Kind::Call(..)
                | Kind::ForgetLost
                | Kind::Open(_)
                | Kind::OnDetails(..)
                | Kind::OnRoom(..)
                | Kind::Tap(_)
                | Kind::Owe(_)
                | Kind::Told(_)
                | Kind::Post(_)
                | Kind::Send(_)
                | Kind::OnMessage(..)
                | Kind::Unpair(_)
                | Kind::Feature(_)
        );
        let needs_the_account = matches!(
            command.kind,
            Kind::Joining(_) | Kind::Leave(_) | Kind::RemovePhone(_)
        );
        let is_early = needs_the_store && self.meeting.is_none()
            || needs_the_account && !self.entrance.is_there();
        if is_early {
            match self.page.change().stage {
                Stage::CantOpen { why, .. } if !has_to_survive(&command) => self.refuse(id, why),
                _ => self.waiting.push((command, given)),
            }
            return;
        }
        match command.kind {
            // Nothing is opened by it, and what is open stays.
            Kind::Show(View::Chat) if self.view == View::Chat => {}
            Kind::Show(View::Permissions) => {
                let page = OpenPage::Permissions(PermissionsForm::Holders);
                if let Err(why) = self.opens(page, now) {
                    return self.reply(id, End::Refused(why));
                }
            }
            Kind::Show(view) => {
                self.leaves_the_page_for(&view, now);
                self.looks_at(view, now);
            }
            Kind::Open(page) => {
                let end = match self.opens(page, now) {
                    Ok(()) => End::Done,
                    Err(why) => End::Refused(why),
                };
                return self.reply(id, end);
            }
            // The page is the answer. What an earlier core hasn't read hasn't happened.
            Kind::OnPage(page, PageInput::Card(input)) => {
                if !command.again {
                    self.on_card(page, input, now);
                }
                return;
            }
            Kind::OnPage(page, PageInput::Chat(input)) => {
                if !command.again {
                    self.on_chat(page, input, now);
                }
                return;
            }
            Kind::OnPage(page, PageInput::Commands(input)) => {
                if !command.again {
                    self.on_commands(page, input, id, now);
                }
                return;
            }
            Kind::OnPage(page, PageInput::Step(input)) => {
                if !command.again {
                    self.on_step(page, input, now);
                }
                return;
            }
            Kind::OnPage(page, PageInput::Search(input)) => {
                if !command.again {
                    self.on_search(page, input, now);
                }
                return;
            }
            Kind::OnPage(page, PageInput::Document(input)) => {
                if !command.again {
                    self.on_document(page, input, now);
                }
                return;
            }
            Kind::OnPage(page, PageInput::Permissions(input)) => {
                if let Some(meeting) = &mut self.meeting
                    && !command.again
                {
                    meeting.on_permissions(page, input, now.now());
                }
                return;
            }
            Kind::OnPage(page, input) => {
                if let Some(doing) = &mut self.doing
                    && !command.again
                {
                    if let PageInput::Question(action) = &input
                        && let Some(voice) = &self.voicing
                        && doing.waits_for_dictation(action, voice)
                    {
                        return;
                    }
                    doing.on_page(page, input, now.now());
                }
                return;
            }
            Kind::OnDetails(fonso, what) => {
                if let Some(meeting) = &mut self.meeting {
                    meeting.on_details(&fonso, what, now.now());
                }
            }
            // Only the documents have something to do with it.
            Kind::OnRoom(room, OnRoom::Near { on_screen, beside }) => {
                self.posts_are_near(&room, on_screen, beside);
            }
            Kind::OnRoom(room, what) => {
                if let Some(meeting) = &mut self.meeting {
                    meeting.on_room(&room, what, now.now());
                }
            }
            Kind::Tap(ref tap) if !comes_from_a_command(tap.kind()) => return self.malformed(id),
            Kind::Tap(tap) => {
                let Some((computer, doing)) = command.computer.zip(self.doing.as_mut()) else {
                    return self.malformed(id);
                };
                let is_changed = command.seen_revision.is_some_and(|revision| {
                    let row = row_of(&tap);
                    let meeting = self.meeting.as_ref();
                    !row.zip(meeting)
                        .is_none_or(|(row, meeting)| meeting.is_current(&row, revision))
                });
                if is_changed {
                    return self.reply(id, End::Refused(Refused::Changed));
                }
                let fonso = (self.meeting.as_ref()).and_then(|meeting| meeting.fonso_of(&tap));
                return doing.tap(id, &computer, (tap, fonso), command.again, now.now());
            }
            Kind::Owe(owed) => {
                let Some((computer, doing)) = command.computer.zip(self.doing.as_mut()) else {
                    return self.malformed(id);
                };
                return doing.owes_for(id, &computer, owed, now.now());
            }
            // A tap on an alert is as good in the next core. The others were made on what an earlier one has shown.
            Kind::Account(input)
                if command.again
                    && !matches!(
                        input,
                        OnAccount::AlertTapped
                            | OnAccount::SetupAlertTapped
                            | OnAccount::AdditionTapped
                            | OnAccount::SetupReturned { .. }
                    ) => {}
            Kind::Account(input) => self.on_account(input, now),
            Kind::Told(told) => {
                if let Some(doing) = &mut self.doing {
                    doing.told(told, now.now());
                }
            }
            Kind::Post(post) => {
                let Some((computer, doing)) = command.computer.zip(self.doing.as_mut()) else {
                    return self.malformed(id);
                };
                // The switch is for the words that stood in the field when it was shown, and the computer decides by those that it gets.
                // A core that has just started hasn't read the room yet and knows none of its names. For a post that comes again after the
                // end of an earlier core it's enough then that there's an `@`: the switch was only there for somebody who was addressed.
                let (room, text) = (&post.room, &post.text);
                let may_be_urgent = (command.again && text.contains('@'))
                    || (self.meeting.as_ref())
                        .is_some_and(|meeting| FieldInRoom::of(meeting, room, text).may_be_urgent);
                let post = Post {
                    urgent: post.urgent && may_be_urgent,
                    answers: post.answers.filter(|seq| *seq > 0),
                    ..post
                };
                return doing.posts(id, &computer, post, now.now());
            }
            Kind::Send(message) => {
                let Some((meeting, doing)) = self.meeting.as_ref().zip(self.doing.as_mut()) else {
                    return self.malformed(id);
                };
                let chat = meeting.chat_of(&message.fonso);
                return doing.writes_to_a_fonso(id, message, chat, command.again, now.now());
            }
            Kind::OnMessage(post, what) => {
                if what == OnMessage::SendAgain {
                    self.look_at_chats(now);
                }
                let chatting = self.chats.chatting.as_ref();
                let elsewhere = chatting
                    .and_then(|chats| chats.refused_elsewhere(&post, what == OnMessage::SendAgain));
                let Some(doing) = &mut self.doing else {
                    return self.malformed(id);
                };
                if let Some(elsewhere) = elsewhere {
                    if what == OnMessage::SendAgain
                        && let Some(meeting) = &self.meeting
                    {
                        // The outbox may not know the Fonso yet if only another device has written to it.
                        doing.fonso_is_at(meeting.chat_of(&elsewhere.fonso), now.now());
                    }
                    return doing.on_message_of_another_device(id, elsewhere, what, now.now());
                }
                if what == OnMessage::SendAgain
                    && chatting.is_some_and(|chat| chat.is_listed_refusal(&post))
                {
                    return self.reply(id, End::Refused(Refused::NotNow));
                }
                return doing.on_message(id, post, what, now.now());
            }
            // The finger that an earlier core has seen has left the dock long ago, and nobody would say so.
            Kind::Dock(DockCommand::Touched(_)) if command.again => {}
            Kind::Dock(DockCommand::Passes(fonso)) => {
                // What waits of the page before isn't fetched any more, although the new one isn't made yet.
                let view = View::Fonso(fonso.clone());
                self.shared.show(view.clone(), None, &[]);
                let others_went_by = match &self.in_the_middle {
                    Some((before, others)) => *others || *before != fonso,
                    None => self.view != view,
                };
                self.in_the_middle = Some((fonso, others_went_by));
            }
            Kind::Dock(DockCommand::Chosen(fonso)) => {
                if self.layout.is_desk() {
                    self.chooses_from_the_rail(fonso, now);
                } else if let Some(meeting) = &mut self.meeting {
                    meeting.choose(fonso, now.now());
                }
                self.check_call_selection(now);
            }
            Kind::Dock(dock) => self.input(phone_views::Input::Dock(dock), now),
            Kind::Clear(rows) => return self.clears_the_storage(id, &rows, now),
            Kind::OnRecord(page, what) => return self.on_record(id, page, what, now),
            Kind::BellOrder(order) => {
                return self.job(Job::ForCommand(id, Wish::BellOrder(order)));
            }
            Kind::CheckComputer => {
                let Some(computer) = command.computer else {
                    return self.malformed(id);
                };
                if let Some(meeting) = &mut self.meeting {
                    meeting.check_computer(&computer);
                }
            }
            Kind::AlertsOf(on) => {
                let Some(computer) = command.computer else {
                    return self.malformed(id);
                };
                let mut paired = self.membership.computers.iter();
                if !paired.any(|its| its.key == computer) {
                    return self.reply(id, End::Refused(Refused::NotPaired));
                }
                return self.job(Job::ForCommand(id, Wish::AlertsOf(computer, on)));
            }
            Kind::Draft {
                field,
                text,
                edition,
                cursor,
                answers,
                urgent,
            } => {
                let Some(computer) = command.computer else {
                    return self.malformed(id);
                };
                let is_in_a_room = matches!(field, Field::Room(_));
                let draft = Draft {
                    text,
                    at: now.real,
                    edition,
                    cursor,
                    answers: answers.filter(|seq| is_in_a_room && *seq > 0),
                    urgent: urgent && is_in_a_room,
                    ..Draft::default()
                };
                return self.job(Job::ForCommand(id, Wish::Draft(field, computer, draft)));
            }
            Kind::AddFile {
                field: FileField::Question(question, of),
                mut file,
            } => {
                let is_good = is_a_name(&file.stored_as) && is_a_digest(&file.sha256);
                if !is_good || self.doing.is_none() {
                    return self.malformed(id);
                }
                clean_name(&mut file);
                let line = line_of(&file);
                let what = PhotoIs::Added(photo_of(file));
                let does = OnPhoto {
                    id,
                    question,
                    of,
                    what,
                };
                return self.job(Job::LookAtPhoto(does, line));
            }
            Kind::AddFile {
                field: FileField::Draft(field),
                mut file,
            } => {
                let is_good = is_a_name(&file.stored_as) && is_a_digest(&file.sha256);
                let is_for_a_fonso = matches!(field, Field::Fonso(_));
                let (Some(computer), Some(doing)) = (command.computer, &mut self.doing) else {
                    return self.malformed(id);
                };
                // A room takes no files.
                if !is_good || !is_for_a_fonso {
                    return self.malformed(id);
                }
                clean_name(&mut file);
                doing.file_was_attached(file.clone());
                let wish = Wish::AddFile(field, computer, line_of(&file), now.real);
                return self.job(Job::ForCommand(id, wish));
            }
            Kind::RemoveFile {
                field: FileField::Question(question, of),
                file,
            } => {
                let Some(doing) = &mut self.doing else {
                    return self.malformed(id);
                };
                let does = OnPhoto {
                    id,
                    question,
                    of,
                    what: PhotoIs::TakenOut(file),
                };
                return doing.on_photo(does, now.now());
            }
            Kind::RemoveFile {
                field: FileField::Draft(field),
                file,
            } => {
                return self.job(Job::ForCommand(id, Wish::RemoveFile(field, file)));
            }
            Kind::Stage { staged, mut file } => {
                let is_good = is_a_name(&file.stored_as) && is_a_digest(&file.sha256);
                let Some(doing) = self.doing.as_mut().filter(|_| is_good) else {
                    return self.malformed(id);
                };
                // One without a name gets it from its place among the others, see `sharing`.
                file.name = visible_name(&file.name);
                doing.file_was_attached(file.clone());
                let wish = Wish::Stage(staged, line_of(&file), now.real);
                return self.job(Job::ForCommand(id, wish));
            }
            Kind::Unstage { staged } => {
                return self.job(Job::ForCommand(id, Wish::Unstage(staged)));
            }
            Kind::ReadStaged { staged } => {
                let Some(doing) = &mut self.doing else {
                    return self.malformed(id);
                };
                return doing.reads_a_share(id, staged);
            }
            Kind::Share(share) => {
                let Some((meeting, doing)) = self.meeting.as_ref().zip(self.doing.as_mut()) else {
                    return self.malformed(id);
                };
                let places = share.to.iter().map(|to| meeting.share_place(to)).collect();
                return doing.shares(id, *share, places, now.now());
            }
            Kind::Voice(input) => return self.on_voice(id, input, command.again, now),
            Kind::Call(call, input) => {
                return self.on_call(id, (call, input), command.again, now);
            }
            Kind::ReadDraft(field) => return self.job(Job::ReadDraft(id, field)),
            Kind::ForgetLost => return self.job(Job::ForCommand(id, Wish::ForgetLost)),
            Kind::Joining(input) => {
                if !self.is_leaving() {
                    let event = input.event(|computer| self.entrance.name_of(computer));
                    match event {
                        // A phone that is in its account has only one sign-in that can bring the browser back.
                        phone_join::Event::Returned(address) if self.entrance.has_joined() => {
                            self.tell_asking(phone_deletion::Event::Returned(address), now);
                        }
                        phone_join::Event::Scanned(ref text) if self.scan_for_adding(text, now) => {
                        }
                        event => self.tell_joining(event, now),
                    }
                }
            }
            Kind::Leave(step) => return self.leaves(id, asks_again(step, command.again), now),
            Kind::RemovePhone(_) if command.again => return self.leaves(id, OnLeaving::Ask, now),
            Kind::RemovePhone(review) => return self.removes_phone(id, review, now),
            Kind::Unpair(OnLeaving::Anyway(_)) => return self.malformed(id),
            Kind::Unpair(step) => {
                let Some(computer) = command.computer else {
                    return self.malformed(id);
                };
                return self.unpairs(id, &computer, asks_again(step, command.again), now);
            }
            Kind::Feature(on) => return self.on_a_feature(id, on, command.again),
            Kind::KeysAgain => {
                // It's the same tap for the store and for the keys: the page says "Try again" for both.
                if let Stage::CantOpen { .. } = self.page.change().stage {
                    self.page.change().stage = match self.meeting {
                        Some(_) => stage_of(&self.membership),
                        None => Stage::Starting,
                    };
                    self.failures = 0;
                    self.try_step();
                }
            }
            Kind::Answer(number, answer) => {
                if !self.hears_an_answer(number, answer, given, now) {
                    return self.reply(id, End::Refused(Refused::TooLate));
                }
            }
            // See above.
            Kind::SendWhatWaits => return,
            Kind::Malformed => return self.malformed(id),
            Kind::Layout(_) => {
                unreachable!("layout is handled before commands that can be refused")
            }
            Kind::PhoneSpeech(_) => {
                unreachable!("phone speech is handled before commands that can be refused")
            }
            Kind::Removing(_) => {
                unreachable!("a removal is handled before commands that can wait")
            }
            Kind::Adding(_) => return self.reply(id, End::Refused(Refused::NotNow)),
            Kind::ReportContent(_) => {
                unreachable!("content reports arrive with their foreground visit")
            }
        }
        self.reply(id, End::Done);
    }

    /// Android has answered a question, or the core itself in a demo. Says whether somebody still waited for it.
    pub(crate) fn hears_an_answer(
        &mut self,
        number: QuestionNumber,
        answer: Answer,
        given: Time,
        now: Time,
    ) -> bool {
        let Some(asked) = self.was_asked(number) else {
            return false;
        };
        let answer = if asked.is_the_persons_word() {
            as_long_as_it_counts(answer, given, now)
        } else {
            answer
        };
        match asked {
            AskedFor::Keys => self.answered(answer, now),
            AskedFor::AlertsKey => self.alerts_key_was_wrapped(answer, now),
            AskedFor::AlertsKeyToOpen => self.alerts_key_was_opened(answer, now),
            AskedFor::Check => self.checked(answer, given, now),
            AskedFor::CheckToRun(press) => self.run_was_checked(press, &answer, now),
            AskedFor::SignIn(number) => self.sign_in_was_answered(number, answer, now),
            AskedFor::SignInToDelete(number) => {
                let event = phone_deletion::Event::Android(number, step_of(answer));
                self.tell_asking(event, now);
            }
            AskedFor::Signature(proof) => self.proof_was_answered(proof, answer),
            AskedFor::NewKey(proof, _) => self.key_was_made(proof, answer),
            AskedFor::Smaller(file) => {
                let made = match answer {
                    Answer::Smaller(made) => made,
                    _ => None,
                };
                self.doing(|doing| doing.is_smaller(file, made, now.now()));
            }
            AskedFor::KeyToDelete(name) => self.key_was_answered(name, &answer),
            AskedFor::LookAtApprovalKey => self.approval_key_was_looked_at(&answer, now),
            AskedFor::ApprovalKey(call) => self.approval_key_was_made(call, &answer, now),
            AskedFor::KeyForCards => self.approval_key_is(&answer, now),
            AskedFor::YesSignature(number) => self.yes_was_signed(number, answer, given, now),
            AskedFor::TapKey => self.second_key_was_made(&answer),
            AskedFor::TapKeyStatement => {
                let signature = match &answer {
                    Answer::Signed(signature) => Some(signature.as_slice()),
                    _ => None,
                };
                self.doing(|doing| doing.second_key_has_signed(signature));
            }
            AskedFor::TapKeyToDelete => self.second_key_was_deleted(&answer),
            AskedFor::SignatureByTap(number) => {
                let end = signed(answer);
                self.doing(|doing| doing.signed_by_tap(number, end, now.now()));
            }
            AskedFor::FeatureSignature(number) => self.feature_was_signed(number, answer, now),
            AskedFor::FeatureTapSignature(number, computer, session) => {
                self.feature_tap_was_signed(number, computer, session, answer);
            }
            AskedFor::FeatureCheck(number) => self.features.checked(number, checked(answer)),
            AskedFor::FeaturePage(number) | AskedFor::ClosingPage(number) => {
                self.feature_page_has_ended(number, answer);
            }
            AskedFor::Approval(call) => self.prompt_was_answered(call, answer, now),
            AskedFor::LeavingSignature(review) => self.leaving_was_signed(review, answer),
            AskedFor::RemovalSignature(of) => self.removal_was_signed(of, answer, now),
            AskedFor::Adding(ticket) => self.adding_was_checked(ticket, answer, now),
        }
        true
    }

    /// The storage has read what stands in a field.
    pub(crate) fn draft_was_read(
        &mut self,
        id: CommandId,
        field: Field,
        read: Result<(Option<Draft>, Vec<SentFile>), Error>,
        now: Time,
    ) {
        let (draft, files) = match read {
            Ok(read) => read,
            Err(error) => {
                self.look_at(&error);
                return self.reply(id, End::Refused(Refused::Storage));
            }
        };
        let Some(doing) = &mut self.doing else {
            return self.reply(id, End::NotSent);
        };
        if let (Field::Fonso(fonso), Some(meeting)) = (&field, &self.meeting) {
            // What its chat takes is known by its address.
            doing.fonso_is_at(meeting.chat_of(fonso), now.now());
        }
        let stands = draft.as_ref().map(StandsThere::of).unwrap_or_default();
        let in_field = doing.in_field(&field, draft, files);
        self.stands_in_a_field(field, stands, now);
        self.reply(id, End::Draft(Box::new(in_field)));
    }

    /// Opens the page of a question, an approval, a card, a document, the notes on one or the permissions, and looks at it.
    pub(crate) fn opens(&mut self, page: OpenPage, now: Time) -> Result<(), Refused> {
        let page = match page {
            OpenPage::Document(document) => return self.opens_a_document(document, now),
            OpenPage::Step(step) => return self.opens_a_step(step, now),
            OpenPage::Search(chat) => return self.opens_the_search(chat, now),
            // They lie over their document.
            OpenPage::Notes(_) => page,
            page => {
                self.closes_the_document(now);
                page
            }
        };
        let from_setup = matches!(page, OpenPage::SetupRequest(_));
        let (view, card, form) = match &page {
            OpenPage::Question { .. } => (View::Question, None, None),
            OpenPage::Approval(_) => (View::Approval, None, None),
            OpenPage::Notes(_) => (View::Notes, None, None),
            OpenPage::Document(_) => (View::Document, None, None),
            OpenPage::Card(id) => (View::Account, Some(id.clone()), None),
            OpenPage::SetupRequest(handle) => (
                View::Account,
                Some(self.setup_card(*handle).ok_or(Refused::Gone)?),
                None,
            ),
            OpenPage::Chat(_) | OpenPage::Transcript(_) => return self.opens_the_chat(page, now),
            OpenPage::Step(_) | OpenPage::Search(_) => return Err(Refused::Malformed),
            OpenPage::Permissions(form) => (View::Permissions, None, Some(form.clone())),
        };
        let mut number = 0;
        if let Some(doing) = &mut self.doing {
            doing.opens(page, now.now())?;
            number = doing.number_for_a_page();
        }
        self.looks_at(view, now);
        if let (Some(form), Some(meeting)) = (form, &mut self.meeting) {
            meeting.opens_permissions(form, number, now.now());
        }
        if let Some(id) = card {
            self.tell_devices(phone_devices::Event::Open(id.clone()), now);
            self.remember_setup_card(&id, from_setup);
        }
        Ok(())
    }

    /// The chat of a Fonso, or the transcript of a work.
    fn opens_the_chat(&mut self, page: OpenPage, now: Time) -> Result<(), Refused> {
        let Some(doing) = &mut self.doing else {
            return Ok(());
        };
        doing.opens(page.clone(), now.now())?;
        let number = doing.number_for_a_page();
        if !self.layout.is_desk() {
            self.looks_at(View::Chat, now);
        }
        for view in [View::Chat, View::Commands, View::Step, View::Search] {
            // It's of the chat that was open before.
            self.shared.forget(&view);
        }
        match page {
            OpenPage::Chat(chat) => self.opens_a_chat(chat, number, now),
            OpenPage::Transcript(work) => self.opens_a_transcript(work, number, now),
            _ => return Err(Refused::Malformed),
        }
        if self.layout.is_desk() {
            // The new opening, not the previous chat, says whose board is beside it.
            self.looks_at(View::Chat, now);
        }
        Ok(())
    }

    /// The person has gone on before the store was open. A page that still waits for it would open afterwards, in the place
    /// of the one that they look at now.
    fn passes_what_waits_to_open(&mut self) {
        let opens = |waiting: &mut (Command, Time)| matches!(waiting.0.kind, Kind::Open(_));
        let passed: Vec<_> = self.waiting.extract_if(.., opens).collect();
        for (command, _) in passed {
            self.reply(command.id, End::Done);
        }
    }

    /// What was open beside the page before is closed, unless the next page needs it.
    fn leaves_the_page_for(&mut self, view: &View, now: Time) {
        if !matches!(view, View::Document | View::Notes | View::Version) {
            self.closes_the_document(now);
        }
        if !matches!(view, View::Question | View::Approval | View::Notes) {
            self.passes_what_waits_to_open();
            if let Some(doing) = &mut self.doing {
                doing.closes(now.now());
            }
        }
        // Another letter in the search is still the same sheet. Everything else ends the one before.
        let is_sheet = |view: &View| matches!(view, View::Share { .. });
        if !(is_sheet(view) && is_sheet(&self.view)) {
            self.doing(Doing::sheet_is_left);
        }
    }

    pub(crate) fn looks_at(&mut self, view: View, now: Time) {
        let beside = self.turns_to(&view, now);
        if let Some(meeting) = &mut self.meeting {
            meeting.look_at(view, beside, now.now());
        }
    }

    fn changes_layout(&mut self, layout: Layout, now: Time) {
        if self.layout.is_desk() == layout.is_desk() {
            self.layout = layout;
            return;
        }
        // A board that came into the middle before the rail appeared is already on the screen.
        self.shows_the_middle(now);
        self.layout = layout;
        let view = self.view.clone();
        let beside = self.board_beside_chat(&view).cloned();
        let closed = self.chat_sees_the_view(&view, now);
        self.shared.show(view, beside.clone(), &closed);
        if let Some(meeting) = &mut self.meeting {
            meeting.changes_layout(layout.is_desk(), beside, now.now());
        }
    }

    fn chooses_from_the_rail(&mut self, fonso: FonsoId, now: Time) {
        if self.meeting.as_ref().and_then(|meeting| meeting.chosen()) == Some(&fonso) {
            return;
        }
        let view = View::Fonso(fonso);
        self.leaves_the_page_for(&view, now);
        self.looks_at(view, now);
    }

    /// Shows the page of the Fonso that has come into the middle of the dock, if there is a new one. Says whether there was.
    pub(crate) fn shows_the_middle(&mut self, now: Time) -> bool {
        let Some((fonso, others_went_by)) = self.in_the_middle.take() else {
            return false;
        };
        let view = View::Fonso(fonso.clone());
        let is_back = others_went_by && self.view == view;
        // From one Fonso to the next there is nothing to close.
        if !matches!(self.view, View::Home | View::Fonso(_)) {
            self.leaves_the_page_for(&view, now);
        }
        let _ = self.turns_to(&view, now);
        if let Some(meeting) = &mut self.meeting {
            meeting.pass(fonso.clone(), now.now());
            if is_back {
                // The screen has shown somebody else meanwhile, and what waited of this page is gone.
                meeting.start_over(ViewId::Fonso(fonso));
            }
        }
        true
    }

    /// Everybody but the pages of the lists hears which page is shown.
    fn turns_to(&mut self, view: &View, now: Time) -> Option<FonsoId> {
        self.view = view.clone();
        let is_desk = self.layout.is_desk();
        let beside = if is_desk {
            let beside = self.board_beside_chat(view).cloned();
            let closed = self.chat_sees_the_view(view, now);
            // The new board and what has left its place are one change as far as the app can tell.
            self.shared.show(view.clone(), beside.clone(), &closed);
            beside
        } else {
            self.shared.show(view.clone(), None, &[]);
            None
        };
        self.devices_see_the_view(view, now);
        self.record_sees_the_view(view);
        self.storage_sees_the_view(view, now);
        if !is_desk {
            for closed in self.chat_sees_the_view(view, now) {
                self.shared.forget(&closed);
            }
        }
        beside
    }

    fn chat_sees_the_view(&mut self, view: &View, now: Time) -> Vec<View> {
        self.chats
            .chatting
            .as_mut()
            .map(|chatting| chatting.shows(view, self.layout, now))
            .unwrap_or_default()
    }

    /// Android has answered the open question about the keys.
    fn answered(&mut self, answer: Answer, now: Time) {
        match (&self.step, answer) {
            (Step::Unwrap(_), Answer::Key(key)) => self.job(Job::Unlock(key)),
            (Step::Unwrap(_), Answer::Gone) => self.job(Job::KeyIsGone),
            (Step::NewKey, Answer::Key(wrapped)) => {
                self.job(Job::KeepKey(wrapped));
            }
            _ => self.failed(Closed::Keys, now),
        }
    }

    /// Android has checked the person.
    fn checked(&mut self, answer: Answer, given: Time, now: Time) {
        let checked = checked(answer);
        if let Some(doing) = &mut self.doing {
            doing.checked(checked, given.now().steady, now.now());
        }
    }

    /// Android's prompt for the yes to a card, or on the page of the permissions, has ended.
    fn yes_was_signed(&mut self, number: SignFor, answer: Answer, given: Time, now: Time) {
        let end = signed(answer);
        if let Some(doing) = &mut self.doing {
            doing.signed(number, end, given.now().steady, now.now());
        }
    }

    fn malformed(&mut self, id: CommandId) {
        self.note(Note::Malformed(id));
        self.reply(id, End::Refused(Refused::Malformed));
    }

    /// The store isn't there, and nobody knows for how long.
    fn refuse(&mut self, id: CommandId, why: Closed) {
        let refused = match why {
            Closed::Full => Refused::StorageFull,
            _ => Refused::Storage,
        };
        self.reply(id, End::Refused(refused));
    }

    pub(crate) fn refuse_waiting(&mut self, why: Closed) {
        let refused: Vec<_> = (self.waiting)
            .extract_if(.., |(command, _)| !has_to_survive(command))
            .collect();
        for (command, _) in refused {
            self.refuse(command.id, why);
        }
    }

    pub(crate) fn reply(&self, id: CommandId, end: End) {
        self.shared.reply(Reply { id, end });
    }
}

/// What the person has just agreed to, by a check or with a signature, counts for a few seconds. When Android stops the app right after the
/// prompt, the answer only arrives when the app runs again, and by then somebody else can have the phone. So it's as if the prompt had been
/// closed.
fn as_long_as_it_counts(answer: Answer, given: Time, now: Time) -> Answer {
    let (given, now) = (given.now().steady, now.now().steady);
    let counts = given <= now && now < given.saturating_add(phone_approval::CHECK_COUNTS_FOR);
    match answer {
        Answer::Signed(_) if !counts => Answer::Cancelled,
        Answer::Checked(phone_approval::Checked::Verified) if !counts => {
            Answer::Checked(phone_approval::Checked::Cancelled)
        }
        answer => answer,
    }
}

/// Whether it's a SHA-256 as the services take it: 64 small hex digits.
fn is_a_digest(text: &str) -> bool {
    let is_digit = |byte: u8| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
    text.len() == 64 && text.bytes().all(is_digit)
}

/// The return from the browser is the only thing that nobody can do again. It waits until everything can be opened.
fn has_to_survive(command: &Command) -> bool {
    matches!(command.kind, Kind::Joining(OnJoining::Returned(_)))
}

/// A yes was one to what an earlier core has shown. That one has ended, and perhaps something else is true now.
fn asks_again(step: OnLeaving, again: bool) -> OnLeaving {
    match step {
        OnLeaving::Yes | OnLeaving::Anyway(_) if again => OnLeaving::Ask,
        step => step,
    }
}

/// Whether a tap of this kind may come as a command. Those that end a question or allow something come from their pages
/// alone, because only those ask for the second tap and for the person. The same goes for a plan and a move to another harness:
/// only their page knows which plan and which notice were on the screen. And only the card of a command knows which preview was there.
fn comes_from_a_command(kind: TapKind) -> bool {
    match kind {
        TapKind::Answer
        | TapKind::Clarify
        | TapKind::Dismiss
        | TapKind::OpenAgain
        | TapKind::ParkClosed
        | TapKind::Approve
        | TapKind::Revoke
        | TapKind::PublishPermission
        | TapKind::UseSavedReset
        | TapKind::ApplyPlan
        | TapKind::StartMove
        | TapKind::StopMove
        | TapKind::RunCommand
        | TapKind::OfAFeature => false,
        TapKind::KeepForLater
        | TapKind::Stop
        | TapKind::SetDnd
        | TapKind::ClearDnd
        | TapKind::CreateRoom
        | TapKind::Invite
        | TapKind::Remove
        | TapKind::Leave
        | TapKind::EndRoom
        | TapKind::AgreeToPost
        | TapKind::Unmute => true,
    }
}

/// The row that a tap is about, if it's one of a page whose rows can be compared.
fn row_of(tap: &Tap) -> Option<TappedRow> {
    match tap {
        Tap::KeepForLater(tap) => {
            let question = NeedsKey::Question(tap.question.as_str().into());
            Some(TappedRow::Need(question))
        }
        Tap::SetDnd(phone_changes::SetDnd { whom, .. })
        | Tap::ClearDnd(phone_changes::ClearDnd { whom }) => match whom {
            Whom::Fonso(fonso) | Whom::Asleep(fonso) => {
                Some(TappedRow::Fonso(fonso.as_str().into()))
            }
            Whom::All => None,
        },
        _ => None,
    }
}

/// What Android has said to a check. Only its own word for it counts as a yes, and every other answer as a no.
fn checked(answer: Answer) -> phone_approval::Checked {
    match answer {
        Answer::Checked(checked) => checked,
        _ => phone_approval::Checked::Cancelled,
    }
}
