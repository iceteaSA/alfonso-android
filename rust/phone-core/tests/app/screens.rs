//! What Kotlin does, in a few lines: it keeps a copy of each page, draws batches into it, keeps each command until its reply
//! has come, and opens and wraps keys as Android does.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Debug;
use std::sync::Arc;

use p256::ecdsa::{Signature, SigningKey, signature::Signer as _};
use phone_core::phone_alerts::{Gone, Show, Ticket};
use phone_core::phone_approval::{self, Check, OpenedText, TextIs};
use phone_core::phone_devices::Place;
use phone_core::phone_documents::{self, Opens, Target};
use phone_core::phone_feature::{AskAndroid, CheckFor};
use phone_core::phone_rooms::RowKey;
use phone_core::{
    AccountFacts, Answer, AppFacts, ApprovalKeyIs, Ask, Batch, BellFacts, BoardFacts, Change,
    ClosedLine, Command, CommandId, CommandsFacts, Content, DetailsFacts, DetailsNews, End,
    EventLine, Face, Field, FieldsFacts, FilterFacts, FilterRow, FonsoFacts, FonsoId, FonsoNews,
    Given, HomeFacts, HomeRow, Keyed, Kind, LaneRow, ListChange, NeedsRow, PageNumber,
    PermissionsFacts, PictureShows, Prompt, ProofAnswer, Question, QuestionNumber, RecorderOrder,
    Reply, RoomsFacts, ShareFacts, Shortcut, SmallerPhoto, VersionPage, View, WorkLine, Zeroizing,
};
use phone_core::{PostLinks, RoomId, RoomLine, RoomListFacts, RoomPageFacts, RoomPageRow};
use phone_core::{phone_chat, phone_join, phone_question};

use crate::alerting::OnScreen;
use crate::guards::is_a_statement;
use crate::library::DocumentPage;
use crate::noting::NotesPage;
use crate::over::{SearchPage, StepPage};

/// A page as the screen has it. It gets batches and never sees the page itself.
#[derive(Clone, Debug)]
pub struct Page<R, F> {
    pub rows: Vec<R>,
    pub facts: Option<F>,
    revision: u64,
}

impl<R, F> Default for Page<R, F> {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            facts: None,
            revision: 0,
        }
    }
}

impl<R, F> Page<R, F> {
    /// The revision that the person sees.
    pub fn revision(&self) -> u64 {
        self.revision
    }
}

impl<R: Keyed + Clone, F> Page<R, F> {
    fn draw(&mut self, change: ListChange<R>, facts: F, revision: u64) {
        assert!(revision > self.revision, "a revision came twice");
        self.revision = revision;
        match change {
            ListChange::Fresh(rows) => self.rows = rows,
            ListChange::Changes(steps) => {
                assert!(self.facts.is_some(), "the first batch has all rows");
                steps.into_iter().for_each(|step| self.step(step));
            }
        }
        self.facts = Some(facts);
        let keys: HashSet<&R::Key> = self.rows.iter().map(Keyed::key).collect();
        assert_eq!(keys.len(), self.rows.len(), "a key is on the page twice");
    }

    fn step(&mut self, step: Change<R>) {
        let place = |rows: &[R], key: &R::Key| {
            (rows.iter().position(|row| row.key() == key)).expect("the row is there")
        };
        match step {
            Change::Remove(key) => {
                self.rows.remove(place(&self.rows, &key));
            }
            Change::Put { after, row } => {
                let index = after.map_or(0, |after| place(&self.rows, &after) + 1);
                self.rows.insert(index, row);
            }
            Change::Replace(row) => {
                let index = place(&self.rows, row.key());
                self.rows[index] = row;
            }
        }
    }
}

/// How Android opens keys at the moment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Keystore {
    #[default]
    Works,
    Fails,
    /// It has forgotten its own key.
    HasForgotten,
}

/// What Android does when it's asked for a key of the proof.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MakesKeys {
    #[default]
    AtOnce,
    /// The test answers itself, see [`Screens::slow`].
    Slowly,
    Never,
}

