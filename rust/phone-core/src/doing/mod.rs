//! What the person does: the open question or approval, the taps, the posts, and small things that are only owed.
//!
//! It's the second half of the work loop, beside [`Meeting`](crate::meeting::Meeting), which joins what is read. Neither
//! looks into the other. What `Doing` has to know of the computers comes as [`Fact`]s and as [`Seen`], and what it wants
//! done goes out as a list of [`Do`].
//!
//! # Who tells whom what
//!
//! Five crates decide here, and none knows another one. **Everything that changes something on a computer goes through
//! `phone_changes`,** because there is one queue for each computer.
//!
//! | From | To | Rule | In |
//! |---|---|---|---|
//! | the lists, and what a computer says about places, models and purposes | `phone_question` | only for the open page of a proposal to hire or to retire a Fonso, and only what stands on it | [`naming`] |
//! | an input on a page | `phone_question`, `phone_approval` | only with the number of this opening | [`pages`] |
//! | a question's `Keep`, `Forget` | the storage | what comes behind it waits until it's confirmed | [`questions`] |
//! | a question's `Read`, an approval's `Read` | driver, as a look | it takes one of the driver's places at once | [`looks`] |
//! | a question's `Send`, an approval's `Answer` | `phone_changes`, as a tap | its reply goes back to the page | [`taps`] |
//! | an approval's `Check` | Android | while it's open, the app counts as in front | [`approvals`] |
//! | a command of the app | `phone_changes`, as a tap | its reply goes to the app, and into its line | [`taps`] |
//! | a feature: a tap | `phone_changes`, as a tap | its end goes back to that feature, and nothing is sent again | [`features`] |
//! | the page of the permissions: a yes to ending one | `phone_changes`, as a tap | its end goes back to that page, and nothing is sent again | [`revoking`] |
//! | the page of the permissions: what the person has signed there | `phone_changes`, as records | the same bytes go until the computer has said something | [`publishing`] |
//! | the commands of a chat: a run | `phone_changes`, as a tap | what a new start has to know of it is written together with its line. Its end goes back to the commands | [`running`] |
//! | the files, the commands of a chat | driver, as one question for both | what a chat takes and what its commands are about stand in the same answer | [`details`] |
//! | a post, a message to a Fonso | `chat_outbox` | the draft of its field ends in the same transaction | [`posts`], [`messages`] |
//! | a share from another app | `chat_outbox` | one message for each target, all in one transaction, which also says that the share was sent | [`shares`] |
//! | the lists: where a Fonso's chat is | `chat_outbox` | for each Fonso that a message is for, whenever it changes | [`messages`] |
//! | what the outbox wants of the files of a message | `chat_files` | and what becomes of them goes back | [`files`] |
//! | a tap whose photos have to come first | `chat_files` | and their ids go back to the tap. Without them nothing goes | [`photos`] |
//! | the outbox has changed | pages | a room shows the posts that are for it | [`take`](Doing::take) |
//! | pages: what a room shows of the posts | `chat_outbox` | one that has arrived there ends here | [`posts`] |
//! | pages: how far a room was read | `phone_changes` | as something owed. What the computer answers goes back to the pages | [`owing`] |
//! | where the person is | `phone_changes` | as something owed, which ends with its session. What becomes of it goes back | [`owing`] |
//! | pages: how far a room was read | the alerts on the screen | those about posts up to there go | [`hear`](Doing::hear) |
//! | an agreement to a post | pages | from its tap until it has come to nothing | [`taps`] |
//! | a tap whose Fonso may have moved | the lists | they are read anew, and what they say goes back to the tap | [`moves`] |
//! | the outbox's `Send` | `phone_changes`, as a ticket | `YourTurn` comes at once, `DidNotGo` is "no connection" | [`posts`] |
//! | a job of Android's | the connections, and whatever waits | nothing else hears of a session that is there only for it | [`job`] |
//! | the `Sign` of an approval or of the page of the permissions | Android | the same | [`signing`] |
//! | an approval's `ToTheVault` | `phone_changes`, as a yes for a vault | its line is on the storage before anything leaves | [`vault`] |
//! | `phone_changes`' `Vault` | `phone_approval` | also for a card that isn't open, and those from before the start before any card is shown | [`vault`] |
//! | `phone_changes`' `Send` | driver | the line is on the storage by then | [`taps`] |
//! | driver: the end of a change | `phone_changes`, and then whoever wanted it | | [`taps`] |
//! | `phone_notes`, in all ways | | a table of its own | [`notes`] |
//! | the end of an answer | what was settled from here | every page leaves this version out from now on | [`settled`] |
//! | a list, a notice | the open page | what says that it has ended waits while a tap about it is under way | [`questions`], [`approvals`] |
//!
//! # What has to be there before something leaves
//!
//! | What leaves | What is on the storage by then |
//! |---|---|
//! | an answer, a question back, a dismissal | the words, and then the line of the tap |
//! | an approval, a revoke, any other tap | its line |
//! | a yes for a vault, signed permissions | its line, sealed, with the exact bytes |
//! | a post, a message, also one of a share | its record, which says that it may have left |
//! | a set of notes | the set and its call, byte for byte |
//! | an owed thing | nothing: twice does no harm, and lost it's only unread |

mod approvals;
mod details;
mod ends;
mod facts;
mod features;
pub(crate) mod files;
mod hires;
mod ids;
mod job;
mod leaving;
mod looks;
mod messages;
mod moves;
mod naming;
mod notes;
mod owing;
mod pages;
pub(crate) mod photos;
mod posts;
mod publishing;
mod questions;
mod revoking;
mod running;
mod settled;
mod shares;
mod signing;
mod speech;
mod spending;
mod taps;
#[cfg(test)]
mod tests;
mod vault;

use std::collections::BTreeMap;
use std::path::PathBuf;

use chat_outbox::FileId;
use phone_alerts::RoomRead;
use phone_changes::{CommandId as TapNumber, ComputerId, Owed};
use phone_rooms::MarkRead;
use phone_views::{ComputerKey, FonsoId, Input, Millis, Now};

use crate::core::Record;
use crate::driver::Order;
use crate::kotlin::{Ask, CardPrompt, CommandId, End, Prompt};
use crate::replies::id_of;
use crate::storing::{Found, Job};

pub(crate) use approvals::check_by;
pub(crate) use ends::outcome_for_the_outbox;
pub(crate) use facts::{
    Fact, Number, Seen, SeenApprovals, SeenChat, SeenComputer, SeenNames, SeenNotes, SeenQuestion,
    SettledThing, Sleep, Wants,
};
pub(crate) use features::FeatureTap;
pub(crate) use ids::Ids;
pub(crate) use pages::AboutTheApp;
pub(crate) use revoking::RevokeEnd;
pub(crate) use shares::SharePlace;
pub(crate) use signing::{PermissionsSigner, SignFor, vault_of};

/// Notes of small things that wait for a write that comes anyway wait no longer than this.
const TIDY: Millis = 1_000;