/// The page of an open chat as the screen has it.
#[derive(Clone, Debug, Default)]
pub struct ChatPage {
    pub number: PageNumber,
    pub rows: Vec<phone_chat::Row>,
    pub facts: phone_chat::Facts,
    /// More rows are on their way.
    pub has_more: bool,
    /// Everything that has come for it.
    pub batches: Vec<phone_chat::Batch>,
    /// How the pictures of its rows look, as they came last.
    pub pictures: BTreeMap<phone_chat::Key, Vec<PictureShows>>,
    /// How the Fonsos look that are named in its rows, as they came last.
    pub faces: Vec<(FonsoId, Face)>,
    /// What its links open, as it came last.
    pub links: Vec<(Target, Opens)>,
    /// How many batches had some.
    pub links_came: usize,
    pub links_of: Option<phone_documents::Chat>,
}

/// The page of one Fonso as the screen has it.
#[derive(Clone, Debug)]
pub struct FonsoPage {
    pub fonso: FonsoId,
    pub needs: Page<NeedsRow, ()>,
    pub lanes: Page<LaneRow, FonsoFacts>,
}

impl FonsoPage {
    pub fn board(&self) -> &BoardFacts {
        &self.lanes.facts.as_ref().expect("the page is there").board
    }

    pub fn titles(&self) -> Vec<&str> {
        let rows = self.lanes.rows.iter();
        rows.map(|row| row.lane.title.as_str()).collect()
    }
}

/// The page of a Fonso's history as the screen has it.
#[derive(Clone, Debug)]
pub struct DetailsPage {
    pub fonso: FonsoId,
    pub work: Page<WorkLine, DetailsFacts>,
    pub open: Page<NeedsRow, ()>,
    pub closed: Page<ClosedLine, ()>,
    pub timeline: Page<EventLine, ()>,
}

impl DetailsPage {
    pub fn facts(&self) -> &DetailsFacts {
        self.work.facts.as_ref().expect("the page is there")
    }
}

/// The page of one room as the screen has it.
#[derive(Clone, Debug)]
pub struct RoomPage {
    pub room: RoomId,
    pub rows: Page<RoomPageRow, RoomPageFacts>,
    /// What the links of its posts open, as it came last, and how often something came.
    pub links: BTreeMap<RowKey, PostLinks>,
    pub links_came: usize,
}

/// The app's side of a core. It outlives the core.
#[derive(Default)]
pub struct Screens {
    pub app: Option<AppFacts>,
    pub home: Page<HomeRow, HomeFacts>,
    pub bell: Page<NeedsRow, BellFacts>,
    pub filter: Page<FilterRow, FilterFacts>,
    /// The page of a Fonso that was drawn last.
    pub fonso: Option<FonsoPage>,
    pub room_list: Page<RoomLine, RoomListFacts>,
    /// The page of a room that was drawn last.
    pub room: Option<RoomPage>,
    pub drawn_rooms: Vec<RoomPage>,
    /// Every state of such a page that was drawn since the last look.
    pub drawn: Vec<FonsoPage>,
    /// The same for the history of a Fonso.
    pub details: Option<DetailsPage>,
    pub drawn_details: Vec<DetailsPage>,
    /// How many steps the last batch of a history had for its work.
    pub last_steps: usize,
    pub batches: BTreeMap<View, u32>,
    pub keystore: Keystore,
    /// The questions that nobody has answered, because the test does it itself.
    pub questions: Vec<Question>,
    pub answers_by_hand: bool,
    /// The posts and the pages of a question and an approval, each as it was drawn last.
    pub rooms: RoomsFacts,
    /// The sheet over another app as it was drawn last, and the Fonsos that Android has for its own.
    pub share: Option<ShareFacts>,
    pub shortcuts: Option<Vec<Shortcut>>,
    pub question: Option<(PageNumber, phone_question::Page)>,
    pub approval: Option<(PageNumber, phone_approval::Page)>,
    /// What that page says it was opened with.
    pub approval_opened: Option<phone_core::ApprovalKey>,
    /// The text of that approval, as long as its page names it, and how often one has come.
    pub text: Option<Arc<OpenedText>>,
    pub texts_given: u32,
    /// The page of a document's notes, and the sheet of an earlier version over it.
    pub notes: Option<NotesPage>,
    pub version: Option<VersionPage>,
    /// The document that is open, or was open last.
    pub document: Option<DocumentPage>,
    pub approval_face: Face,
    /// The checks of the person that Android has open.
    pub checks: Vec<(QuestionNumber, Check)>,
    /// The same for a run of a command, with its title.
    pub run_checks: Vec<(QuestionNumber, String)>,
    /// The pages of Android that the person has open for signing in.
    pub sheets: Vec<(QuestionNumber, phone_join::Ask)>,
    /// The photos that the app is asked to make smaller. Whoever writes to a Fonso does it, see `writer`.
    pub smaller: Vec<(QuestionNumber, SmallerPhoto)>,
    /// The checks of the person for something of a feature.
    pub checks_for: Vec<(QuestionNumber, CheckFor)>,
    /// Android's own pages for a feature, and which of them have to close. They want an answer all the same.
    pub androids_pages: Vec<(QuestionNumber, AskAndroid)>,
    pub closing: Vec<QuestionNumber>,
    /// The keys of the proof in Android's Keystore.
    pub proof_keys: BTreeSet<String>,
    /// The approval keys there.
    pub approval_keys: BTreeSet<String>,
    pub hold_approval_key: bool,
    pub approval_key_questions: Vec<Question>,
    /// The keys there that sign after a tap, without a prompt.
    pub tap_keys: BTreeSet<String>,
    /// What Android says instead of making or using one of them.
    pub instead_of_a_tap: Option<Answer>,
    /// What Android says instead of signing the statement of a new one.
    pub instead_of_a_statement: Option<Answer>,
    /// What those keys were asked to sign, each with the public half, for the world to look at.
    pub tapped: Vec<(Vec<u8>, Vec<u8>)>,
    /// Delay tap answers so a test can close the page or end the session first.
    pub holds_tap_signatures: bool,
    pub tap_signatures: Vec<Question>,
    /// Which key each of them is, and with which challenge it was made. A key that is made anew under the same name is another one.
    made: BTreeMap<String, (u8, [u8; 32])>,
    keys_made: u8,
    /// The phone has no screen lock.
    pub has_no_lock: bool,
    /// Android's prompts that are open, each with its key and what has to be signed.
    pub prompts: Vec<(QuestionNumber, String, Prompt, Vec<u8>)>,
    pub adding_checks: Vec<QuestionNumber>,
    /// Prompts that the person has answered. The core can take one back before it has heard that.
    pub answered: BTreeSet<QuestionNumber>,
    /// What may be done without asking, as it was drawn last.
    pub permissions: Option<(PageNumber, PermissionsFacts)>,
    /// New devices, as they were drawn last.
    pub account: Option<AccountFacts>,
    pub chat: Option<ChatPage>,
    /// The commands with "/" beside it, with the number of the chat's page.
    pub commands: Option<(PageNumber, CommandsFacts)>,
    /// The step and the search that were drawn last, over a chat.
    pub step: Option<StepPage>,
    pub search: Option<SearchPage>,
    /// Where the core has sent the app.
    pub places: Vec<Place>,
    /// The notifications, each by its tag. They outlive the app.
    pub on_screen: BTreeMap<String, OnScreen>,
    /// Those that the core has taken away, for the world to look at.
    pub taken_away: Vec<(String, OnScreen)>,
    /// The alerts that the core itself has made and that the app has shown, each with its receipt.
    pub own_alerts: Vec<(Box<Show>, u64)>,
    /// The app ends each time before it has shown one.
    pub ends_before_showing: bool,
    /// For a test that wants to see what the core names: nothing goes, and it's written down here.
    pub keeps_tickets: bool,
    pub named_tickets: Vec<(String, Ticket)>,
    pub makes: MakesKeys,
    /// The questions for new keys that Android was too slow for, with the names.
    pub slow: Vec<(QuestionNumber, String)>,
    /// Every key that was deleted, in its order.
    pub deleted: Vec<String>,
    /// Android refuses to delete one for now.
    pub keeps_keys: bool,
    /// How often everything of an earlier account was deleted.
    pub cleared: u32,
    pub starts_over: bool,
    pub open: BTreeMap<CommandId, Command>,
    pub ends: BTreeMap<CommandId, End>,
    last_command: CommandId,
    /// What the recorder has to do and hasn't done yet.
    pub recorder: Vec<RecorderOrder>,
    /// The same for Android and the call that it leads.
    pub calls: Vec<phone_core::CallOrder>,
    /// The call that is there, and who can be called.
    pub calls_facts: phone_core::CallsFacts,
    /// The fields for messages that are on the screen, with the newest edition of each.
    pub fields: FieldsFacts,
    pub record: Option<phone_core::RecordFacts>,
    pub storage: Option<phone_core::StorageFacts>,
    /// The edition of the words that each field was read with last.
    pub editions: HashMap<Field, u32>,
}