/// Something to be done, in the order given.
pub(crate) enum Do {
    /// Give this to the driver.
    Order(Order),
    /// Give this to the thread of the storage.
    Job(Job),
    /// Answer a command.
    Reply(CommandId, End),
    /// Have Android check the person. The answer comes with [`Doing::checked`].
    Ask(Ask),
    /// Have Android make this photo smaller. The answer comes with [`Doing::is_smaller`].
    MakeSmaller(FileId, Ask),
    /// Nobody needs this photo smaller any more.
    NotSmaller(FileId),
    /// The answer to the last [`Ask`](Self::Ask) isn't needed any more.
    TakeBack,
    /// Have Android sign with the approval key. The answer comes with [`Doing::signed`].
    Sign {
        number: SignFor,
        what: Prompt,
        words: Option<Box<approval_words::CheckWords>>,
        message: Vec<u8>,
    },
    /// Nobody needs this signature any more.
    EndSign(SignFor),
    /// Have Android make the approval key if there's none. The answer comes with [`Doing::approval_key_is`].
    AskForTheApprovalKey,
    /// Have Android sign with the second key, which asks nobody. The answer comes with [`Doing::signed_by_tap`].
    SignByTap(phone_approval::SignId, Vec<u8>),
    /// Nobody needs that signature any more.
    EndSignByTap(phone_approval::SignId),
    /// Have the new second key sign its statement. The answer comes with [`Doing::second_key_has_signed`].
    SignTheStatement(Vec<u8>),
    /// Have Android delete the second key. The answer comes with [`Doing::second_key_was_deleted`].
    DeleteTheSecondKey,
    /// Tell the pages.
    Show(Input),
    /// The answer to something that the open chat has changed.
    TellTheChat(crate::chatting::ChatReport),
    /// Something about a voice message.
    TellVoice(crate::voicing::VoiceNews),
    /// The person has read a room up to here, so nothing on the screen needs to call them there any more.
    RoomWasRead(RoomRead),
    /// Give this to the thread that reads documents.
    Read(crate::reader::Job),
    /// A computer has answered to the acknowledgement of its keys for alerts.
    KeysHeard(Number, phone_changes::KeysHeard),
    /// What has become of the last word to this computer about where the person is.
    HereHeard(Number, phone_changes::HereHeard),
    /// Tell the page of the permissions what became of a revoke. Each has one end.
    Revoked(phone_permissions::CallId, ComputerKey, RevokeEnd),
    /// The acknowledgement ended; only the next list shows whether the notice is gone.
    WentBackSeen(phone_permissions::SeenWentBack, bool),
    /// Tell the commands of the chat how a run has ended. Each has one end.
    RunEnded(CommandId, phone_commands::RunEnd),
    /// Tell them whether its answer is lost, and it's being found out what became of it.
    RunIsInDoubt(CommandId, bool),
    /// Tell them what the computer has said about this chat, or that it has said nothing.
    DetailsCame(chat_outbox::Address, Option<phone_changes::Answer>),
    /// Find out what became of a wake whose answer was lost.
    ReadFleetAfterWake(Number),
    /// The page of an approval shows a card that has a page of its own, for this kind of card. It's said once for each opening.
    HasItsOwnPage(&'static str, phone_views::ApprovalKey),
    /// Tell a feature what became of its tap. Each has one end.
    FeatureTapped(u64, phone_feature::TapEnd),
    /// Tell the features that have waited for it that the vault of this computer knows the phone's keys now, or with which code it has
    /// refused them. `Err(None)` when there was no answer.
    FeatureRegistered(Number, Result<(), Option<String>>),
    /// Tell the page of the permissions what a computer has said to a preparation, if anything.
    Prepared(
        phone_permissions::PrepareId,
        ComputerKey,
        Option<phone_changes::Answer>,
    ),
    /// Tell the page of the permissions whether this phone may sign what it shows. `None` when it shows nothing of that kind.
    PermissionsSigner(Option<PermissionsSigner>),
    /// Tell the page of the permissions how a signature has ended. Each has one end.
    PermissionsSigned(phone_permissions::SigningId, phone_approval::SignEnd),
    /// Tell the page of the permissions how far signed records are, which it knows by this text.
    Published(ComputerKey, String, phone_changes::RecordsState),
    /// This computer has recorded an answer to an approval, and with it what may be done without asking can have changed.
    PermissionsMayDiffer(ComputerKey),
    /// Only these computers have to stay connected while the app is in the back, and the second ones, which are among them, have to say
    /// where the Fonsos are.
    Keep(Vec<Number>, Vec<Number>),
    /// Read once more where this Fonso is.
    PlaceIsOld(FonsoId),
    /// Every computer has to say once more where the Fonsos are, for a tap or a document whose Fonso may have moved.
    PlacesAreOld,
}

/// What a new one has to know.
pub(crate) struct Beginning {
    pub lasting_offset: Millis,
    pub found: Found,
    pub paired: Vec<(Number, ComputerKey)>,
    /// See [`Config`](crate::Config).
    pub decimal_mark: phone_question::DecimalMark,
    /// See [`Config::files_folder`](crate::Config::files_folder).
    pub files_folder: PathBuf,
    pub seed: u64,
    pub record: Record,
    /// The app isn't in front yet.
    pub in_back: bool,
}

/// See the head of this module.
pub(crate) struct Doing {
    language: phone_feature::causes::Language,
    ids: ids::Ids,
    record: Record,
    /// The paired computers in the order of pairing, each with its number.
    computers: Vec<(Number, ComputerKey)>,
    /// These computers still stand in the roster, but have said they don't know the phone.
    refusing_phone: Vec<Number>,
    /// Those with a session that what waits may use. In a [`job`], nobody else may.
    here: Vec<Number>,
    /// Those that are being updated.
    updating: Vec<Number>,
    /// How the lists stand, as it was told last.
    seen: Seen,
    taps: taps::Taps,
    looks: looks::Looks,
    questions: questions::Questions,
    naming: naming::Naming,
    approvals: approvals::Approvals,
    posts: posts::Posts,
    messages: messages::Messages,
    files: files::Files,
    photos: photos::Photos,
    notes: notes::Notes,
    owing: owing::Owing,
    settled: settled::SettledHere,
    leaving: leaving::Leaving,
    signing: signing::Signing,
    vaults: vault::Vaults,
    speech: speech::Speech,
    publishing: publishing::Publishing,
    shares: shares::Shares,
    details: details::Details,
    running: running::Running,
    hires: phone_feature::OpenHires,
    app: AboutTheApp,
    todo: Vec<Do>,
    /// When what waits for a write is written at the latest.
    tidy_at: Option<Millis>,
}

impl Doing {
    /// Takes over what was left at the end of the last core: first the lines and what is owed, then the posts.
    pub fn start(beginning: Beginning, now: Now) -> Self {
        let Beginning {
            lasting_offset,
            found,
            paired,
            decimal_mark,
            files_folder,
            seed,
            record,
            in_back,
        } = beginning;
        let number_of = |key: &ComputerKey| {
            let it = paired.iter().find(|(_, its)| its == key);
            it.map(|(number, _)| ComputerId(*number))
        };
        let of_nobody = running::without_a_page(&found.lines, &found.runs);
        let lines = found.lines.into_iter().filter_map(|line| {
            Some(phone_changes::FoundLine {
                id: TapNumber(id_of(&line.id)?),
                kind: line.kind,
                computer: line.computer.as_ref().and_then(number_of),
            })
        });
        let owed = found.owed.into_iter().filter_map(|owed| {
            let line = phone_changes::OwedLine {
                key: owed.key,
                content: owed.content,
                since: owed.since,
            };
            Some((number_of(&owed.computer)?, line))
        });
        let left = phone_changes::Found {
            lines: lines.collect(),
            owed: owed.collect(),
        };
        let mut messages = messages::Messages::default();
        let in_messages = found.voice.kept.in_messages.iter();
        messages.were_said(in_messages.map(|(id, _)| id.clone()).collect());
        let (taps, first) = taps::Taps::start(left, now, lasting_offset);
        let (posts, then) = posts::Posts::start(found.outbox, now);
        let mut doing = Self {
            ids: ids::Ids::new(seed, now),
            record,
            computers: Vec::new(),
            refusing_phone: Vec::new(),
            language: Default::default(),
            here: Vec::new(),
            updating: Vec::new(),
            seen: Seen::default(),
            taps,
            looks: looks::Looks::default(),
            questions: questions::Questions::new(decimal_mark, in_back),
            naming: naming::Naming::default(),
            approvals: approvals::Approvals::new(now),
            posts,
            messages,
            files: files::Files::start(found.files, files_folder, now),
            photos: photos::Photos::default(),
            notes: notes::Notes::default(),
            owing: owing::Owing::default(),
            settled: settled::SettledHere::default(),
            leaving: leaving::Leaving::start(in_back),
            signing: signing::Signing::new(),
            vaults: vault::Vaults::default(),
            speech: speech::Speech::default(),
            publishing: publishing::Publishing::default(),
            shares: shares::Shares::start(found.shares, found.written_to),
            details: details::Details::default(),
            running: running::Running::default(),
            hires: phone_feature::OpenHires::default(),
            app: AboutTheApp::default(),
            todo: Vec::new(),
            tidy_at: None,
        };
        doing.are_paired(paired, now);
        // Whoever doesn't say it counts as being in the back.
        doing.tell_changes(phone_changes::Event::InFront(!in_back), None, now);
        doing.start_notes(found.notes);
        doing.carry_out(first, None, now);
        for id in of_nobody {
            doing.told(id, now);
        }
        doing.send_on(then, now);
        doing.owed_has_changed();
        doing
    }