/// The approval key with this number.
fn key(number: u8) -> SigningKey {
    let mut secret = [0; 32];
    secret[31] = number;
    SigningKey::from_slice(&secret).expect("it's a key")
}

/// Its public half, as Android encodes it.
fn encoded(key: &SigningKey) -> Vec<u8> {
    let head = "3059301306072a8648ce3d020106082a8648ce3d030107034200";
    let byte = |at| u8::from_str_radix(&head[at..at + 2], 16).expect("two digits");
    let head = (0..head.len()).step_by(2).map(byte);
    let point = key.verifying_key().to_encoded_point(false);
    head.chain(point.as_bytes().iter().copied()).collect()
}

/// The public half of the first approval key, as Android encodes it.
pub fn public_key() -> Vec<u8> {
    encoded(&key(1))
}

/// What Android does to a key that it wraps.
pub fn turned(key: &[u8]) -> Zeroizing<Vec<u8>> {
    Zeroizing::new(key.iter().map(|byte| byte ^ 0x5a).collect())
}

impl Screens {
    /// A command that the person has given.
    pub fn new_command(&mut self, mut kind: Kind) -> Command {
        // The person types and sends over the words that they have in front of them.
        let read = |field: &Field| self.editions.get(field).copied().unwrap_or_default();
        match &mut kind {
            Kind::Draft { field, edition, .. } => *edition = read(field),
            Kind::Send(message) => message.edition = read(&Field::Fonso(message.fonso.clone())),
            Kind::Post(post) => post.edition = read(&Field::Room(post.room.clone())),
            _ => {}
        }
        self.last_command += 1;
        let command = Command {
            id: self.last_command,
            again: false,
            computer: None,
            seen_revision: None,
            kind,
        };
        self.keeps(&command);
        command
    }

    pub fn keeps(&mut self, command: &Command) {
        // Page inputs and layout get no reply, and no other core gets them.
        let has_no_reply = matches!(
            command.kind,
            Kind::Layout(_) | Kind::OnPage(..) | Kind::Feature(phone_core::OnFeature::Input(..))
        );
        if !has_no_reply {
            self.open.insert(command.id, command.clone());
        }
    }

    /// The last core has ended. The pages stay as they are until the next one says something. Returns the commands that
    /// it gets once more.
    pub fn meet_a_new_core(&mut self) -> Vec<Command> {
        self.questions.clear();
        self.checks.clear();
        self.sheets.clear();
        self.smaller.clear();
        self.checks_for.clear();
        self.androids_pages.clear();
        self.slow.clear();
        self.prompts.clear();
        self.tap_signatures.clear();
        self.answered.clear();
        self.account = None;
        // It ends with the app.
        self.recorder.clear();
        self.calls.clear();
        self.calls_facts = phone_core::CallsFacts::default();
        self.fields = FieldsFacts::default();
        self.permissions = None;
        self.home.revision = 0;
        self.bell.revision = 0;
        self.filter.revision = 0;
        self.home.facts = None;
        self.bell.facts = None;
        self.fonso = None;
        self.details = None;
        self.room = None;
        self.room_list.revision = 0;
        self.room_list.facts = None;
        self.notes = None;
        self.version = None;
        // An answer to a question means nothing to another core, and a job of Android's ends with its core.
        self.open
            .retain(|_, command| !matches!(command.kind, Kind::Answer(..) | Kind::SendWhatWaits));
        for command in self.open.values_mut() {
            command.again = true;
        }
        self.open.values().cloned().collect()
    }

    /// The phone has left its account. Of the old one there's nothing left but the commands' ends, for the tests.
    pub fn begin_anew(&mut self) {
        *self = Self {
            keystore: self.keystore,
            answers_by_hand: self.answers_by_hand,
            proof_keys: std::mem::take(&mut self.proof_keys),
            approval_keys: std::mem::take(&mut self.approval_keys),
            tap_keys: std::mem::take(&mut self.tap_keys),
            made: std::mem::take(&mut self.made),
            keys_made: self.keys_made,
            has_no_lock: self.has_no_lock,
            makes: self.makes,
            deleted: std::mem::take(&mut self.deleted),
            cleared: self.cleared,
            ends: std::mem::take(&mut self.ends),
            last_command: self.last_command,
            ..Self::default()
        };
    }

    /// Takes one thing from the core. Returns what the app says to it, if it says anything.
    pub fn take(&mut self, given: Given) -> Option<Command> {
        match given {
            Given::Batch(batch) => self.draw(batch),
            Given::Recorder(order) => self.recorder.push(order),
            Given::Call(order) => self.calls.push(order),
            Given::Reply(Reply { id, end }) => {
                let command = self.open.remove(&id);
                assert!(command.is_some(), "command {id} has two replies");
                if let (Some(Kind::ReadDraft(field)), End::Draft(there)) =
                    (command.map(|command| command.kind), &end)
                {
                    self.editions.insert(field, there.edition);
                }
                self.ends.insert(id, end);
            }
            Given::Question(Question {
                number,
                ask: Ask::Check { check, .. },
            }) => self.checks.push((number, *check)),
            Given::Question(Question {
                number,
                ask: Ask::CheckToRun(title),
            }) => self.run_checks.push((number, title)),
            Given::TakeBack(number) => {
                let before = self.count_open();
                self.run_checks.retain(|(its, _)| *its != number);
                self.checks.retain(|(its, _)| *its != number);
                self.sheets.retain(|(its, _)| *its != number);
                self.slow.retain(|(its, _)| *its != number);
                self.prompts.retain(|(its, ..)| *its != number);
                self.adding_checks.retain(|its| *its != number);
                self.tap_signatures.retain(|its| its.number != number);
                self.smaller.retain(|(its, _)| *its != number);
                self.checks_for.retain(|(its, _)| *its != number);
                let pages = self.androids_pages.len();
                self.androids_pages.retain(|(its, _)| *its != number);
                if self.androids_pages.len() < pages {
                    self.closing.push(number);
                }
                if !self.answered.remove(&number) {
                    assert_eq!(self.count_open() + 1, before, "it was never open");
                }
            }
            Given::Question(Question {
                number,
                ask: Ask::CheckFor(what),
            }) => self.checks_for.push((number, what)),
            Given::Question(Question {
                number,
                ask: Ask::CheckAdding(_),
            }) => self.adding_checks.push(number),
            Given::Question(Question {
                number,
                ask: Ask::ForAFeature(what),
            }) => self.androids_pages.push((number, what)),
            Given::Question(Question {
                number,
                ask: Ask::MakeSmaller(photo),
            }) => self.smaller.push((number, *photo)),
            Given::Question(Question {
                number,
                ask: Ask::SignIn(ask),
            }) => self.sheets.push((number, ask)),
            Given::Question(Question {
                number,
                ask: Ask::NewProofKey { key, .. },
            }) if self.makes == MakesKeys::Slowly => self.slow.push((number, key)),
            Given::Question(Question {
                number,
                ask:
                    Ask::SignApproval {
                        key, what, message, ..
                    },
            }) => {
                assert!(self.prompts.is_empty(), "two prompts");
                self.prompts.push((number, key, what, message));
            }
            Given::Question(
                question @ Question {
                    ask: Ask::SignByTap { .. },
                    ..
                },
            ) if self.holds_tap_signatures => self.tap_signatures.push(question),
            Given::Question(
                question @ Question {
                    ask: Ask::LookAtApprovalKey(_) | Ask::ApprovalKey { .. },
                    ..
                },
            ) if self.hold_approval_key => {
                self.approval_key_questions.push(question);
            }
            Given::Question(Question { number, ask })
                if matches!(
                    ask,
                    Ask::NewProofKey { .. }
                        | Ask::Sign { .. }
                        | Ask::DeleteKey(_)
                        | Ask::LookAtApprovalKey(_)
                        | Ask::ApprovalKey { .. }
                        | Ask::TapKey { .. }
                        | Ask::SignByTap { .. }
                ) =>
            {
                let answer = self.answer_about_a_key(&ask);
                return Some(self.new_command(Kind::Answer(number, answer)));
            }
            Given::Show(place) => self.places.push(place),
            Given::AddingPlace { .. } => {}
            Given::Alert { .. } if self.ends_before_showing => {}
            Given::Alert { show, receipt } => {
                let new = OnScreen::of_the_app(show.ticket);
                self.on_screen.insert(show.tag.clone(), new);
                self.own_alerts.push((show, receipt));
            }
            Given::TakeAway(gone) => gone.into_iter().for_each(|gone| self.takes_away(gone)),
            Given::DeleteTheOld { keys } => {
                self.cleared += 1;
                self.on_screen.clear();
                for key in keys {
                    self.delete(key);
                }
            }
            Given::StartOver => self.starts_over = true,
            Given::Question(question) if self.answers_by_hand => self.questions.push(question),
            Given::Question(question) => {
                let answer = self.answer(&question.ask);
                return Some(self.new_command(Kind::Answer(question.number, answer)));
            }
            other => panic!("the core says {other:?}"),
        }
        None
    }