    /// Takes what is to be done.
    pub fn take(&mut self) -> Vec<Do> {
        if std::mem::take(&mut self.posts.is_untold) {
            // A room shows those that are for it.
            self.act(Do::Show(Input::Posts(self.posts.in_rooms())));
        }
        std::mem::take(&mut self.todo)
    }

    fn act(&mut self, what: Do) {
        self.todo.push(what);
    }

    // What is heard of the computers

    pub fn hear(&mut self, fact: Fact, now: Now) {
        match fact {
            Fact::Paired(paired) => self.are_paired(paired, now),
            Fact::SessionUp(number) => {
                if self.refusing_phone.contains(&number) {
                    self.refusing_phone.retain(|its| *its != number);
                    if let Some(key) = self.key_of(number) {
                        self.approval_phone_was_accepted(&key);
                        self.stands(&key, chat_outbox::Standing::Away, now);
                    }
                }
                self.session_is_there(number, now);
            }
            Fact::SessionDown(number) => {
                self.approval_app_proof(number, phone_approval::AppProof::NotKnown, now);
                self.session_is_gone(number, now);
            }
            Fact::RefusesPhone(number) => {
                if let Some(key) = self.key_of(number) {
                    self.refusing_phone.push(number);
                    self.stands(&key, chat_outbox::Standing::NotPaired, now);
                    self.tell_changes(
                        phone_changes::Event::RefusesPhone(ComputerId(number)),
                        None,
                        now,
                    );
                }
            }
            Fact::WereFound(number, is_known) => self.were_found(number, is_known),
            Fact::Carries(number, carries) => {
                if let Some(key) = self.key_of(number) {
                    self.carries(&key, carries, now);
                }
            }
            Fact::Updating(number, is_updating) => {
                self.updating.retain(|its| *its != number);
                if is_updating {
                    self.updating.push(number);
                }
                let event = phone_changes::Event::Updating(ComputerId(number), is_updating);
                self.tell_changes(event, None, now);
            }
            Fact::Came(computer, card) => self.card_came(&computer, card, now),
            Fact::Proved(number, is_proven) => self.proof_is(number, is_proven, now),
            Fact::AppProof(number, proof) => self.approval_app_proof(number, proof, now),
            Fact::OffersOthers(number) => self.offers_others(number, now),
            Fact::TimeIs {
                number,
                served,
                asked,
            } => self.time_is(number, served, asked, now),
            Fact::RoomShows(shows) => self.room_shows(shows, now),
            Fact::Read(computer, MarkRead { room, through }) => {
                self.act(Do::RoomWasRead(RoomRead {
                    room: room.clone(),
                    through,
                }));
                let owed = Owed::RoomRead {
                    room: room.as_str().to_owned(),
                    through,
                };
                self.owe(&computer, owed, now);
            }
            Fact::Revoke(call) => self.revokes(call, now),
            Fact::SeenWentBack(seen) => self.sends_went_back_seen(seen),
            Fact::Prepare(prepare) => self.look_for_a_preparation(prepare),
            Fact::SignsAt(computer) => self.shows_a_sheet_of(computer),
            Fact::Sign(sign) => self.asks_for_a_signature(
                SignFor::Permission(sign.id),
                Prompt::Card(CardPrompt::Permission),
                None,
                sign.bytes,
            ),
            Fact::SignsNoMore(id) => self.needs_no_signature(SignFor::Permission(id)),
            Fact::Publish(publish) => self.publishes(publish, now),
        }
    }

    /// There's a session that what waits may use, and everybody else with `for_all`.
    fn session_up(&mut self, number: Number, for_all: bool, now: Now) {
        if for_all {
            self.signs_in_a_session_with(number, now);
            let event = phone_changes::Event::SessionUp(ComputerId(number));
            self.tell_changes(event, None, now);
        }
        let Some(key) = self.key_of(number) else {
            return;
        };
        self.limits_are_old(&key);
        self.forget_request_limits(&key);
        if !self.refusing_phone.contains(&number) {
            self.stands(&key, chat_outbox::Standing::Here, now);
        }
        self.notes_hear_of(&key, true, now);
        if for_all {
            self.names_have_a_new_session(&key);
            self.finds_again(&key, now);
            self.computer_is_back(&key, now);
        }
    }

    /// It's over. `was_for_all` says whether everybody had heard of it.
    fn session_down(&mut self, number: Number, was_for_all: bool, now: Now) {
        if was_for_all {
            self.signs_no_more_with(number);
            let event = phone_changes::Event::SessionDown(ComputerId(number));
            self.tell_changes(event, None, now);
        }
        let Some(key) = self.key_of(number) else {
            return;
        };
        self.sleep_list_is_old(&key);
        if !self.refusing_phone.contains(&number) {
            self.stands(&key, chat_outbox::Standing::Away, now);
        }
        self.notes_hear_of(&key, false, now);
        if was_for_all {
            self.text_hears_of_the_end(&key, now);
        }
    }