    pub fn answer(&self, ask: &Ask) -> Answer {
        match (self.keystore, ask) {
            (Keystore::Works, Ask::UnwrapKeys(key)) => Answer::Key(turned(key)),
            (Keystore::Works, Ask::WrapKey(key)) => Answer::Key(turned(key)),
            (Keystore::HasForgotten, Ask::UnwrapKeys(_)) => Answer::Gone,
            // For a new key it makes a new one of its own.
            (Keystore::HasForgotten, Ask::WrapKey(key)) => Answer::Key(turned(key)),
            (Keystore::Fails, _) => Answer::Failed,
            (_, other) => unreachable!("{other:?} is answered elsewhere"),
        }
    }

    /// Only if the notification is still the one that the core means.
    fn takes_away(&mut self, Gone { tag, ticket }: Gone) {
        if self.keeps_tickets {
            return self.named_tickets.push((tag, ticket));
        }
        let is_it = (self.on_screen.get(&tag)).is_some_and(|its| its.ticket == Some(ticket));
        if is_it && let Some(its) = self.on_screen.remove(&tag) {
            self.taken_away.push((tag, its));
        }
    }

    fn count_open(&self) -> usize {
        let about_joining = self.sheets.len() + self.slow.len();
        let about_the_person = self.checks.len()
            + self.checks_for.len()
            + self.run_checks.len()
            + self.prompts.len()
            + self.adding_checks.len();
        about_joining
            + about_the_person
            + self.smaller.len()
            + self.androids_pages.len()
            + self.tap_signatures.len()
    }

    pub fn answer_about_a_key(&mut self, ask: &Ask) -> Answer {
        match ask {
            Ask::LookAtApprovalKey(_) | Ask::ApprovalKey { .. } if self.has_no_lock => {
                Answer::ApprovalKey(ApprovalKeyIs::NoScreenLock)
            }
            Ask::LookAtApprovalKey(key) if !self.approval_keys.contains(key) => {
                Answer::ApprovalKey(ApprovalKeyIs::Missing)
            }
            Ask::LookAtApprovalKey(name) => self.names_the_key(name),
            Ask::ApprovalKey {
                key: name,
                challenge,
            } => {
                if self.approval_keys.insert(name.clone()) {
                    self.keys_made += 1;
                    self.made.insert(name.clone(), (self.keys_made, *challenge));
                }
                self.names_the_key(name)
            }
            Ask::TapKey { .. } | Ask::SignByTap { .. } if self.instead_of_a_tap.is_some() => {
                self.instead_of_a_tap.clone().expect("it was just there")
            }
            Ask::TapKey {
                key: name,
                challenge,
            } => {
                self.keys_made += 1;
                self.tap_keys.insert(name.clone());
                self.made.insert(name.clone(), (self.keys_made, *challenge));
                self.names_the_key(name)
            }
            Ask::SignByTap { key, .. } if !self.tap_keys.contains(key) => Answer::Gone,
            Ask::SignByTap { message, .. }
                if self.instead_of_a_statement.is_some() && is_a_statement(message) =>
            {
                self.instead_of_a_statement
                    .clone()
                    .expect("it was just there")
            }
            Ask::SignByTap { key, message } => {
                self.tapped.push((self.public_half(key), message.clone()));
                Answer::Signed(self.sign(key, message))
            }
            Ask::NewProofKey { key, .. } if self.makes != MakesKeys::Never => {
                self.proof_keys.insert(key.clone());
                Answer::Proof(ProofAnswer::Chain(vec![key.clone().into_bytes()]))
            }
            Ask::Sign { key, .. } if self.proof_keys.contains(key) => {
                Answer::Proof(ProofAnswer::Signature(key.clone().into_bytes()))
            }
            Ask::Sign { .. } => Answer::Gone,
            Ask::DeleteKey(key) if !self.keeps_keys => {
                self.delete(key.clone());
                Answer::Deleted
            }
            _ => Answer::Failed,
        }
    }

    /// The certificates of the toy are a text that says what a computer looks for in them.
    fn names_the_key(&self, name: &str) -> Answer {
        let (number, challenge) = self.made.get(name).copied().unwrap_or((1, [0; 32]));
        let key = encoded(&key(number));
        let own = [b"for ".as_slice(), &challenge, &key[26..]].concat();
        let chain = vec![own, b"the root".to_vec()];
        Answer::ApprovalKey(ApprovalKeyIs::There { key, chain })
    }

    /// The person puts the finger on the sensor.
    /// The public half of the approval key with this name.
    pub fn public_half(&self, name: &str) -> Vec<u8> {
        let (number, _) = self.made[name];
        let point = key(number).verifying_key().to_encoded_point(false);
        point.as_bytes().to_vec()
    }

    pub fn sign(&self, name: &str, message: &[u8]) -> Vec<u8> {
        let (number, _) = self.made[name];
        let signature: Signature = key(number).sign(message);
        signature.to_der().as_bytes().to_vec()
    }

    fn delete(&mut self, key: String) {
        self.proof_keys.remove(&key);
        self.approval_keys.remove(&key);
        self.tap_keys.remove(&key);
        self.made.remove(&key);
        self.deleted.push(key);
    }

    fn draw(&mut self, batch: Batch) {
        *self.batches.entry(batch.view.clone()).or_default() += 1;
        match batch.content {
            Content::App(facts) => self.app = Some(*facts),
            Content::Home(rows, facts) => self.home.draw(rows, facts, batch.revision),
            Content::Bell(rows, facts) => self.bell.draw(rows, facts, batch.revision),
            Content::Filter(news) => self.filter.draw(news.rows, news.facts, batch.revision),
            Content::Fonso(news) => {
                let View::Fonso(fonso) = batch.view else {
                    panic!("the page of a Fonso comes as {:?}", batch.view);
                };
                self.draw_fonso(fonso, *news, batch.revision);
            }
            Content::Details(news) => {
                let View::Details(fonso) = batch.view else {
                    panic!("the history of a Fonso comes as {:?}", batch.view);
                };
                self.draw_details(fonso, *news, batch.revision);
            }
            Content::Rooms {
                rooms,
                facts,
                posts,
            } => {
                self.room_list.draw(rooms, facts, batch.revision);
                self.rooms = posts;
            }
            Content::Room(news) => {
                let View::Room(room) = batch.view else {
                    panic!("a room comes as {:?}", batch.view);
                };
                let is_whole = matches!(news.rows, ListChange::Fresh(_));
                let last = self.room.take().filter(|page| page.room == room);
                let mut page = last.unwrap_or_else(|| {
                    assert!(is_whole, "another page begins with all of its rows");
                    RoomPage {
                        room,
                        rows: Page::default(),
                        links: BTreeMap::new(),
                        links_came: 0,
                    }
                });
                if is_whole {
                    page.links.clear();
                }
                page.rows.draw(news.rows, news.facts, batch.revision);
                self.drawn_rooms.push(page.clone());
                self.room = Some(page);
            }
            Content::RoomLinks(news) => {
                let page = self.room.as_mut().expect("the links come after their rows");
                assert_eq!(View::Room(page.room.clone()), batch.view);
                page.links_came += 1;
                for post in news.posts {
                    assert_ne!(page.links.get(&post.row), Some(&post), "nothing is new");
                    page.links.insert(post.row.clone(), post);
                }
            }
            Content::Question(number, page) => self.question = Some((number, *page)),
            Content::Approval {
                number,
                opened,
                page,
                face,
                text,
                ..
            } => {
                let last = self.approval.as_ref().filter(|(last, _)| *last == number);
                let before = self.approval_opened.replace(opened.clone());
                assert!(
                    last.is_none() || before == Some(opened),
                    "a page says something else about its opening"
                );
                if let Some(text) = text {
                    self.texts_given += 1;
                    self.text = Some(text);
                }
                let named = page.text.as_ref().map(|text| text.is);
                let named = named.and_then(|is| match is {
                    TextIs::Here { text, .. } => Some(text),
                    _ => None,
                });
                self.text.take_if(|text| Some(text.number) != named);
                let has = self.text.as_ref().map(|text| text.number);
                assert_eq!(has, named, "the page names a text that never came");
                self.approval = Some((number, *page));
                self.approval_face = face;
            }
            Content::Notes(news) => NotesPage::draw(&mut self.notes, *news),
            Content::Version(page) => self.version = Some(*page),
            Content::Document(news) => DocumentPage::draw(&mut self.document, *news),
            Content::Account(facts) => self.account = Some(*facts),
            Content::Chat(number, batch) => self.draw_chat(number, *batch),
            Content::ChatPictures(number, rows) => {
                let page = self.chat.as_mut().filter(|page| page.number == number);
                let page = page.expect("the pictures come after their page");
                for row in rows {
                    assert!(
                        page.rows.iter().any(|its| its.key == row.row),
                        "a row of it"
                    );
                    page.pictures.insert(row.row, row.pictures);
                }
            }
            Content::ChatFaces(number, faces) => {
                let page = self.chat.as_mut().filter(|page| page.number == number);
                let page = page.expect("the faces come after their page");
                let named = page.facts.fonsos.iter().map(|its| its.id.as_str());
                assert!(faces.iter().map(|(id, _)| id.as_str()).eq(named));
                assert_ne!(page.faces, faces, "nothing of it is new");
                page.faces = faces;
            }
            Content::ChatLinks(number, news) => {
                let page = self.chat.as_mut().filter(|page| page.number == number);
                let page = page.expect("the links come after their page");
                if page.links_of.as_ref() != Some(&news.chat) {
                    page.links.clear();
                    page.links_of = Some(news.chat);
                }
                page.links_came += 1;
                for (target, opens) in news.links {
                    assert!(!matches!(target, Target::Web { .. } | Target::Nothing));
                    page.links.retain(|(its, _)| *its != target);
                    page.links.push((target, opens));
                }
            }
            Content::Commands(number, page) => self.commands = Some((number, *page)),
            Content::Step(news) => StepPage::draw(&mut self.step, *news),
            Content::Search(news) => SearchPage::draw(&mut self.search, *news),
            Content::Permissions(number, facts) => self.permissions = Some((number, *facts)),
            Content::Share(facts) => self.share = Some(*facts),
            Content::Fields(fields) => self.fields = *fields,
            Content::Record(record) => self.record = Some(*record),
            Content::Storage(storage) => self.storage = Some(*storage),
            Content::Calls(calls) => self.calls_facts = *calls,
            Content::Shortcuts(shortcuts) => self.shortcuts = Some(shortcuts),
            Content::Feature { .. } => unreachable!("no feature has a page"),
        }
    }