    /// A session that was there only for what waits is there for everybody from now on.
    fn others_hear_of_it(&mut self, number: Number, now: Now) {
        self.signs_in_a_session_with(number, now);
        let event = phone_changes::Event::SessionUp(ComputerId(number));
        self.tell_changes(event, None, now);
        if let Some(key) = self.key_of(number) {
            self.names_have_a_new_session(&key);
            self.notes_look_around(&key, now);
            self.computer_is_back(&key, now);
        }
    }

    /// The other way round.
    fn others_hear_of_the_end(&mut self, number: Number, now: Now) {
        self.signs_no_more_with(number);
        let event = phone_changes::Event::SessionDown(ComputerId(number));
        self.tell_changes(event, None, now);
        if let Some(key) = self.key_of(number) {
            self.text_hears_of_the_end(&key, now);
        }
    }

    fn are_paired(&mut self, paired: Vec<(Number, ComputerKey)>, now: Now) {
        let old = std::mem::replace(&mut self.computers, paired);
        self.vaults.are_paired(&self.computers);
        self.vaults_are_known();
        let is_new = |number: &Number| !old.iter().any(|(its, _)| its == number);
        let new = self.computers.iter().map(|(number, _)| *number);
        for number in new.filter(is_new).collect::<Vec<_>>() {
            // Before the ones that are gone, because what is known only of their lines goes over to these.
            let paired = phone_changes::Event::Paired(ComputerId(number));
            self.tell_changes(paired, None, now);
        }
        let mut is_one_gone = false;
        for (number, key) in &old {
            if self.computers.iter().any(|(its, _)| its == number) {
                continue;
            }
            is_one_gone = true;
            self.refusing_phone.retain(|its| its != number);
            self.has_no_session(*number);
            self.forget_approval_app_proof(key);
            self.approvals.spending_names.forget(key);
            self.updating.retain(|its| its != number);
            self.signs_nothing_for(*number);
            let gone = phone_changes::Event::Unpaired(ComputerId(*number));
            self.tell_changes(gone, None, now);
            self.stands(key, chat_outbox::Standing::NotPaired, now);
            self.settled_nothing_on(key);
            self.owes_nothing_to(key);
            self.notes_lose(key);
        }
        if is_one_gone {
            self.hires_lose_a_computer();
            // What was known only of the lines of that computer has just been noted for the others, such as a saved reset that nobody knows
            // the end of. An app that ended before the next write would let the person use it a second time.
            self.act(Do::Job(Job::Tidy));
        }
        self.tell_posts_of_the_paired(now);
    }

    /// How the lists stand now. What hasn't changed for a page isn't told to it.
    pub fn sees(&mut self, seen: Seen, now: Now) {
        self.naming.may_differ |= self.seen.names != seen.names;
        self.approvals.has_news |= self.approvals.wanted().is_some()
            && (self.seen.fonsos != seen.fonsos
                || self.seen.approval_places != seen.approval_places);
        self.seen = seen;
        self.forget_what_no_list_has();
        self.fonsos_were_seen(now);
        self.notes_were_seen(now);
        self.questions_were_seen(now);
        self.approvals_were_seen(now);
        self.movers_were_seen(now);
    }

    /// What [`sees`](Self::sees) has to bring.
    pub fn wants(&self) -> Wants {
        Wants {
            questions: self.questions.wanted(),
            approvals: self.approvals.wanted(),
            settled: self.settled.list().to_vec(),
            chats: self.fonsos_with_messages(),
            movers: self.taps.movers(),
            notes: self.notes.wanted(),
            places: self.notes.looks_for_a_document(),
            asker: (self.questions.asker()).or_else(|| self.approvals.asker()),
            names: self.wants_names(),
        }
    }

    fn key_of(&self, number: Number) -> Option<ComputerKey> {
        let it = self.computers.iter().find(|(its, _)| *its == number);
        it.map(|(_, key)| key.clone())
    }

    fn number_of(&self, key: &ComputerKey) -> Option<Number> {
        let it = self.computers.iter().find(|(_, its)| its == key);
        it.map(|(number, _)| *number)
    }

    // The time

    /// When [`tick`](Self::tick) is due.
    pub fn wake_at(&self) -> Option<Millis> {
        let times = [
            self.tidy_at,
            self.taps.wake_at(),
            self.taps.places_wake_at(),
            self.approvals.wake_at(),
            self.posts.wake_at(),
            self.messages.wake_at(),
            self.files.wake_at(),
            self.photos.wake_at(),
            self.questions.wake_at(),
            self.notes.wake_at(),
            self.leaving.wake_at(),
            self.signing.wake_at(),
            self.shares.wake_at(),
        ];
        times.into_iter().flatten().min()
    }

    /// Nothing but the time has come, and nothing else waits. Whoever waits for an answer gives it up only here.
    pub fn tick(&mut self, now: Now) {
        let has_come = |at: Option<Millis>| at.is_some_and(|at| at <= now.steady);
        if has_come(self.tidy_at) {
            self.tidy_at = None;
            self.act(Do::Job(Job::Tidy));
        }
        if has_come(self.taps.wake_at()) {
            self.tell_changes(phone_changes::Event::Tick, None, now);
        }
        if has_come(self.taps.places_wake_at()) {
            self.movers_were_seen(now);
        }
        if has_come(self.posts.wake_at()) {
            self.tell_outbox(chat_outbox::Event::Tick, now);
        }
        if has_come(self.messages.wake_at()) {
            self.reads_the_lists_again(now);
        }
        if has_come(self.questions.wake_at()) {
            self.questions_tick(now);
        }
        if has_come(self.notes.wake_at()) {
            self.notes_tick(now);
        }
        if has_come(self.approvals.wake_at()) {
            self.tell_approval(phone_approval::Event::Tick, now);
        }
        if has_come(self.files.wake_at()) {
            self.files_tick(now);
        }
        if has_come(self.photos.wake_at()) {
            self.tell_how_far_the_photos_are(now);
        }
        if has_come(self.shares.wake_at()) {
            self.shares_tick();
        }
        if has_come(self.leaving.wake_at()) {
            self.look_what_is_left(now);
        }
    }

    /// Something was noted that waits for a write that comes anyway.
    fn tidies_soon(&mut self, now: Now) {
        self.tidy_at.get_or_insert(now.steady.saturating_add(TIDY));
    }

    /// The write of what waited has failed. What waits is tried again.
    pub fn not_tidied(&mut self, now: Now) {
        self.tidies_soon(now);
    }
}

/// The number of a computer for `phone_changes`, and its key.
type Named = BTreeMap<Number, ComputerKey>;