    fn draw_chat(&mut self, number: PageNumber, batch: phone_chat::Batch) {
        let last = self.chat.take().filter(|page| page.number == number);
        let mut page = last.unwrap_or_else(|| {
            assert!(batch.is_new, "another opening begins with a whole page");
            ChatPage {
                number,
                ..ChatPage::default()
            }
        });
        if batch.is_new {
            page.rows.clear();
            page.faces.clear();
            page.links.clear();
        }
        phone_chat::apply(&mut page.rows, &batch.changes).expect("it leads on");
        page.facts = batch.facts.clone();
        page.has_more = batch.has_more;
        page.batches.push(batch);
        self.chat = Some(page);
    }

    fn draw_details(&mut self, fonso: FonsoId, news: DetailsNews, revision: u64) {
        let is_whole = matches!(news.work, ListChange::Fresh(_));
        if let ListChange::Changes(steps) = &news.work {
            self.last_steps = steps.len();
        }
        let last = self.details.take().filter(|page| page.fonso == fonso);
        let mut page = last.unwrap_or_else(|| {
            assert!(is_whole, "another page begins with all of its rows");
            DetailsPage {
                fonso,
                work: Page::default(),
                open: Page::default(),
                closed: Page::default(),
                timeline: Page::default(),
            }
        });
        page.work.draw(news.work, news.facts, revision);
        page.open.draw(news.open, (), revision);
        page.closed.draw(news.closed, (), revision);
        page.timeline.draw(news.timeline, (), revision);
        self.drawn_details.push(page.clone());
        self.details = Some(page);
    }

    fn draw_fonso(&mut self, fonso: FonsoId, news: FonsoNews, revision: u64) {
        let is_whole = matches!(news.lanes, ListChange::Fresh(_));
        assert_eq!(is_whole, matches!(news.needs, ListChange::Fresh(_)));
        let last = self.fonso.take().filter(|page| page.fonso == fonso);
        let mut page = last.unwrap_or_else(|| {
            assert!(is_whole, "another page begins with all of its rows");
            FonsoPage {
                fonso,
                needs: Page::default(),
                lanes: Page::default(),
            }
        });
        page.needs.draw(news.needs, (), revision);
        page.lanes.draw(news.lanes, news.facts, revision);
        self.drawn.push(page.clone());
        self.fonso = Some(page);
    }
}
