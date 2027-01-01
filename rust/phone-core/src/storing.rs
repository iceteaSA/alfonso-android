//! The thread that waits for the storage, so that nobody else has to.
//!
//! It does one job after the other in the order in which the work loop has given them. When the loop has ended, it
//! finishes what it has got: a draft that the person has written isn't lost because something else has panicked.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use chat_outbox::{FileId, MessageId, Record, WriteId};
use phone_alerts::{
    Acknowledgement, Action, Alerts, Gone, KeysRefused, List, RoomRead, SeenNotices, SenderKeys,
    SenderSecret, Unsent, Waiting,
};
use phone_changes::{Card, Kind};
use phone_devices::checklist::{ReadReply, ReadRequest, ReadValue, SaveRequest, SaveTicket};
use phone_devices::{KeptDeletion, Mark, Member, PhoneRegistration, Private};
use phone_feature::DepositSecret;
use phone_join::{Address, Record as SignIn};
use phone_notes::{Document, ReviewId, WriteId as NotesWriteId};
use phone_pictures::{Color, Event, Fingerprint, FoundFile, FoundGenome, Genome};
use phone_question::HalfWritten;
use phone_store::{
    AnswerPhotos, Cache, CachePart, CacheSizes, CacheStart, Draft, Error, ExactPairing, Field,
    FileChange, FileOwner, ForSent, KeptCallEnd, KeptCards, KeptChat, KeptFile, KeptHire,
    KeptMessage, KeptNotes, KeptOfFeature, KeptReview, KeptRun, KeptShare, KeyState, Known,
    LibraryStore, LossMark, Membership, NewCommand, NewRun, OpenKey, Opened, Opening, OutboxChange,
    OwedThing, PairingBinding, PutAside, SealedOfFeature, Seals, Sent, SentFile, SharedFile,
    SignedRecords, Standing, Start as Started, TapKey, Unfinished, VaultAnswer, VaultCard, Words,
    Written, WrittenWords, Zeroizing, open, sort,
};
use phone_views::{
    ApprovalKey, BellOrder, ComputerKey, FonsoId, Input, KeptBoard, KeptRoom, Millis, Part,
    QuestionId, Saved, SavedMemory, StoreAction, Whereabouts, WholeList,
};
use phone_voice::RecordingId;
use phone_wire::VaultReply;

use crate::alerts::{
    AboutStopped, Found as FoundAlerts, From, KeysLooked, KeysSaid, ListNow, SecretsPut, Stopped,
    ToSay,
};
use crate::calling::{
    self,
    storing::{CallJob, CallStored},
};
use crate::chatting::{self, ChatJob, ChatStored};
use crate::clock::{AgeClock, Clock};
use crate::commanding::looking::what_became_of;
use crate::devices::{approval_key_of, tap_key_of};
use crate::documents::{self, folder::Shelf};
use crate::doing::Number;
use crate::doing::files::line_of;
use crate::doing::photos::OnPhoto;
use crate::features::{self, FeatureJob, FeatureStored};
use crate::joining::{StillOpen, WhySignedOut, signed_out};
use crate::kotlin::{CommandId, Computers, Config};
use crate::left::Left;
use crate::pictures::folder::Folder;
use crate::replies::text_of;
use crate::sharing::ShareNumber;
use crate::storage_page::Round;
use crate::voicing::{
    self,
    storing::{FoundVoice, VoiceJob, VoiceStored},
};

/// So many empty pages of 4 KB are given back at once. A slow phone needs some hundredths of a second for them, and somebody who opens a chat
/// waits no longer than that.
const PAGES_AT_ONCE: u32 = 256;

/// Something for the storage.
pub(crate) enum Job {
    /// Open the folder, or open it again.
    Open,
    NoteAge,
    /// Take the key that Android has unwrapped.
    Unlock(Zeroizing<Vec<u8>>),
    /// Make a key for a store that has none.
    NewKey,
    /// Keep the new key as Android has wrapped it.
    KeepKey(Zeroizing<Vec<u8>>),
    /// Begin a new `sent.db`, because nobody can open the secrets of this one any more.
    KeyIsGone,
    /// What the pages want written. When a computer has to be forgotten, also where everything was then.
    Write(Vec<StoreAction>, Option<Whereabouts>),
    /// What a command wants written before its reply.
    ForCommand(CommandId, Wish),
    /// Look whether the photo that the person has added beside an answer or a question back is in the folder, whole.
    LookAtPhoto(OnPhoto, SentFile),
    /// Read what computers have last said about what may be done there without asking.
    ReadPermissions,
    /// Keep that of these computers. What fails isn't tried again: the next change writes it.
    KeepPermissions(Vec<(ComputerKey, Vec<u8>)>),
    /// Something about what the Fonsos' pictures are drawn from.
    Genome(GenomeJob),
    /// Write a line that says that this command of the person begins. Only then its first byte may leave for the computer.
    StartCommand {
        id: CommandId,
        kind: &'static str,
        computer: Option<ComputerKey>,
        at: Millis,
        /// For a run of a command: what is kept of it in the same step.
        run: Option<OneRun>,
    },
    /// Something else has to be known of this run. If it isn't kept, nothing is written.
    ChangeRun(String, String),
    /// The person has seen how this run has ended.
    ForgetRun(String),
    /// Say what became of a run that the last core has sent, by what the client library has written down.
    LookAtRun(CommandId),
    /// Note in that line how the command has ended. It goes along with the next write.
    EndCommand(CommandId, Vec<u8>, Millis),
    /// What the line of a command says that was given again.
    LookUp(CommandId),
    /// What the outbox wants written, whole or not at all.
    Outbox(WriteId, Vec<OfMessage>),
    /// What is known of the uploads of files, whole or not at all.
    Files(chat_files::Write),
    /// Read the words and the files that stand in a field.
    ReadDraft(CommandId, Field),
    /// Read which files stand in a share.
    ReadShare(CommandId, ShareNumber),
    /// Delete the files in the folder that belong to nobody any more.
    ClearUp,
    /// Read what is half written of the answer to this question.
    ReadAnswer(QuestionId),
    /// Keep what is half written of the answer to this question and the lines of its photos, or delete them.
    KeepAnswer(QuestionId, Option<Half>),
    /// Read what is kept of the notes on this document.
    ReadNotes(Document),
    /// Keep something of the notes on this document.
    KeepNotes(Document, NotesWriteId, KeptOf),
    /// Read what is kept of this review, whatever document it's on.
    ReadReview(ReviewId),
    /// Note something that is owed. It goes along with the next write.
    Owe(OwedThing),
    /// Note that this isn't owed any more. It goes along with the next write.
    NotOwed(ComputerKey, String),
    /// Something about a chat that was open.
    Chat(ChatJob),
    /// Something about what the person has said.
    Voice(VoiceJob),
    /// Something that a feature keeps.
    Feature(FeatureJob),
    /// The end of a call.
    Call(CallJob),
    /// Write what still waits for a write.
    Tidy,
    /// Delete these parts of `cache.db`, and then say how much each part of it holds and how much the files take that wait to be sent.
    Count(Round, Vec<CachePart>),
    /// The app has left the front: make the next start quick.
    Shorten,
    /// Keep an open sign-in, sealed, until this time of day at most. The browser opens only when it's there.
    KeepSignIn(SignIn, Millis),
    /// There is no open sign-in any more.
    ForgetSignIn,
    /// Keep the address with which the person has signed in to this account, sealed, or forget the last one.
    KeepAddress(String, Option<Address>),
    /// Say with which address the person has signed in to the account that the phone belongs to.
    AccountAddress,
    /// Keep the name that the person has given the phone.
    KeepPhoneName(String),
    KeepPreferredPhoneName(String),
    /// Keep how much a chat shows, for this account. It names the Fonso, or all transcripts of works together.
    KeepChatLevel(String, &'static str),
    KeepSeenFailure(FonsoId, Millis),
    /// A computer has seen the pairing code with this digest, so it's used up.
    UseCode([u8; 32], Millis),
    /// Say by which fingerprint computers name this phone.
    OwnDevice,
    /// Check if the exact pairing still needs evidence before asking the computer for it.
    CheckPairingBinding(From, ExactPairing),
    /// Remember a remote id for the exact pairing that was asked.
    KeepPairingBinding(ExactPairing, String),
    /// Say the public half of the phone's key for deposits.
    DepositKey,
    /// Say its private half, for the feature that has ordered it with this number.
    DepositSecret(u64),
    /// Keep a yes that goes to a vault, sealed. Only then its first byte may leave.
    KeepYes {
        command: CommandId,
        card: VaultCard,
        vault: ComputerKey,
        content: Zeroizing<Vec<u8>>,
    },
    /// Delete the line of the yes to this card, together with everything that waits for a write.
    ForgetYes(Card, VaultCard),
    /// Keep signed records for this computer under this key, sealed. Only then their first byte may leave.
    KeepRecords(ComputerKey, String, Zeroizing<Vec<u8>>),
    /// Delete the line of signed records. One that stays only makes the next start send them once more.
    ForgetRecords(ComputerKey, String),
    /// Keep the line of a hire, sealed, and delete the line of the one whose place it takes, in one write. Only then its first byte may
    /// leave, if `command` waits for that.
    KeepHire {
        command: Option<CommandId>,
        key: String,
        computer: ComputerKey,
        content: Zeroizing<Vec<u8>>,
        instead_of: Option<String>,
    },
    /// Delete the line of the hire with this key.
    ForgetHire(String),
    /// Say what the rules for new devices have to know of this phone.
    Member,
    /// Keep the registration of the approval key.
    KeepRegistration(Box<PhoneRegistration>),
    /// The approval key isn't registered any more.
    ForgetRegistration,
    /// Keep the deletion of the account that waits, sealed, or that none waits any more.
    KeepDeletion(Option<Box<KeptDeletion>>),
    /// Keep the open sign-in for the deletion of the account, sealed, or that none is open any more. Answered with
    /// [`Stored::AskingKept`].
    KeepAsking(Option<SignIn>),
    /// Android may have a second key for approvals from now on, and nobody has introduced it. Only then it's asked to make one.
    MayHaveATapKey,
    /// Keep that key with what the approval key has signed for it.
    KeepTapKey(Box<TapKey>),
    /// Android has no such key any more.
    ForgetTapKey,
    /// These are the computers that are paired, each with the number of its pairing. The file of the alerts forgets all others.
    OnlyThesePaired(Vec<(ComputerKey, i64)>),
    /// Look whether the file of the alerts has the phone's own keys, and, with `true`, whether the key of that file is open here.
    LookAtPhoneKeys(bool),
    /// Take the key of that file, which Android has opened.
    OpenFileKey(Zeroizing<Vec<u8>>),
    /// Android doesn't have the key any more that opens it. Make a new one.
    FileKeyIsGone,
    /// It can't be opened now. Whatever has waited for it is thrown away.
    FileKeyStaysShut,
    /// Put the secrets of a computer into that file. This is the answer of its vault, as it came.
    PutSecrets(From, Zeroizing<Vec<u8>>),
    /// Put the phone's own keys into the file of the alerts, sealed with the new key, which Android has wrapped like this.
    PutPhoneKeys(Zeroizing<Vec<u8>>),
    /// Put the keys of a computer into the file of the alerts, and read them back.
    PutSenderKeys(KeysSaid),
    /// Read what the phone has for this computer by now.
    LookWhatToAcknowledge {
        from: From,
        takes_secret_ids: bool,
        /// Whether to wait for the key of the file if there are secrets. If not, they aren't named.
        may_wait: bool,
    },
    /// The computer seals to this key of the phone from now on, and with these secrets and no others.
    WasTaken {
        computer: ComputerKey,
        pairing: i64,
        seal_key: Option<String>,
        /// `None` when the acknowledgement had none.
        secret_ids: Option<Vec<(String, String)>>,
    },
    /// Say which of the alerts with these tags are over, by what these lists have.
    FindOldAlerts(Vec<((Number, Part), ListNow)>, Vec<String>),
    /// Say which of the alerts with these tags belong to a computer that isn't paired any more.
    FindForgottenAlerts(Vec<String>),
    /// Say which alerts are about posts that the person has read on this phone.
    FindAlertsOfReadRooms(Vec<RoomRead>),
    /// Say which alerts are about notices that don't wait any more, by a list that the person has on the screen.
    FindAlertsOfSeenNotices(SeenNotices),
    /// Say which alerts are about this approval. The person has it on the screen.
    FindAlertsOfTheApproval(ApprovalKey),
    /// Say which alerts of the account itself have come before this moment.
    FindAlertsOfTheAccount(Millis),
    /// The same about the additions of other devices.
    FindAlertsOfAdditions(Millis),
    /// These messages have stopped for good. Make the alerts for those that nobody was told of, and say which are over.
    AlertOfStopped(Stopped),
    /// Note for the alerts which file has the finished picture of a Fonso, and which files are gone.
    NoteFaces(Vec<(FonsoId, String)>, Vec<String>),
    /// Name the keys of the proof that Android may delete.
    KeysToDelete,
    /// Android doesn't have this key any more.
    KeyIsDeleted(String),
    /// Say what isn't finished: before a computer is removed, and before the phone signs out.
    /// For a computer also whether its addition to the account can still be taken back: the account, and the computer.
    LookAtTheRest(
        u64,
        Vec<(QuestionId, CommandId)>,
        Option<(String, ComputerKey)>,
    ),
    /// End the pairing with this computer. The words for what is on another paired one stay.
    Unpair(
        ExactPairing,
        Whereabouts,
        bool,
        Option<crate::adding::AdditionWish>,
    ),
    /// The same for one computer, with a mark of what the phone keeps for it. The answer has the same number.
    LookAtLosses(u64, ExactPairing, Vec<(QuestionId, CommandId)>),
    /// Removes this pairing, if it's still the same and holds what the mark stands for. The computer hears nothing of it.
    UnpairReviewed(ExactPairing, Whereabouts, LossMark),
    ReadChecklists(ReadRequest),
    SaveChecklists(SaveRequest),
    Adding(
        crate::AddingScope,
        crate::AddingTicket,
        crate::adding::StoreOrder,
    ),
    /// Read what a background job could still tell removed computers.
    DepartureReadiness,
    /// Put a new, empty store in the place of this one. Everybody else who uses it has to be gone. With the reason and what was
    /// open, for the note that the person reads afterwards.
    StartOver(WhySignedOut, StillOpen),
}

/// Something about a genome in `cache.db`.
///
/// What fails isn't tried again. A genome that isn't there is fetched from a computer once more when it's needed.
pub(crate) enum GenomeJob {
    /// Answered with [`Event::GenomeRead`]. A picture waits for it.
    Read(Fingerprint),
    /// A job of its own, so that nobody waits for this writing in order to read.
    WasUsed(Fingerprint),
    /// Answered with [`Event::GenomeKept`].
    Keep(Fingerprint, Genome),
    Color(Fingerprint, Color),
    Delete(Fingerprint),
}

/// What is kept of a run of a command.
pub(crate) struct OneRun {
    pub record: String,
    /// The other runs that may still send something to the same computer.
    pub others: Vec<String>,
}

/// A half-written answer.
#[derive(Clone)]
pub(crate) struct Half {
    pub computer: ComputerKey,
    pub content: HalfWritten,
    pub at: Millis,
    /// The photos beside the answer, and those beside the question back.
    pub photos: (Vec<SentFile>, Vec<SentFile>),
    /// The recordings whose words stand in it.
    pub recordings: Vec<RecordingId>,
}

/// One write about the notes on a document.
pub(crate) enum KeptOf {
    /// What the person has written and what isn't sent. `None` when nothing is.
    Written(Option<KeptNotes>),
    /// The last state of a review. Without a record it's deleted.
    Review {
        review: String,
        computer: ComputerKey,
        record: Option<Vec<u8>>,
    },
}

/// What is kept of the notes on a document.
pub(crate) struct NotesFound {
    pub written: Option<KeptNotes>,
    /// The records of its reviews.
    pub reviews: Vec<Vec<u8>>,
}

/// One change of what is kept of a message, with what the outbox doesn't know: the field that its words come from.
pub(crate) enum OfMessage {
    Begin {
        id: MessageId,
        record: Record,
        field: Option<Field>,
        /// The edition of the field that the person has seen.
        edition: u32,
        text: Arc<str>,
        files: Vec<FileId>,
        /// The message that it takes the place of.
        from: Option<MessageId>,
        at: Millis,
    },
    TakeIn {
        id: MessageId,
        brought: MessageId,
        record: Record,
        files: Vec<FileId>,
    },
    /// The same for a message that is one of a share. The share keeps its files until [`IsShared`](Self::IsShared).
    BeginShared {
        id: MessageId,
        record: Record,
        share: String,
        files: Vec<SharedLine>,
        /// To whom it is, by the field for it. The draft that stands there stays as it is.
        to: Field,
        at: Millis,
    },
    /// All messages of this share are in the same write.
    IsShared {
        share: String,
        sent: String,
        at: Millis,
    },
    Keep(MessageId, Record),
    /// Only the id is left, and the files go.
    Bare(MessageId, Record),
    HandBack {
        id: MessageId,
        record: Record,
        field: Field,
        computer: ComputerKey,
        text: Arc<str>,
        /// For a post: the one that it answers.
        answers: Option<u64>,
        /// For a post: it's urgent.
        urgent: bool,
        at: Millis,
    },
    Forget(MessageId),
}

/// A file of a share as one of its messages gets it.
#[derive(Clone)]
pub(crate) struct SharedLine {
    /// Its id in the share.
    pub staged: FileId,
    /// Its id in the message.
    pub id: FileId,
    pub name: String,
}

/// The files that a change names, for [`OfMessage::as_change`], which can only borrow them.
#[derive(Default)]
struct FilesOf<'a> {
    ids: Vec<&'a str>,
    shared: Vec<SharedFile<'a>>,
}

impl OfMessage {
    fn files(&self) -> FilesOf<'_> {
        let mut its = FilesOf::default();
        match self {
            Self::Begin { files, .. } | Self::TakeIn { files, .. } => {
                its.ids = files.iter().map(FileId::as_str).collect();
            }
            Self::BeginShared { files, .. } => {
                let lines = files.iter().map(|line| SharedFile {
                    staged: line.staged.as_str(),
                    id: line.id.as_str(),
                    name: &line.name,
                });
                its.shared = lines.collect();
            }
            _ => {}
        }
        its
    }

    fn as_change<'a>(&'a self, files: &'a FilesOf<'a>) -> OutboxChange<'a> {
        match self {
            Self::Begin {
                id,
                record,
                field,
                edition,
                text,
                from,
                at,
                ..
            } => OutboxChange::Begin {
                id: id.as_str(),
                record: record.bytes(),
                field: field.as_ref(),
                edition: *edition,
                text,
                files: &files.ids,
                from: from.as_ref().map(MessageId::as_str),
                written: field.as_ref().map(|to| Written { to, at: *at }),
            },
            Self::TakeIn {
                id,
                brought,
                record,
                ..
            } => OutboxChange::TakeIn {
                id: id.as_str(),
                brought: brought.as_str(),
                record: record.bytes(),
                files: &files.ids,
            },
            Self::BeginShared {
                id,
                record,
                share,
                to,
                at,
                ..
            } => OutboxChange::BeginShared {
                id: id.as_str(),
                record: record.bytes(),
                share,
                files: &files.shared,
                written: Written { to, at: *at },
            },
            Self::IsShared { share, sent, at } => OutboxChange::IsShared {
                share,
                sent,
                at: *at,
            },
            Self::Bare(id, record) => OutboxChange::Bare {
                id: id.as_str(),
                record: record.bytes(),
            },
            Self::Keep(id, record) => OutboxChange::Keep {
                id: id.as_str(),
                record: record.bytes(),
            },
            Self::HandBack {
                id,
                record,
                field,
                computer,
                text,
                answers,
                urgent,
                at,
            } => OutboxChange::HandBack {
                id: id.as_str(),
                record: record.bytes(),
                field,
                computer,
                text,
                answers: *answers,
                urgent: *urgent,
                at: *at,
            },
            Self::Forget(id) => OutboxChange::Forget { id: id.as_str() },
        }
    }
}

/// What a command wants written.
pub(crate) enum Wish {
    BellOrder(BellOrder),
    /// Whether the bell lists this computer when it doesn't answer.
    AlertsOf(ComputerKey, bool),
    Draft(Field, ComputerKey, Draft),
    AddFile(Field, ComputerKey, SentFile, Millis),
    RemoveFile(Field, FileId),
    Stage(ShareNumber, SentFile, Millis),
    Unstage(ShareNumber),
    /// The person has read what was lost.
    ForgetLost,
}

/// What became of a job.
pub(crate) enum Stored {
    Adding(crate::AddingTicket, crate::adding::StoreReport),
    Opened(Result<Box<Start>, Error>),
    Unlocked(Result<Box<Unlocked>, Error>),
    /// The key is the right one, and the account can't be opened with it. The file was put aside, if that was possible.
    Unreadable(Seals, Result<PutAside, Error>),
    NewKey(Result<Zeroizing<Vec<u8>>, Error>),
    KeyKept(Result<Box<Unlocked>, Error>),
    Replaced(Result<PutAside, Error>),
    /// Told after a failure, and after the first success behind one. A write that goes well is no news.
    Written(Result<(), Error>),
    ForCommand(CommandId, Wish, Result<(), Error>),
    /// What was kept of the permissions. Empty when it couldn't be read: then every computer is asked for its whole list.
    PermissionsRead(Vec<(ComputerKey, Vec<u8>)>),
    /// Nobody but the record has to know it, because the person has lost nothing.
    PermissionsNotKept(Error),
    PairingBindingNotKept(Error),
    PairingBindingKept,
    /// What became of a [`GenomeJob`], if there is anything to say.
    Genome(Option<Event>, Option<Error>),
    Started(CommandId, Result<Started, Error>),
    LookedUp(CommandId, Result<Option<Known>, Error>),
    /// `None` as long as the client library doesn't know it.
    RunLookedAt(CommandId, Result<Option<phone_commands::RunEnd>, Error>),
    Outbox(WriteId, Result<AfterOutbox, Error>),
    Files(chat_files::WriteId, Result<(), Error>),
    DraftRead(
        CommandId,
        Field,
        Result<(Option<Draft>, Vec<SentFile>), Error>,
    ),
    ShareRead(CommandId, ShareNumber, Result<Vec<SentFile>, Error>),
    /// The file that this command has named isn't in the folder, or isn't whole.
    NoSuchFile(CommandId),
    /// This photo is whole.
    PhotoIsThere(OnPhoto),
    AnswerRead(QuestionId, Result<Option<HalfWritten>, Error>),
    AnswerKept(QuestionId, Result<(), Error>),
    NotesRead(Document, Result<NotesFound, Error>),
    NotesKept(Document, NotesWriteId, Result<(), Error>),
    ReviewRead(ReviewId, Result<Option<KeptReview>, Error>),
    /// What became of a [`ChatJob`], if there is anything to say.
    Chat(ChatStored),
    /// The same for a [`VoiceJob`].
    Voice(VoiceStored),
    /// These words of a field were kept, and these recordings still have words in it.
    DraftKept(CommandId, Field, Draft, Result<Vec<RecordingId>, Error>),
    /// What became of a [`FeatureJob`], if there is anything to say.
    Feature(FeatureStored),
    /// The same for a [`CallJob`].
    Call(CallStored),
    /// Told only after a failure.
    NotTidied(Error),
    Counted(Counted),
    /// The open sign-in is kept or forgotten.
    SignInKept(Result<(), Error>),
    OwnDevice(Option<String>),
    PairingBindingChecked(From, ExactPairing, Result<PairingBinding, Error>),
    /// Also `None` when it couldn't be read.
    AccountAddress(Option<Address>),
    /// It's written down that Android may have a second key.
    MayHaveATapKey(Result<(), Error>),
    TapKeyKept(Result<(), Error>),
    DepositKey(Option<[u8; 32]>),
    /// Also `None` when it couldn't be read.
    DepositSecret(u64, Option<DepositSecret>),
    /// `false` if there was a line for its card already.
    YesKept(CommandId, Result<bool, Error>),
    YesForgotten(Card, Result<(), Error>),
    RecordsKept(ComputerKey, String, Result<(), Error>),
    HireKept(CommandId, Result<(), Error>),
    /// `None` when the phone has no keys of its own yet.
    Member(Result<Option<Own>, Error>),
    /// The open sign-in for the deletion of the account is kept or forgotten.
    AskingKept(Result<(), Error>),
    KeysToDelete(Vec<String>),
    RestRead(u64, Result<Rest, Error>),
    LossesRead(u64, Result<(Rest, LossMark), Error>),
    UnpairedAfterRemoval(ExactPairing, Result<Unpaired, Error>),
    ChecklistsRead(ReadReply),
    ChecklistsSaved(SaveTicket, Result<(), Error>),
    RegistrationKept(Result<(), Error>),
    Unpaired(Result<Unpaired, Error>),
    DepartureReadiness(Option<Millis>),
    PhoneKeysLookedAt(Result<KeysLooked, Error>),
    PhoneKeysPut(Result<(), Error>),
    /// With whether the computer takes the ids of secrets, and what it may hear without them.
    SenderKeysPut(From, bool, Result<Option<Acknowledgement>, KeysRefused>),
    SecretsPut(From, Result<SecretsPut, Error>),
    ToAcknowledge(From, Result<ToSay, Error>),
    OldAlerts(Result<FoundAlerts, Error>),
    /// These alerts have to go from the screen.
    AlertsOver(Result<Vec<Gone>, Error>),
    /// The alerts for messages that have stopped.
    StoppedTold(Result<AboutStopped, Error>),
    /// With the names of all keys that Android had for the old store, the approval key among them.
    StartedOver(Result<Vec<String>, Error>),
}

/// What the storage says about a [`Job::Count`].
pub(crate) struct Counted {
    pub round: Round,
    /// Whether everything was deleted that had to be.
    pub cleared: Result<(), Error>,
    pub cache: Option<CacheSizes>,
    /// The files of messages, drafts and shares, and the recordings.
    pub waiting: Option<u64>,
}

/// What the outbox's write has made that only the storage knows.
#[derive(Default)]
pub(crate) struct AfterOutbox {
    /// All files that a field has now, when words have gone back to it.
    pub in_field: Vec<SentFile>,
    /// To whom the person has last written, when they have just written to somebody.
    pub written_to: Option<Vec<Field>>,
    /// The field to which words have gone back, with its edition now.
    pub edition: Option<(Field, u32)>,
    /// The fields whose words have gone with a message.
    pub sent_from: Vec<Field>,
    /// All messages with spoken words, when one was begun.
    pub spoken: Option<Vec<String>>,
}

impl Stored {
    /// Whether the storage has just written something that would be lost with a computer.
    pub fn is_about_what_the_person_wrote(&self) -> bool {
        matches!(
            self,
            Self::ForCommand(..)
                | Self::Started(..)
                | Self::Outbox(..)
                | Self::Files(..)
                | Self::AnswerKept(..)
                | Self::NotesKept(..)
                | Self::DraftKept(..)
                | Self::YesKept(..)
                | Self::YesForgotten(..)
                | Self::RecordsKept(..)
                | Self::HireKept(..)
                | Self::Voice(..)
        )
    }
}

/// How a pairing ends.
enum Unpairs<'a> {
    /// The computer may hear that this phone has left.
    AndTellsIt,
    Quietly,
    /// Quietly, and only when the phone keeps nothing else for the computer than this mark stands for.
    IfReviewed(&'a LossMark),
}

/// A computer was removed.
pub(crate) struct Unpaired {
    /// Who is still paired.
    pub membership: Membership,
    /// Its alerts that may be on the screen.
    pub alerts: Result<Vec<Gone>, Error>,
    pub departure_until: Option<Millis>,
}

/// What isn't finished, as far as the storage knows it. The posts are in the outbox.
#[derive(Default)]
pub(crate) struct Rest {
    /// Commands without a reply.
    pub changes: Vec<Unfinished>,
    pub words: Vec<WrittenWords>,
    /// How many files each draft has.
    pub files: HashMap<Field, usize>,
    /// The request by which this phone has added the computer to the account, as long as it's watched.
    pub addition: Option<String>,
}

/// This phone in its account.
pub(crate) struct Own {
    /// For the rules about new devices.
    pub member: Member,
    /// The account's id. Without it, nothing can be asked for in its name.
    pub account: Option<String>,
    /// The sign-in for the deletion of the account that was open when the last core ended.
    pub asking: Option<SignIn>,
}

/// What there is as soon as the secrets can be read.
pub(crate) struct Unlocked {
    /// For the driver, and for nobody else.
    pub library: Arc<LibraryStore>,
    /// The sign-in that was open when the last core ended.
    pub sign_in: Option<SignIn>,
    /// The name that the person has given the phone.
    pub phone_name: Option<String>,
    pub preferred_phone_name: Option<String>,
    pub own_device: Option<String>,
    /// See [`AppFacts::account_address`](crate::AppFacts::account_address).
    pub account_address: Option<Address>,
    /// For the rules about new devices and the deletion of the account, if the phone belongs to one.
    pub own: Option<Own>,
    /// Keys of the proof that Android hadn't deleted by then.
    pub keys_to_delete: Vec<String>,
    /// Every yes that was on its way to a vault when the last core ended.
    pub yeses: Vec<VaultAnswer>,
    /// Everything signed on the page of the permissions that was on its way then.
    pub records: Vec<SignedRecords>,
    /// Every hire whose key is still needed.
    pub hires: Vec<KeptHire>,
    /// What the features have kept sealed.
    pub sealed: Vec<SealedOfFeature>,
    /// The second key for approvals, if the first one has introduced it.
    pub tap_key: Option<TapKey>,
}

/// What an opened store has kept.
pub(crate) struct Start {
    pub file_name: String,
    pub saved: Saved,
    pub restored: Vec<Input>,
    pub put_aside: Option<PutAside>,
    /// The note of the last signing out.
    pub signed_out: Option<String>,
    pub membership: Membership,
    pub cache_start: CacheStart,
    pub key: KeyState,
    /// What the pictures are drawn from, without the bytes, and the finished pictures.
    pub genomes: Vec<FoundGenome>,
    /// The chats that are kept, without their bytes.
    pub chats: Vec<KeptChat>,
    pub chat_levels: Vec<(String, String)>,
    pub seen_failures: Vec<(String, Millis)>,
    /// The cards for the calls in them, without their bytes, too.
    pub cards: KeptCards,
    pub pictures: Vec<FoundFile>,
    /// What the features have kept for longer than a version of the app.
    pub features: Vec<KeptOfFeature>,
    pub sent: Found,
}

/// What the person has sent before the start, and what became of it.
#[derive(Default)]
pub(crate) struct Found {
    /// The lines of commands without a reply.
    pub lines: Vec<Unfinished>,
    /// What computers are owed, the oldest first.
    pub owed: Vec<OwedThing>,
    /// The messages and posts.
    pub outbox: Vec<KeptMessage>,
    /// The files of messages, drafts and shares.
    pub files: Vec<KeptFile>,
    /// What was shared from other apps.
    pub shares: Vec<KeptShare>,
    /// To whom the person has last written, the last one first.
    pub written_to: Vec<Field>,
    /// The unsent notes on documents.
    pub notes: Vec<KeptNotes>,
    /// The editions of all drafts.
    pub editions: Vec<(Field, u32)>,
    /// What the person has said.
    pub voice: FoundVoice,
    /// The runs of commands whose end the person hasn't seen.
    pub runs: Vec<KeptRun>,
    /// The ends of calls that computers still have to hear of.
    pub call_ends: Vec<KeptCallEnd>,
    /// The person has agreed to where their voice goes on a call.
    pub may_call: Vec<String>,
}

/// Does the jobs. It belongs to the thread of the storage.
pub(crate) struct Storing {
    folder: PathBuf,
    app_version: String,
    fresh_cache: bool,
    computers: Computers,
    clock: Arc<AgeClock>,
    kept_clock: Option<Millis>,
    pictures: Folder,
    left: Left,
    /// Android's cache folder, for the documents and the copies for other apps.
    cache_folder: PathBuf,
    /// Lends `cache.db` to the thread that has the folder of documents.
    shelf: Shelf,
    /// Where the files of messages lie.
    files: PathBuf,
    /// Where the recordings lie.
    recordings: PathBuf,
    open: Option<OpenStore>,
    /// A new key, until Android has wrapped it.
    new_key: Option<OpenKey>,
    /// What couldn't be written. The next write tries it again.
    unwritten: Unwritten,
    /// Where everything was when a computer among them was unpaired.
    whereabouts: Whereabouts,
    alerts: Arc<Alerts>,
    /// `sent.db` is a new file, and that of the alerts still has to go. Until then nothing may be put into it: it remembers higher
    /// numbers of pairings than the new one gives, and would refuse every answer for good.
    alerts_must_go: bool,
    /// A new key for the file of the alerts, until Android has wrapped it.
    alerts_key: Option<OpenKey>,
    /// The key of that file, as soon as somebody has needed it, beside its wrapped form. It's good only as long as the file has that one.
    file_key: Option<(Vec<u8>, OpenKey)>,
    /// The secrets that wait for it, each with where they come from.
    secrets: Vec<(From, Vec<SenderSecret>)>,
    /// Something that a feature keeps couldn't be written. A tap of its own comes behind such a thing only when it relies on it, so the
    /// next one mustn't leave.
    lost_of_a_feature: Option<Error>,
    /// `cache.db` may have empty pages that the phone could use.
    has_room_to_give: bool,
    /// What a test wants the storage to say instead of doing anything.
    pub fails: Option<Error>,
}

/// The open store. The driver has the library's part, too, as long as there is one.
struct OpenStore {
    sent: Arc<Sent>,
    cache: Arc<Cache>,
    library: Arc<LibraryStore>,
}

impl Storing {
    pub fn new(
        config: &Config,
        clock: Arc<AgeClock>,
        alerts: Arc<Alerts>,
        shelf: Shelf,
        left: Left,
    ) -> Self {
        Self {
            folder: config.folder.clone(),
            app_version: config.app_version.clone(),
            fresh_cache: config.fresh_cache,
            computers: config.computers,
            clock,
            kept_clock: None,
            pictures: Folder::below(&config.cache_folder, left.clone()),
            left,
            cache_folder: config.cache_folder.clone(),
            shelf,
            files: config.files_folder.clone(),
            recordings: config.voice_folder.clone(),
            open: None,
            new_key: None,
            unwritten: Unwritten::default(),
            whereabouts: Whereabouts::default(),
            alerts,
            alerts_must_go: false,
            alerts_key: None,
            file_key: None,
            secrets: Vec::new(),
            lost_of_a_feature: None,
            has_room_to_give: false,
            fails: None,
        }
    }

    pub fn work(&mut self, job: Job) -> Option<Stored> {
        if matches!(
            job,
            Job::NoteAge
                | Job::Owe(_)
                | Job::KeepHire { .. }
                | Job::Call(CallJob::Keep(..))
                | Job::Voice(VoiceJob::Write(_))
                | Job::Feature(FeatureJob::KeepLasting(_) | FeatureJob::KeepSealed(_))
        ) && let Some(open) = &self.open
        {
            Self::note_age(&self.clock, &mut self.kept_clock, &open.sent);
        }
        let has_words = matches!(
            job,
            Job::ForCommand(..)
                | Job::Outbox(..)
                | Job::Files(_)
                | Job::KeepAnswer(..)
                | Job::KeepNotes(..)
                | Job::Owe(_)
                | Job::Voice(_)
                | Job::Feature(FeatureJob::KeepLasting(_) | FeatureJob::KeepSealed(_))
        );
        if has_words && !self.unwritten.for_sent.is_empty() {
            // Words that are saved now must not fall to an older unpairing that is still to be written. After a failure
            // here the job finds out by itself whether the storage takes anything.
            let _ = self.write_what_is_left();
        }
        Some(match job {
            Job::Open => Stored::Opened(self.open().map(Box::new)),
            Job::NoteAge => return None,
            Job::Unlock(key) => match self.unlock(key) {
                Ok(None) => self.put_the_unreadable_aside(),
                Ok(Some(unlocked)) => Stored::Unlocked(Ok(unlocked)),
                Err(error) => Stored::Unlocked(Err(error)),
            },
            Job::NewKey => Stored::NewKey(self.new_key()),
            Job::KeepKey(wrapped) => Stored::KeyKept(self.keep_key(&wrapped)),
            Job::KeyIsGone => Stored::Replaced(self.replace(Sent::put_aside_without_key)),
            Job::Write(actions, whereabouts) => {
                self.whereabouts = whereabouts.unwrap_or(std::mem::take(&mut self.whereabouts));
                let had_failed = !self.unwritten.is_empty();
                let written = self.write(actions);
                if written.is_ok() && !had_failed {
                    return None;
                }
                Stored::Written(written)
            }
            Job::ForCommand(id, Wish::AddFile(_, _, file, _) | Wish::Stage(_, file, _))
                if !self.is_whole(&file) =>
            {
                Stored::NoSuchFile(id)
            }
            Job::LookAtPhoto(does, file) => match self.is_whole(&file) {
                true => Stored::PhotoIsThere(does),
                false => Stored::NoSuchFile(does.id),
            },
            Job::ForCommand(id, Wish::Draft(field, computer, draft)) => {
                let sent = self.sent();
                let kept = sent.and_then(|sent| sent.save_draft(&field, &computer, &draft));
                Stored::DraftKept(id, field, draft, kept)
            }
            Job::ForCommand(id, wish) => {
                let done = self.grant(&wish);
                Stored::ForCommand(id, wish, done)
            }
            Job::ReadPermissions => {
                let kept = self.cache().and_then(Cache::permissions);
                Stored::PermissionsRead(kept.unwrap_or_default())
            }
            Job::KeepPermissions(lists) => {
                let kept = self.cache().and_then(|its| its.keep_permissions(&lists));
                return kept.err().map(Stored::PermissionsNotKept);
            }
            Job::Genome(job) => {
                let (event, error) = self.genome(job);
                if event.is_none() && error.is_none() {
                    return None;
                }
                Stored::Genome(event, error)
            }
            Job::StartCommand {
                id,
                kind,
                computer,
                at,
                run,
            } => {
                let command = NewCommand {
                    id: &text_of(id),
                    kind,
                    computer: computer.as_ref(),
                    at,
                };
                let lost = match kind == Kind::OfAFeature.word() {
                    true => self.lost_of_a_feature.take(),
                    false => None,
                };
                let sent = lost.map_or_else(|| self.sent(), Err);
                let started = sent.and_then(|sent| match (&run, &computer) {
                    (Some(run), Some(computer)) => {
                        let run = NewRun {
                            computer,
                            record: &run.record,
                            others: &run.others,
                        };
                        sent.start_run(&command, &run)
                    }
                    _ => sent.start_command(&command),
                });
                Stored::Started(id, started)
            }
            Job::ChangeRun(id, record) => {
                let changed = self.sent().and_then(|sent| sent.change_run(&id, &record));
                return changed.err().map(|error| Stored::Written(Err(error)));
            }
            Job::ForgetRun(id) => {
                // When it can't be written now, the next start finds the same end once more.
                let gone = self.sent().and_then(|sent| sent.forget_run(&id));
                return gone.err().map(|error| Stored::Written(Err(error)));
            }
            Job::LookAtRun(id) => {
                let found = self.sent().and_then(|sent| sent.sends_of_run(&text_of(id)));
                Stored::RunLookedAt(id, found.map(what_became_of))
            }
            Job::EndCommand(id, reply, at) => {
                if let Some(OpenStore { sent, .. }) = &self.open {
                    sent.end_command(&text_of(id), &reply, at);
                }
                return None;
            }
            Job::LookUp(id) => {
                let known = self.sent().and_then(|sent| sent.command(&text_of(id)));
                Stored::LookedUp(id, known)
            }
            Job::Outbox(number, changes) => {
                let files: Vec<_> = changes.iter().map(OfMessage::files).collect();
                let changes = changes.iter().zip(&files);
                let changes: Vec<_> = changes.map(|(its, files)| its.as_change(files)).collect();
                let field = changes.iter().find_map(|change| match change {
                    OutboxChange::HandBack { field, .. } => Some(*field),
                    _ => None,
                });
                let writes = changes.iter().any(|change| {
                    matches!(
                        change,
                        OutboxChange::Begin {
                            written: Some(_),
                            ..
                        } | OutboxChange::BeginShared { .. }
                    )
                });
                let begun = changes.iter().filter_map(|change| match change {
                    OutboxChange::Begin { field, .. } => Some(*field),
                    _ => None,
                });
                let begun: Vec<_> = begun.collect();
                let stored = self.sent().and_then(|sent| {
                    sent.write_outbox(&changes)?;
                    // It's written, so a failure here isn't one of the write. Then the field finds out when it's read, and
                    // the order of the next sheet is an older one.
                    let files = field.map(|field| sent.draft_files(field).unwrap_or_default());
                    let edition = field.and_then(|field| {
                        let draft = sent.draft(field).ok()??;
                        Some((field.clone(), draft.edition))
                    });
                    Ok(AfterOutbox {
                        in_field: files.unwrap_or_default(),
                        edition,
                        spoken: (!begun.is_empty())
                            .then(|| sent.spoken_messages().ok())
                            .flatten(),
                        sent_from: begun.into_iter().flatten().cloned().collect(),
                        written_to: writes.then(|| sent.written_to().ok()).flatten(),
                    })
                });
                Stored::Outbox(number, stored)
            }
            Job::Files(write) => {
                let lines: Vec<_> = write.changes.iter().map(FileLine::of).collect();
                let changes: Vec<_> = lines.iter().map(FileLine::as_change).collect();
                let stored = self.sent().and_then(|sent| sent.write_files(&changes));
                Stored::Files(write.number, stored)
            }
            Job::ReadDraft(id, field) => {
                let read = self
                    .sent()
                    .and_then(|sent| Ok((sent.draft(&field)?, sent.draft_files(&field)?)));
                Stored::DraftRead(id, field, read)
            }
            Job::ReadShare(id, share) => {
                let files = self.sent().and_then(|sent| sent.staged(&text_of(share)));
                Stored::ShareRead(id, share, files)
            }
            Job::ClearUp => {
                let now = self.clock.now().real;
                let of_nobody = self
                    .sent()
                    .map(|sent| sent.files_of_nobody(&self.files, now));
                // What can't be read or deleted now is found again at the next start.
                for file in of_nobody.and_then(|its| its).unwrap_or_default() {
                    let _ = fs::remove_file(file);
                }
                return None;
            }
            Job::ReadAnswer(question) => {
                let half = match self.sent().and_then(|sent| sent.answer(&question)) {
                    Ok(half) => Ok(half.map(|half| HalfWritten::new(half.content.as_slice()))),
                    // This one is lost, and the person begins anew.
                    Err(Error::SealBroken) => {
                        // Its photos would lie there for ever. When this fails, the next words take its place.
                        let _ = self.sent().and_then(|sent| sent.delete_answer(&question));
                        Ok(None)
                    }
                    Err(error) => Err(error),
                };
                Stored::AnswerRead(question, half)
            }
            Job::KeepAnswer(question, half) => {
                let kept = self.sent().and_then(|sent| match &half {
                    Some(half) => {
                        let photos = AnswerPhotos {
                            answer: &half.photos.0,
                            back: &half.photos.1,
                        };
                        let content = half.content.bytes();
                        let spoken = &half.recordings;
                        sent.save_answer(
                            &question,
                            &half.computer,
                            content,
                            half.at,
                            photos,
                            spoken,
                        )
                    }
                    None => sent.delete_answer(&question),
                });
                Stored::AnswerKept(question, kept)
            }
            Job::ReadNotes(document) => {
                let found = self.notes_on(&document.key());
                Stored::NotesRead(document, found)
            }
            Job::KeepNotes(document, number, what) => {
                let kept = self.keep_notes(&document.key(), what);
                Stored::NotesKept(document, number, kept)
            }
            Job::ReadReview(review) => {
                let kept = self.cache().and_then(|cache| cache.review(review.as_str()));
                Stored::ReviewRead(review, kept)
            }
            Job::Owe(owed) => {
                if let Some(OpenStore { sent, .. }) = &self.open {
                    sent.owe(owed);
                }
                return None;
            }
            Job::NotOwed(computer, key) => {
                if let Some(OpenStore { sent, .. }) = &self.open {
                    sent.is_not_owed(&computer, &key);
                }
                return None;
            }
            Job::Chat(job) => {
                let cache = self.sent().and_then(|_| {
                    let open = self.open.as_ref();
                    open.map(|open| &*open.cache).ok_or_else(not_open)
                });
                return chatting::storing::work(job, cache).map(Stored::Chat);
            }
            Job::Voice(job) => {
                return voicing::storing::work(job, self.sent(), &self.recordings)
                    .map(Stored::Voice);
            }
            Job::Feature(job) => {
                let lasts = job.lasts();
                let stored = features::store(job, self.sent(), self.cache());
                if lasts {
                    self.lost_of_a_feature = match &stored {
                        Some(FeatureStored::NotKept(error)) => Some(error.clone()),
                        _ => None,
                    };
                }
                return stored.map(Stored::Feature);
            }
            Job::Call(job) => return calling::storing::work(job, self.sent()).map(Stored::Call),
            Job::Tidy => {
                let tidied = self.sent().and_then(Sent::write_waiting);
                return tidied.err().map(Stored::NotTidied);
            }
            Job::Count(round, parts) => Stored::Counted(self.count(round, &parts)),
            Job::Shorten => {
                // It's only for the speed of the next start, so a failure is no news.
                if let Some(OpenStore { sent, cache, .. }) = &self.open {
                    let _ = sent.shorten();
                    let _ = cache.shorten();
                }
                return None;
            }
            Job::KeepSignIn(record, good_until) => {
                let library = self.library();
                Stored::SignInKept(
                    library.and_then(|its| its.keep_sign_in_begun(record.bytes(), good_until)),
                )
            }
            Job::ForgetSignIn => {
                Stored::SignInKept(self.library().and_then(LibraryStore::forget_sign_in_begun))
            }
            Job::KeepAddress(account, address) => {
                // Without it the page says "Signed in". That's no reason to stop a sign-in or to say anything.
                let address = address.as_ref().map(Address::as_str);
                let _ =
                    (self.library()).and_then(|its| its.keep_account_address(&account, address));
                return None;
            }
            Job::AccountAddress => Stored::AccountAddress(self.account_address()),
            Job::KeepPhoneName(name) => {
                let kept = self.sent().and_then(|sent| sent.keep_phone_name(&name));
                return kept.err().map(|error| Stored::Written(Err(error)));
            }
            Job::KeepPreferredPhoneName(name) => {
                let kept = self
                    .sent()
                    .and_then(|sent| sent.keep_preferred_phone_name(&name));
                return kept.err().map(|error| Stored::Written(Err(error)));
            }
            Job::KeepChatLevel(of, level) => {
                let kept = (self.sent()).and_then(|sent| sent.keep_chat_level(&of, level));
                return kept.err().map(|error| Stored::Written(Err(error)));
            }
            Job::KeepSeenFailure(fonso, at) => {
                let kept = self
                    .sent()
                    .and_then(|sent| sent.keep_seen_failure(fonso.as_str(), at));
                return kept.err().map(|error| Stored::Written(Err(error)));
            }
            Job::UseCode(digest, at) => {
                let used = self.sent().and_then(|sent| sent.use_code(&digest, at));
                return used.err().map(|error| Stored::Written(Err(error)));
            }
            Job::OwnDevice => {
                let device = self.library().and_then(LibraryStore::own_fingerprint);
                Stored::OwnDevice(device.unwrap_or(None))
            }
            Job::KeepPairingBinding(pairing, remote_id) => {
                let kept = self
                    .library()
                    .and_then(|library| library.remember_pairing_binding(&pairing, &remote_id));
                kept.map_or_else(Stored::PairingBindingNotKept, |()| {
                    Stored::PairingBindingKept
                })
            }
            Job::CheckPairingBinding(from, pairing) => {
                let binding = self
                    .library()
                    .and_then(|library| library.pairing_binding(&pairing));
                Stored::PairingBindingChecked(from, pairing, binding)
            }
            Job::DepositKey => {
                let key = self.library().and_then(LibraryStore::deposit_key);
                let key = key.unwrap_or(None).map(|key| *key.public().as_bytes());
                Stored::DepositKey(key)
            }
            Job::DepositSecret(number) => {
                let key = self.library().and_then(LibraryStore::deposit_secret);
                Stored::DepositSecret(number, key.unwrap_or(None).map(DepositSecret::new))
            }
            Job::KeepYes {
                command,
                card,
                vault,
                content,
            } => {
                let kept = self.sent();
                let kept = kept.and_then(|sent| sent.keep_vault_answer(&card, &vault, &content));
                Stored::YesKept(command, kept)
            }
            Job::ForgetYes(card, its) => {
                let gone = self.sent().and_then(|sent| sent.delete_vault_answer(&its));
                Stored::YesForgotten(card, gone)
            }
            Job::KeepRecords(computer, key, content) => {
                let sent = self.sent();
                let kept =
                    sent.and_then(|sent| sent.keep_signed_records(&computer, &key, &content));
                Stored::RecordsKept(computer, key, kept)
            }
            Job::ForgetRecords(computer, key) => {
                let sent = self.sent();
                let gone = sent.and_then(|sent| sent.delete_signed_records(&computer, &key));
                return gone.err().map(|error| Stored::Written(Err(error)));
            }
            Job::KeepHire {
                command,
                key,
                computer,
                content,
                instead_of,
            } => {
                let sent = self.sent();
                let kept = sent.and_then(|sent| {
                    sent.keep_hire(&key, &computer, &content, instead_of.as_deref())
                });
                match command {
                    Some(command) => Stored::HireKept(command, kept),
                    None => return kept.err().map(|error| Stored::Written(Err(error))),
                }
            }
            Job::ForgetHire(key) => {
                // One that stays only makes the next start ask the computer for the same end once more.
                let gone = self.sent().and_then(|sent| sent.delete_hire(&key));
                return gone.err().map(|error| Stored::Written(Err(error)));
            }
            Job::Member => Stored::Member(self.own()),
            Job::KeepAsking(record) => {
                let kept = self
                    .sent()
                    .and_then(|sent| keep_asking(sent, record.as_ref()));
                Stored::AskingKept(kept)
            }
            Job::KeepDeletion(kept) => {
                let kept = self
                    .sent()
                    .and_then(|sent| keep_deletion(sent, kept.as_deref()));
                return kept.err().map(|error| Stored::Written(Err(error)));
            }
            Job::KeepRegistration(registration) => {
                let kept = self.library();
                Stored::RegistrationKept(kept.and_then(|its| its.keep_approval_key(&registration)))
            }
            Job::ForgetRegistration => {
                let gone = self.library().and_then(LibraryStore::forget_approval_key);
                return gone.err().map(|error| Stored::Written(Err(error)));
            }
            Job::MayHaveATapKey => {
                let noted = self.library().and_then(LibraryStore::may_have_a_tap_key);
                Stored::MayHaveATapKey(noted)
            }
            Job::KeepTapKey(key) => {
                Stored::TapKeyKept(self.library().and_then(|its| its.keep_tap_key(&key)))
            }
            Job::ForgetTapKey => {
                let gone = self.library().and_then(LibraryStore::forget_tap_key);
                return gone.err().map(|error| Stored::Written(Err(error)));
            }
            Job::OnlyThesePaired(paired) => {
                let over = self.alerts().and_then(|its| its.forget_others(&paired));
                // The roster is already on disk. A renamed computer doesn't have to send its keys again.
                if let Ok(saved) = self.library().and_then(LibraryStore::computers) {
                    let names = saved
                        .into_iter()
                        .map(|its| (phone_store::computer_key(its.key), its.pairing, its.name))
                        .collect::<Vec<_>>();
                    // A name failing to reach the file must not keep an old notification on the screen.
                    let _ = self.alerts().and_then(|its| its.rename_senders(&names));
                }
                self.lets_old_phone_keys_go();
                Stored::AlertsOver(over)
            }
            Job::LookAtPhoneKeys(open) => {
                let looked = self.look_at_phone_keys(open);
                if matches!(looked, Ok(KeysLooked::Put)) {
                    // There may be an earlier key now that nobody seals with any more, and its time begins.
                    self.lets_old_phone_keys_go();
                }
                Stored::PhoneKeysLookedAt(looked)
            }
            Job::OpenFileKey(key) => {
                let opened = self.open_file_key(key);
                self.lets_old_phone_keys_go();
                Stored::PhoneKeysPut(opened)
            }
            Job::FileKeyIsGone => Stored::PhoneKeysLookedAt(self.new_file_key()),
            Job::FileKeyStaysShut => {
                self.secrets.clear();
                return None;
            }
            Job::PutSecrets(from, answer) => {
                let put = self.put_secrets(&from, &answer);
                Stored::SecretsPut(from, put)
            }
            Job::PutPhoneKeys(wrapped) => {
                let put = self.put_phone_keys(&wrapped);
                // From now on there may be an earlier key that nobody seals with any more, and its time begins.
                self.lets_old_phone_keys_go();
                Stored::PhoneKeysPut(put)
            }
            Job::PutSenderKeys(said) => {
                let put = self.put_sender_keys(&said);
                self.lets_old_phone_keys_go();
                Stored::SenderKeysPut(said.from, said.takes_secret_ids, put)
            }
            Job::LookWhatToAcknowledge {
                from,
                takes_secret_ids,
                may_wait,
            } => {
                let found = self.what_to_acknowledge(&from, takes_secret_ids, may_wait);
                Stored::ToAcknowledge(from, found)
            }
            Job::WasTaken {
                computer,
                pairing,
                seal_key,
                secret_ids,
            } => {
                // When it can't be noted, the phone keeps an earlier key or secret for longer than it has to.
                let steady = self.clock.now().steady;
                if let Ok(alerts) = self.alerts() {
                    if let Some(key) = seal_key {
                        let _ = alerts.phone_key_was_taken(&computer, pairing, &key);
                    }
                    if let Some(ids) = secret_ids {
                        let _ = alerts.secrets_were_taken(&computer, pairing, &ids, steady);
                    }
                }
                self.lets_old_phone_keys_go();
                return None;
            }
            Job::FindOldAlerts(lists, on_screen) => {
                Stored::OldAlerts(self.old_alerts(&lists, &on_screen))
            }
            Job::FindForgottenAlerts(on_screen) => {
                let alerts = self.alerts();
                Stored::AlertsOver(alerts.and_then(|its| its.of_forgotten_computers(&on_screen)))
            }
            Job::FindAlertsOfReadRooms(read) => {
                let alerts = self.alerts();
                Stored::AlertsOver(alerts.and_then(|its| its.of_read_rooms(&read)))
            }
            Job::FindAlertsOfSeenNotices(seen) => {
                let alerts = self.alerts();
                Stored::AlertsOver(alerts.and_then(|its| its.of_seen_notices(&seen)))
            }
            Job::FindAlertsOfTheApproval(card) => {
                let alerts = self.alerts();
                Stored::AlertsOver(alerts.and_then(|its| its.of_the_approval(&card)))
            }
            Job::FindAlertsOfTheAccount(before) => {
                let alerts = self.alerts();
                Stored::AlertsOver(alerts.and_then(|its| its.of_the_account(before)))
            }
            Job::FindAlertsOfAdditions(before) => {
                let alerts = self.alerts();
                Stored::AlertsOver(alerts.and_then(|its| its.of_additions(before)))
            }
            Job::AlertOfStopped(stopped) => Stored::StoppedTold(self.alert_of_stopped(&stopped)),
            Job::NoteFaces(faces, gone) => {
                // Without its line, an alert shows without a picture. The next start writes all of them.
                let _ = (self.alerts()).and_then(|alerts| alerts.put_faces(&faces, &gone));
                return None;
            }
            Job::KeysToDelete => Stored::KeysToDelete(self.keys_to_delete()),
            Job::KeyIsDeleted(name) => {
                // After a failure Android is asked again at the next start, and says that there is no such key.
                let _ = (self.library()).and_then(|its| its.proof_key_is_deleted(&name));
                return None;
            }
            Job::LookAtTheRest(read, answers, computer) => {
                Stored::RestRead(read, self.rest(&answers, computer))
            }
            Job::Unpair(computer, whereabouts, departs, wish) => {
                let how = match departs {
                    true => Unpairs::AndTellsIt,
                    false => Unpairs::Quietly,
                };
                Stored::Unpaired(self.unpair(&computer, &whereabouts, how, wish.as_ref()))
            }
            Job::LookAtLosses(read, pairing, answers) => {
                let mark = self.library().and_then(|its| its.loss_mark(&pairing));
                let rest = mark.and_then(|mark| Ok((self.rest(&answers, None)?, mark)));
                Stored::LossesRead(read, rest)
            }
            Job::UnpairReviewed(pairing, whereabouts, mark) => {
                let unpaired =
                    self.unpair(&pairing, &whereabouts, Unpairs::IfReviewed(&mark), None);
                Stored::UnpairedAfterRemoval(pairing, unpaired)
            }
            Job::ReadChecklists(request) => {
                let account = request.account.id;
                let read = (self.library()).and_then(|its| its.read_checklists(&account.0));
                Stored::ChecklistsRead(ReadReply {
                    ticket: request.ticket,
                    // Nothing is read for another account than the one that is signed in.
                    owner: account,
                    value: match read {
                        Ok(Some(bytes)) => ReadValue::Stored(Private(bytes)),
                        Ok(None) => ReadValue::Empty,
                        Err(_) => ReadValue::Failed,
                    },
                })
            }
            Job::SaveChecklists(request) => {
                let bytes = request.bytes.0.as_deref();
                let saved = (self.library())
                    .and_then(|its| its.write_checklists(&request.account.id.0, bytes));
                Stored::ChecklistsSaved(request.ticket, saved)
            }
            Job::Adding(scope, ticket, work) => {
                if !scope.is_current() {
                    return None;
                }
                Stored::Adding(ticket, work.perform(self.library(), &scope))
            }
            Job::DepartureReadiness => Stored::DepartureReadiness(self.departure_readiness()),
            Job::StartOver(why, open) => Stored::StartedOver(self.start_over(why, open)),
        })
    }

    fn count(&mut self, round: Round, parts: &[CachePart]) -> Counted {
        let cleared = match parts {
            [] => Ok(()),
            parts => self.cache().and_then(|cache| cache.delete_parts(parts)),
        };
        // Also when nothing was deleted now: the app may have ended before it had given back the room of the last time.
        self.has_room_to_give = true;
        Counted {
            round,
            cleared,
            cache: self.cache().and_then(Cache::sizes).ok(),
            waiting: Some(bytes_in(&self.files).saturating_add(bytes_in(&self.recordings))),
        }
    }

    /// Gives a little of the room back that deletions have left in `cache.db`, and says whether it has done something. To be called only
    /// while no job waits.
    pub fn gives_room_back(&mut self) -> bool {
        if !self.has_room_to_give {
            return false;
        }
        let has_more = self
            .cache()
            .and_then(|cache| cache.give_back(PAGES_AT_ONCE));
        // After a failure the next opening of the page tries it again.
        self.has_room_to_give = has_more.unwrap_or(false);
        true
    }

    /// Deletes the files whose lines have gone with the last job. To be called when its end was told already, because nobody
    /// waits for this.
    ///
    /// A file that can't be deleted stops nothing. The next start finds it, as it does when the app ends right here.
    pub fn clear_up(&mut self) {
        if let Some(OpenStore { sent, .. }) = &self.open {
            for name in sent.freed_files() {
                let _ = fs::remove_file(self.files.join(name));
            }
        }
    }

    /// Whether this file is in the folder, with all of its bytes.
    fn is_whole(&self, file: &SentFile) -> bool {
        let about = fs::metadata(self.files.join(&file.stored_as));
        about.is_ok_and(|about| about.is_file() && about.len() == file.size)
    }

    // What only a phone that has joined an account needs

    fn library(&self) -> Result<&LibraryStore, Error> {
        self.sent()?;
        let open = self.open.as_ref();
        open.map(|open| &*open.library).ok_or_else(not_open)
    }

    /// What there is for the rules about new devices and the deletion of the account.
    fn own(&self) -> Result<Option<Own>, Error> {
        let library = self.library()?;
        let sealed = self.sent()?.sealed_for_features()?;
        let deletion = of_the_account(&sealed, DELETION).and_then(read_deletion);
        let asking = of_the_account(&sealed, ASKING).map(|record| SignIn::new(record.to_vec()));
        let Some(member) = member_of(library)? else {
            return Ok(None);
        };
        Ok(Some(Own {
            member: Member { deletion, ..member },
            account: library.own_account()?,
            asking,
        }))
    }

    /// `None` when the account can't be opened with the right key.
    fn unlock(&self, key: Zeroizing<Vec<u8>>) -> Result<Option<Box<Unlocked>>, Error> {
        self.sent()?.unlock(OpenKey::from_unwrapped(key)?)?;
        if !self.library()?.account_opens()? {
            return Ok(None);
        }
        Ok(Some(Box::new(self.unlocked()?)))
    }

    fn unlocked(&self) -> Result<Unlocked, Error> {
        let library = self.library()?;
        let sign_in = match library.sign_in_begun() {
            // This one is lost, and the person begins anew.
            Err(Error::SealBroken) => None,
            kept => kept?,
        };
        let open = self.open.as_ref().ok_or_else(not_open)?;
        Ok(Unlocked {
            library: open.library.clone(),
            sign_in: sign_in.map(|kept| SignIn::new(kept.to_vec())),
            phone_name: self.sent()?.phone_name()?,
            preferred_phone_name: self.sent()?.preferred_phone_name()?,
            own_device: library.opening_fingerprint()?,
            account_address: self.account_address(),
            own: match library.members()?.0.signed_in {
                true => self.own()?,
                false => None,
            },
            keys_to_delete: self.keys_to_delete(),
            yeses: self.sent()?.vault_answers()?,
            records: self.sent()?.signed_records()?,
            hires: self.sent()?.hires()?,
            sealed: self.sent()?.sealed_for_features()?,
            // Without it, the next finger introduces another one.
            tap_key: self.library()?.tap_key().unwrap_or(None).flatten(),
        })
    }

    fn account_address(&self) -> Option<Address> {
        let address = self.library().and_then(LibraryStore::account_address);
        address.unwrap_or(None).map(|its| Address::new(&its))
    }

    fn put_the_unreadable_aside(&mut self) -> Stored {
        let seals = self.library().and_then(LibraryStore::seals);
        let replaced = self.replace(Sent::put_aside_without_account);
        Stored::Unreadable(seals.unwrap_or_default(), replaced)
    }

    /// The keys that Android may delete. A list that can't be read now is read again at the next start.
    fn keys_to_delete(&self) -> Vec<String> {
        let keys = self.library().and_then(LibraryStore::proof_keys);
        let over = keys.unwrap_or_default().into_iter();
        let over = over.filter(|key| key.standing == Standing::ToDelete);
        over.map(|key| key.name).collect()
    }

    fn rest(
        &self,
        answers: &[(QuestionId, CommandId)],
        computer: Option<(String, ComputerKey)>,
    ) -> Result<Rest, Error> {
        let sent = self.sent()?;
        let addition = match computer {
            Some((account, computer)) => {
                let watched = self.library()?.watched_additions(&account)?.into_iter();
                let mut its =
                    watched.filter(|one| phone_store::computer_key(one.computer) == computer);
                its.next().map(|one| one.request)
            }
            None => None,
        };
        let mut files = HashMap::new();
        for kept in sent.files()? {
            if let FileOwner::Draft(field) = kept.owner {
                *files.entry(field).or_default() += 1;
            }
        }
        let changes = sent.unfinished_commands()?;
        let mut words = sent.written_words()?;
        for (question, id) in answers {
            let id = text_of(*id);
            if changes
                .iter()
                .any(|change| change.id == id && change.kind == phone_changes::Kind::Answer.word())
                && let Ok(Some(half)) = sent.answer(question)
                && !HalfWritten::new(half.content.as_slice()).has_draft_after_dispatch()
            {
                words.retain(|line| !matches!(&line.words, Words::Answer(its) if its == question));
            }
        }
        Ok(Rest {
            changes,
            words,
            files,
            addition,
        })
    }

    fn unpair(
        &mut self,
        pairing: &ExactPairing,
        whereabouts: &Whereabouts,
        how: Unpairs<'_>,
        wish: Option<&crate::adding::AdditionWish>,
    ) -> Result<Unpaired, Error> {
        let departs = matches!(how, Unpairs::AndTellsIt);
        let computer = phone_store::computer_key(pairing.computer);
        let mut words = ForSent::default();
        let forget = [StoreAction::Forget(computer.clone())];
        keep_words(self.sent()?, &forget, whereabouts, &mut words)?;
        let library = self.library()?;
        let seal = |wish: &crate::adding::AdditionWish| {
            library.seal_addition(&wish.account, &wish.request, wish.content.expose())
        };
        let words = words.with_addition(wish.map(seal).transpose()?);
        match how {
            Unpairs::AndTellsIt => {
                use phone_store::ExplicitRemoval;
                if library.remove_explicitly(pairing, &words)? == ExplicitRemoval::NoLongerCurrent {
                    return Err(Error::OldEdition);
                }
            }
            Unpairs::Quietly => library.unpair_local(pairing, &words)?,
            Unpairs::IfReviewed(mark) => library.unpair_reviewed(pairing, &words, mark)?,
        }
        let membership = library.members()?.0;
        let departure_until = departs.then(|| self.departure_readiness()).flatten();
        // If this can't be written, the next start finds it: it names everybody who is still paired.
        let alerts = self
            .alerts()
            .and_then(|all| all.forget_computer(&computer, pairing.number));
        Ok(Unpaired {
            membership,
            alerts,
            departure_until,
        })
    }

    fn departure_readiness(&self) -> Option<Millis> {
        self.library()
            .and_then(LibraryStore::ready_departures_until)
            .ok()
            .flatten()
    }

    // What the alerts need

    /// The file of the alerts, without anything of an earlier account.
    fn alerts(&mut self) -> Result<&Alerts, Error> {
        if let Some(error) = &self.fails {
            return Err(error.clone());
        }
        if self.alerts_must_go {
            self.alerts.delete_everything()?;
            self.alerts_must_go = false;
        }
        Ok(&self.alerts)
    }

    /// `sent.db` is a new file, so that of the alerts is about somebody else. When it can't go now, it goes before it's used, or at the
    /// next start.
    fn alerts_are_of_an_earlier_account(&mut self) {
        self.alerts_must_go = true;
        let _ = self.alerts();
    }

    /// Puts the phone's own keys in if the file doesn't have exactly those, and says what Android has to do for that. With `open`, the key
    /// of the file has to be open here afterwards in any case.
    ///
    /// **The file keeps its own key.** A new one would cost Android the same and look simpler. But the secrets of the computers are
    /// sealed with this one and are nowhere else, and alerts that are on their way are sealed with those.
    fn look_at_phone_keys(&mut self, open: bool) -> Result<KeysLooked, Error> {
        let names = self.library()?.alert_key_names()?;
        if names.is_empty() {
            return Ok(KeysLooked::Good);
        }
        let has_all = self.alerts()?.has_phone_keys(&names)?;
        let is_open = self.file_key()?.is_some();
        if has_all && (is_open || !open) {
            return Ok(KeysLooked::Good);
        }
        if is_open {
            self.put_phone_keys_with_the_open_key()?;
            return Ok(KeysLooked::Put);
        }
        match self.alerts()?.key()? {
            Some(wrapped) => Ok(KeysLooked::ToOpen(wrapped)),
            None => self.new_file_key(),
        }
    }

    /// The key of the file, if it was opened in this run of the core and is still that of the file.
    fn file_key(&mut self) -> Result<Option<&(Vec<u8>, OpenKey)>, Error> {
        if self.file_key.is_some() {
            let wrapped = self.alerts()?.key()?;
            // The file can have been damaged and begun anew.
            self.file_key
                .take_if(|(its, _)| Some(&*its) != wrapped.as_ref());
        }
        Ok(self.file_key.as_ref())
    }

    fn new_file_key(&mut self) -> Result<KeysLooked, Error> {
        let key = Alerts::new_key()?;
        let bytes = Zeroizing::new(key.bytes().to_vec());
        self.alerts_key = Some(key);
        Ok(KeysLooked::ToWrap(bytes))
    }

    /// Android has opened the key of the file.
    fn open_file_key(&mut self, key: Zeroizing<Vec<u8>>) -> Result<(), Error> {
        let key = OpenKey::from_unwrapped(key)?;
        let wrapped = self.alerts()?.key()?;
        let wrapped =
            wrapped.ok_or_else(|| Error::System("the file has no key any more".into()))?;
        self.file_key = Some((wrapped, key));
        self.put_phone_keys_with_the_open_key()
    }

    /// Android has wrapped the new key.
    fn put_phone_keys(&mut self, wrapped: &[u8]) -> Result<(), Error> {
        let key = self.alerts_key.take();
        let key = key.ok_or_else(|| Error::System("there is no new key".into()))?;
        self.file_key = Some((wrapped.to_vec(), key));
        self.put_phone_keys_with_the_open_key()
    }

    /// Writes nothing when everything is there. Then come the secrets that have waited for the key.
    fn put_phone_keys_with_the_open_key(&mut self) -> Result<(), Error> {
        let keys = self.library()?.alert_keys()?;
        self.alerts()?;
        let waiting = std::mem::take(&mut self.secrets);
        let Some((wrapped, key)) = &self.file_key else {
            return Err(Error::Locked);
        };
        self.alerts.put_phone_keys(key, wrapped, &keys)?;
        for (from, secrets) in waiting {
            // When one can't be written, the computer isn't told of it, and the next session brings it again.
            let From {
                computer, pairing, ..
            } = &from;
            let _ = (self.alerts).put_secrets(key, wrapped, computer, *pairing, &secrets);
        }
        Ok(())
    }

    /// Reads what a vault has answered. Nothing of the answer stays here but the secrets themselves, and those only until they are sealed.
    fn put_secrets(&mut self, from: &From, answer: &[u8]) -> Result<SecretsPut, Error> {
        let secrets = match phone_wire::read_push_secrets(answer) {
            Ok(VaultReply::Done(secrets)) => secrets,
            Ok(VaultReply::Refused(refused)) => {
                return Ok(SecretsPut::Refused(refused.code.as_str().to_owned()));
            }
            Err(why) => return Ok(SecretsPut::Unreadable(why.reason().to_owned())),
        };
        if secrets.is_empty() {
            return Ok(SecretsPut::Done);
        }
        let secrets = secrets.into_iter().map(|its| SenderSecret {
            key_id: its.key_id,
            secret: its.secret,
        });
        let secrets: Vec<SenderSecret> = secrets.collect();
        if self.file_key()?.is_none() {
            self.secrets
                .retain(|(its, _)| its.computer != from.computer);
            self.secrets.push((from.clone(), secrets));
            return Ok(SecretsPut::NeedsKey);
        }
        if let Some((wrapped, key)) = &self.file_key {
            (self.alerts).put_secrets(key, wrapped, &from.computer, from.pairing, &secrets)?;
        }
        Ok(SecretsPut::Done)
    }

    /// What this computer may hear. Of the secrets only those that open just now.
    fn what_to_acknowledge(
        &mut self,
        from: &From,
        takes_secret_ids: bool,
        may_wait: bool,
    ) -> Result<ToSay, Error> {
        let From {
            computer, pairing, ..
        } = from;
        let is_open = self.file_key()?.is_some();
        let alerts = self.alerts()?;
        if takes_secret_ids && !is_open && may_wait && alerts.has_secrets(computer, *pairing)? {
            return Ok(ToSay::NeedsKey);
        }
        let key = self.file_key.as_ref().filter(|_| takes_secret_ids);
        let key = key.map(|(_, key)| key);
        let what = self.alerts.acknowledgement(computer, *pairing, key)?;
        Ok(ToSay::Now(what))
    }

    /// Deletes the earlier keys of the phone that nobody needs any more, here and in the file of the alerts. `sent.db` says who is
    /// paired: a computer that the file has never heard of keeps them, too. After a failure they are found again the next time.
    fn lets_old_phone_keys_go(&mut self) {
        let steady = self.clock.now().steady;
        let paired = self.library().and_then(LibraryStore::computers);
        let Ok(paired) = paired else {
            return;
        };
        let paired: Vec<_> = (paired.iter())
            .map(|its| (phone_store::computer_key(its.key), its.pairing))
            .collect();
        if self.alerts().is_ok()
            && let Ok(library) = self.library()
        {
            let delete = |keys: &[String]| library.forget_alert_keys(keys);
            let _ = self.alerts.let_old_keys_go(&paired, steady, delete);
        }
    }

    fn put_sender_keys(&mut self, said: &KeysSaid) -> Result<Option<Acknowledgement>, KeysRefused> {
        let KeysSaid {
            from,
            machine,
            keys,
            takes_seal_key,
            takes_secret_ids: _,
        } = said;
        let keys: Vec<_> = (keys.iter())
            .map(|key| phone_alerts::SenderKey {
                id: &key.id,
                public_key: &key.public_key,
            })
            .collect();
        let answer = SenderKeys {
            computer: &from.computer,
            pairing: from.pairing,
            machine: machine.as_deref(),
            keys: &keys,
            takes_seal_key: *takes_seal_key,
            steady: self.clock.now().steady,
        };
        let name = self
            .library()
            .and_then(LibraryStore::computers)
            .ok()
            .and_then(|saved| {
                saved
                    .into_iter()
                    .find(|its| {
                        its.pairing == from.pairing
                            && phone_store::computer_key(its.key) == from.computer
                    })?
                    .name
            });
        let put = self
            .alerts()
            .map_err(KeysRefused::File)?
            .put_sender_keys_with_name(&answer, name.as_deref());
        if put == Err(KeysRefused::OldPairing) && self.is_paired_as(&from.computer, from.pairing) {
            // No pairing with this computer can be newer. So the file is from an earlier `sent.db`, and nobody has deleted it.
            self.alerts_must_go = true;
            return self
                .alerts()
                .map_err(KeysRefused::File)?
                .put_sender_keys_with_name(&answer, name.as_deref());
        }
        put
    }

    fn is_paired_as(&self, computer: &ComputerKey, pairing: i64) -> bool {
        let saved = self.library().and_then(LibraryStore::computers);
        let is_it = |its: &phone_store::SavedComputer| {
            its.pairing == pairing && phone_store::computer_key(its.key) == *computer
        };
        saved.is_ok_and(|saved| saved.iter().any(is_it))
    }

    fn old_alerts(
        &mut self,
        lists: &[((Number, Part), ListNow)],
        on_screen: &[String],
    ) -> Result<FoundAlerts, Error> {
        let alerts = self.alerts()?;
        let mut found = FoundAlerts::default();
        for (which, list) in lists {
            let over_if = |right_at| {
                let waiting = match &list.waiting {
                    WholeList::Questions {
                        ids,
                        may_be_missing,
                    } => Waiting::Questions {
                        ids,
                        may_have_moved: *may_be_missing,
                    },
                    WholeList::Approvals(cards) => Waiting::Approvals(cards),
                };
                let list = List {
                    computer: &list.computer,
                    right_at: Some(right_at),
                    waiting,
                };
                alerts.is_over(&list, on_screen)
            };
            let over = over_if(list.right_at)?;
            if over_if(Millis::MAX)?.len() > over.len() {
                found.too_old.push(*which);
            }
            found.over.extend(over);
        }
        Ok(found)
    }

    fn alert_of_stopped(&mut self, stopped: &Stopped) -> Result<AboutStopped, Error> {
        let time = self.clock.now();
        let now = phone_alerts::Now {
            steady: time.steady,
            real: time.real,
        };
        let alerts = self.alerts()?;
        alerts.unsent_were_seen(&stopped.seen, now)?;
        let mut told = AboutStopped::default();
        for chat in &stopped.news {
            let unsent = Unsent {
                fonso: &chat.fonso,
                name: &chat.name,
                messages: &chat.messages,
            };
            if let Some(answer) = alerts.unsent(&unsent, now)?
                && let Action::Show(show) = answer.action
            {
                told.alerts.push((show, alerts.keep(answer.receipt)));
            }
        }
        told.over = alerts.of_unsent(&stopped.still)?;
        Ok(told)
    }

    fn start_over(&mut self, why: WhySignedOut, open: StillOpen) -> Result<Vec<String>, Error> {
        if self.open.is_none() {
            // A new file has no key yet. An old file can be signed out already and still have an enrollment and device keys.
            let start = self.open()?;
            if matches!(start.key, KeyState::None) {
                self.open = None;
                return Ok(Vec::new());
            }
        }
        let rest = self.rest(&open.answers, None)?;
        let note = signed_out(why, open, &rest).note();
        // Without the pairings all of them are over. They are named by the old file, so this is the last chance to know them.
        let library = self.library()?;
        let keys = library.proof_keys()?.into_iter().map(|key| key.name);
        // It has no line of its own, because Android may have made it without the account ever having heard of it. When the phone's own
        // id can't be read, the key stays in Android and does no harm: nobody will ask for its name again.
        let own = library.own_device_id().unwrap_or(None);
        // The second one has a line, so a phone that never had one doesn't name it.
        let has_a_tap_key = library.has_a_tap_key()?;
        let approval = own.as_deref().map(approval_key_of);
        let tap = own.as_deref().filter(|_| has_a_tap_key).map(tap_key_of);
        let keys = keys.chain(approval).chain(tap).collect();
        let (sent, cache) = self.take_store()?;
        drop(sent.start_over(Some(&note))?);
        // Only now: what is left when the app ends in between belongs to nobody, and the next start deletes it.
        self.left.now();
        let _ = cache.clear();
        self.alerts_are_of_an_earlier_account();
        self.pictures.clear();
        self.clear_documents();
        empty(&self.files);
        empty(&self.recordings);
        Ok(keys)
    }

    /// Nobody can write into the folder of documents by now, because it needs the open store for that.
    fn clear_documents(&self) {
        documents::folder::clear(&self.cache_folder.join(documents::folder::FOLDER));
        documents::folder::clear(&self.cache_folder.join(documents::reading::COPIES));
    }

    /// The store without anybody else who uses it. [`Error::InUse`] when there still is one, and then it stays open.
    fn take_store(&mut self) -> Result<(Sent, Arc<Cache>), Error> {
        self.shelf.closes();
        let open = self.open.take().ok_or_else(not_open)?;
        let OpenStore {
            sent,
            cache,
            library,
        } = open;
        match Arc::try_unwrap(library) {
            Ok(library) => drop(library),
            Err(library) => {
                self.shelf.opens(cache.clone());
                self.open = Some(OpenStore {
                    sent,
                    cache,
                    library,
                });
                return Err(Error::InUse);
            }
        }
        let sent = Arc::into_inner(sent).ok_or(Error::InUse)?;
        Ok((sent, cache))
    }

    fn sent(&self) -> Result<&Sent, Error> {
        if let Some(error) = &self.fails {
            return Err(error.clone());
        }
        let open = self.open.as_ref();
        open.map(|open| &*open.sent).ok_or_else(not_open)
    }

    fn cache(&self) -> Result<&Cache, Error> {
        self.sent()?;
        let open = self.open.as_ref();
        open.map(|open| &*open.cache).ok_or_else(not_open)
    }

    fn open(&mut self) -> Result<Start, Error> {
        // All of them hold the lock of the folder.
        self.shelf.closes();
        self.open = None;
        if let Some(error) = &self.fails {
            return Err(error.clone());
        }
        let opened = open(Opening {
            folder: &self.folder,
            app_version: &self.app_version,
            fresh_cache: self.fresh_cache,
        })?;
        let Opened {
            sent,
            cache,
            mut saved,
            mut restored,
            put_aside,
            cache_start,
            membership,
            signed_out,
            mut genomes,
            mut chats,
            mut cards,
        } = opened;
        if !membership.signed_in {
            // The last account's, if the app has ended between the new `sent.db` and this.
            cache.clear()?;
            saved.memory = SavedMemory::default();
            restored.clear();
            self.alerts_are_of_an_earlier_account();
            genomes.clear();
            chats.clear();
            cards = KeptCards::default();
            self.pictures.clear();
            self.clear_documents();
            empty(&self.files);
            empty(&self.recordings);
        }
        // When it's opened once more, the new one is good.
        self.fresh_cache = false;
        let key = sent.key_state();
        // When it can't be written now, the next start tries it again.
        let _ = sent.forget_old_shares(self.clock.now().real);
        let features = sent.kept_for_features()?;
        let found = Found {
            lines: sent.unfinished_commands()?,
            owed: sent.owed()?,
            outbox: sent.outbox()?,
            files: sent.files()?,
            shares: sent.shares()?,
            written_to: sent.written_to()?,
            notes: sent.notes()?,
            editions: sent.editions()?,
            voice: voicing::storing::found(&sent, &self.recordings)?,
            runs: sent.kept_runs()?,
            call_ends: sent.call_ends()?,
            may_call: calling::consent::agreed(&features),
        };
        let chat_levels = sent.chat_levels()?;
        let seen_failures = sent.seen_failures()?;
        let file_name = sent.identity().name;
        self.keep_open(sent, cache);
        Ok(Start {
            file_name,
            features,
            saved,
            restored,
            put_aside,
            signed_out,
            membership,
            cache_start,
            key,
            chats,
            chat_levels,
            seen_failures,
            cards,
            genomes: (genomes.into_iter())
                .map(|its| FoundGenome {
                    fingerprint: its.fingerprint,
                    color: its.color,
                })
                .collect(),
            pictures: self.pictures.list(),
            sent: found,
        })
    }

    fn note_age(clock: &AgeClock, kept: &mut Option<Millis>, sent: &Sent) {
        if let Some((at, text)) = clock.to_keep(*kept)
            && sent.keep_age_clock(&text).is_ok()
        {
            *kept = Some(at);
        }
    }

    fn keep_open(&mut self, sent: Sent, cache: Arc<Cache>) {
        let kept = sent.age_clock().ok().flatten();
        self.kept_clock = self.clock.open(kept.as_deref());
        if self.kept_clock.is_none() {
            Self::note_age(&self.clock, &mut self.kept_clock, &sent);
        }
        let sent = Arc::new(sent);
        self.shelf.opens(cache.clone());
        let clock = self.clock.clone();
        // There may be only one for each open store, because it remembers a few things only in memory.
        let clock = Arc::new(move || clock.now().real);
        let library = match self.computers {
            Computers::Real => LibraryStore::new(sent.clone(), clock),
            Computers::Demo => LibraryStore::of_a_demo(sent.clone(), clock),
        };
        self.open = Some(OpenStore {
            sent,
            cache,
            library: Arc::new(library),
        });
    }

    fn new_key(&mut self) -> Result<Zeroizing<Vec<u8>>, Error> {
        let key = self.sent()?.new_key()?;
        let bytes = Zeroizing::new(key.bytes().to_vec());
        self.new_key = Some(key);
        Ok(bytes)
    }

    fn keep_key(&mut self, wrapped: &[u8]) -> Result<Box<Unlocked>, Error> {
        let key = self.new_key.take();
        let key = key.ok_or_else(|| Error::System("there is no new key".into()))?;
        self.sent()?.keep_key(key, wrapped)?;
        self.unlocked().map(Box::new)
    }

    /// Puts the file aside and goes on with a new one. Nobody else has the store yet: there's a driver only when the keys are open.
    fn replace(
        &mut self,
        put_aside: fn(Sent) -> Result<(Sent, PutAside), Error>,
    ) -> Result<PutAside, Error> {
        let (sent, cache) = self.take_store()?;
        let (sent, aside) = put_aside(sent)?;
        // What the computers have said is nobody's any more. When it can't be deleted now, the next start does it.
        let _ = cache.clear();
        self.keep_open(sent, cache);
        self.alerts_are_of_an_earlier_account();
        Ok(aside)
    }

    fn write(&mut self, actions: Vec<StoreAction>) -> Result<(), Error> {
        self.unwritten.add(actions);
        self.write_what_is_left()
    }

    fn write_what_is_left(&mut self) -> Result<(), Error> {
        self.sent()?;
        let Some(OpenStore { sent, cache, .. }) = &self.open else {
            return Ok(());
        };
        // What the person has chosen comes first. When a computer was unpaired and the app ends in between, the next start
        // finds the rest.
        let left = &self.unwritten.for_sent;
        let mut for_sent = sort(left.clone()).0;
        let sent = keep_words(sent, left, &self.whereabouts, &mut for_sent)
            .and_then(|()| sent.write_settings(&for_sent));
        let cache = cache.write(&sort(self.unwritten.for_cache.clone()).1);
        self.unwritten.have_taken(sent.is_ok(), cache.is_ok());
        // Of `cache.db` nobody needs to know more than that the storage is full. Damage there mends itself.
        let cache = cache.map_err(|error| match error {
            Error::Full => Error::Full,
            other => Error::System(other.to_string()),
        });
        sent.and(cache)
    }

    fn notes_on(&self, document: &str) -> Result<NotesFound, Error> {
        let written = self.sent()?.notes_on(document)?;
        // They only save a moment, and can be read again from the computer.
        let reviews = self.cache()?.reviews_of(document).unwrap_or_default();
        Ok(NotesFound {
            written,
            reviews: reviews.into_iter().map(|kept| kept.record).collect(),
        })
    }

    fn keep_notes(&self, document: &str, what: KeptOf) -> Result<(), Error> {
        match what {
            KeptOf::Written(Some(notes)) => self.sent()?.save_notes(&notes),
            KeptOf::Written(None) => self.sent()?.delete_notes(document),
            KeptOf::Review {
                review,
                computer,
                record: Some(record),
            } => self.cache()?.keep_review(&KeptReview {
                review,
                document: document.to_owned(),
                computer,
                record,
            }),
            KeptOf::Review {
                review,
                record: None,
                ..
            } => self.cache()?.delete_review(document, &review),
        }
    }

    fn genome(&self, job: GenomeJob) -> (Option<Event>, Option<Error>) {
        let cache = self
            .sent()
            .map(|_| self.open.as_ref().map(|open| &open.cache));
        let cache = cache
            .and_then(|cache| cache.ok_or_else(|| Error::System("the store isn't open".into())));
        match job {
            GenomeJob::Read(fingerprint) => {
                let genome = cache.and_then(|cache| cache.genome(&fingerprint));
                let (genome, error) = match genome {
                    Ok(genome) => (genome, None),
                    Err(error) => (None, Some(error)),
                };
                let event = Event::GenomeRead(fingerprint, genome.map(Genome::from));
                (Some(event), error)
            }
            GenomeJob::Keep(fingerprint, genome) => {
                let kept = cache.and_then(|cache| cache.keep_genome(&fingerprint, &genome));
                let event = Event::GenomeKept(fingerprint, kept.is_ok());
                (Some(event), kept.err())
            }
            GenomeJob::WasUsed(fingerprint) => {
                let noted = cache.and_then(|cache| cache.genome_was_used(&fingerprint));
                (None, noted.err())
            }
            GenomeJob::Color(fingerprint, color) => {
                let kept = cache.and_then(|cache| cache.keep_color(&fingerprint, color));
                (None, kept.err())
            }
            GenomeJob::Delete(fingerprint) => {
                let deleted = cache.and_then(|cache| cache.delete_genome(&fingerprint));
                (None, deleted.err())
            }
        }
    }

    fn grant(&self, wish: &Wish) -> Result<(), Error> {
        let sent = self.sent()?;
        match wish {
            Wish::BellOrder(order) => {
                sent.write_settings(&sort(vec![StoreAction::BellOrder(*order)]).0)
            }
            Wish::AlertsOf(computer, on) => sent.keep_alerts_of(computer, *on),
            // It has an answer of its own.
            Wish::Draft(field, computer, draft) => {
                sent.save_draft(field, computer, draft).map(|_| ())
            }
            Wish::AddFile(field, computer, file, at) => sent.add_file(field, computer, file, *at),
            Wish::RemoveFile(field, file) => sent.remove_file(field, file.as_str()),
            Wish::Stage(share, file, at) => sent.stage(&text_of(*share), file, *at),
            Wish::Unstage(share) => sent.unstage(&text_of(*share)),
            Wish::ForgetLost => {
                sent.forget_put_aside()?;
                sent.forget_signed_out()
            }
        }
    }
}

/// One change of `chat_files` in the words of the store, which borrows what it writes.
enum FileLine<'a> {
    Upload(&'a FileId, &'a chat_files::Record),
    Replaced(SentFile, &'a chat_files::Record),
}

impl<'a> FileLine<'a> {
    fn of(change: &'a chat_files::Change) -> Self {
        match change {
            chat_files::Change::Upload { file, record } => Self::Upload(file, record),
            chat_files::Change::Replaced { file, record } => Self::Replaced(line_of(file), record),
        }
    }

    fn as_change(&self) -> FileChange<'_> {
        match self {
            Self::Upload(file, record) => FileChange::Upload {
                file: file.as_str(),
                upload: record.bytes(),
            },
            Self::Replaced(file, record) => FileChange::Replaced {
                file,
                upload: record.bytes(),
            },
        }
    }
}

/// How many bytes the files in a folder have. Without the folder that's none.
pub(crate) fn bytes_in(folder: &Path) -> u64 {
    let files = fs::read_dir(folder).into_iter().flatten().flatten();
    let sizes =
        files.filter_map(|file| Some(file.metadata().ok().filter(fs::Metadata::is_file)?.len()));
    sizes.sum()
}

/// Deletes everything in a folder. The folder stays, because the app may be writing into it.
fn empty(folder: &Path) {
    let files = fs::read_dir(folder).into_iter().flatten().flatten();
    for file in files {
        let _ = fs::remove_file(file.path());
    }
}

/// What the store has for the rules about new devices.
fn member_of(library: &LibraryStore) -> Result<Option<Member>, Error> {
    let Some(own_device) = library.own_device_id()? else {
        return Ok(None);
    };
    let seen = library.seen_notices()?.into_iter().map(|notice| Mark {
        notice_id: notice.notice_id,
        version: notice.version,
    });
    Ok(Some(Member {
        own_device,
        registration: library.approval_key()?,
        seen: seen.collect(),
        deletion: None,
    }))
}

/// Where what is about the deletion of the account stands among what is kept sealed under a name. No feature is called like that.
pub(crate) const OF_THE_ACCOUNT: &str = "account";
const DELETION: &str = "deletion";
const ASKING: &str = "deletion-sign-in";

fn keep_deletion(sent: &Sent, kept: Option<&KeptDeletion>) -> Result<(), Error> {
    let Some(KeptDeletion { view, is_read }) = kept else {
        return sent.drop_sealed_for_a_feature(OF_THE_ACCOUNT, DELETION);
    };
    let value = serde_json::to_vec(&(is_read, view));
    sent.seal_for_a_feature(&KeptOfFeature {
        feature: OF_THE_ACCOUNT.to_owned(),
        key: DELETION.to_owned(),
        computer: None,
        value: value.map_err(|_| Error::System("a deletion can't be written".into()))?,
    })
}

/// One that can't be read any more counts as none. The account is asked at each start anyway.
fn read_deletion(value: &[u8]) -> Option<Box<KeptDeletion>> {
    let (is_read, view) = serde_json::from_slice(value).ok()?;
    Some(Box::new(KeptDeletion { view, is_read }))
}

/// The open sign-in for asking for it. It stands beside the phone's own, so that neither can take the other's place.
fn keep_asking(sent: &Sent, record: Option<&SignIn>) -> Result<(), Error> {
    let Some(record) = record else {
        return sent.drop_sealed_for_a_feature(OF_THE_ACCOUNT, ASKING);
    };
    sent.seal_for_a_feature(&KeptOfFeature {
        feature: OF_THE_ACCOUNT.to_owned(),
        key: ASKING.to_owned(),
        computer: None,
        value: record.bytes().to_vec(),
    })
}

fn of_the_account<'a>(sealed: &'a [SealedOfFeature], key: &str) -> Option<&'a [u8]> {
    let mut all = sealed.iter();
    let its = all.find(|its| its.feature == OF_THE_ACCOUNT && its.key == key)?;
    its.value.as_deref().map(Vec::as_slice)
}

fn not_open() -> Error {
    Error::System("the store isn't open".into())
}

/// The computer that runs the Fonso which gets the notes on this document.
pub(crate) fn place_of_notes<'a>(
    document: &str,
    fonso: Option<&FonsoId>,
    whereabouts: &'a Whereabouts,
) -> Option<&'a ComputerKey> {
    match Document::from_key(document) {
        Some(Document::File { fonso, .. }) => whereabouts.fonsos.get(&fonso),
        Some(Document::Attachment { question, .. }) => {
            let its = fonso.and_then(|fonso| whereabouts.fonsos.get(fonso));
            its.or_else(|| whereabouts.questions.get(&question))
        }
        None => fonso.and_then(|fonso| whereabouts.fonsos.get(fonso)),
    }
}

/// Says for each computer that is to be forgotten which of its words stay, because what they are for is on another paired
/// computer by now.
fn keep_words(
    sent: &Sent,
    actions: &[StoreAction],
    whereabouts: &Whereabouts,
    for_sent: &mut ForSent,
) -> Result<(), Error> {
    let gone: Vec<&ComputerKey> = (actions.iter())
        .filter_map(|action| match action {
            StoreAction::Forget(computer) => Some(computer),
            _ => None,
        })
        .collect();
    for computer in &gone {
        for words in sent.words_on(computer)? {
            let on = match &words {
                Words::Draft(Field::Fonso(fonso)) => whereabouts.fonsos.get(fonso),
                Words::Draft(Field::Room(room)) => whereabouts.rooms.get(room),
                Words::Answer(question) => whereabouts.questions.get(question),
                Words::Notes { document, fonso } => {
                    place_of_notes(document, fonso.as_ref(), whereabouts)
                }
            };
            if let Some(on) = on.filter(|on| !gone.contains(on)) {
                for_sent.stays(words, on.clone());
            }
        }
    }
    Ok(())
}

/// What each file hasn't taken yet, the oldest first.
///
/// Each file has a list of its own. If `sent.db` refuses an unpairing that `cache.db` has taken, only `sent.db` gets it
/// again. The computer may have been paired anew by then, and what it has said since would be deleted from `cache.db`.
#[derive(Debug, Default, PartialEq)]
struct Unwritten {
    for_sent: Vec<StoreAction>,
    for_cache: Vec<StoreAction>,
}

impl Unwritten {
    fn add(&mut self, actions: Vec<StoreAction>) {
        for action in actions {
            match &action {
                StoreAction::Dock { .. }
                | StoreAction::BellOrder(_)
                | StoreAction::DockFilter(_) => self.for_sent.push(action),
                StoreAction::Part { .. }
                | StoreAction::LastAnswer { .. }
                | StoreAction::Memory(_)
                | StoreAction::Board(_)
                | StoreAction::BoardSeen { .. }
                | StoreAction::ForgetBoard(_)
                | StoreAction::Room(_)
                | StoreAction::RoomUsed { .. }
                | StoreAction::ForgetRoom(_) => self.for_cache.push(action),
                StoreAction::Forget(_) => {
                    self.for_sent.push(action.clone());
                    self.for_cache.push(action);
                }
            }
        }
        keep_the_last(&mut self.for_sent);
        keep_the_last(&mut self.for_cache);
    }

    /// Everything was offered to both files, and these have taken their part.
    fn have_taken(&mut self, sent: bool, cache: bool) {
        if sent {
            self.for_sent.clear();
        }
        if cache {
            self.for_cache.clear();
        }
    }

    fn is_empty(&self) -> bool {
        self.for_sent.is_empty() && self.for_cache.is_empty()
    }
}

/// Drops what a later action replaces, so that a storage that is full for hours doesn't fill the memory, too.
fn keep_the_last(actions: &mut Vec<StoreAction>) {
    let mut kept: Vec<StoreAction> = Vec::with_capacity(actions.len());
    for action in actions.drain(..) {
        kept.retain(|earlier| !replaces(&action, earlier));
        kept.push(action);
    }
    *actions = kept;
}

fn replaces(later: &StoreAction, earlier: &StoreAction) -> bool {
    use StoreAction as A;
    match (later, earlier) {
        (
            A::Part { computer, part, .. },
            A::Part {
                computer: its,
                part: other,
                ..
            },
        ) => computer == its && part == other,
        (A::LastAnswer { computer, .. }, A::LastAnswer { computer: its, .. }) => computer == its,
        (
            A::Forget(computer),
            A::Forget(its)
            | A::Part { computer: its, .. }
            | A::LastAnswer { computer: its, .. }
            | A::Board(KeptBoard { computer: its, .. })
            | A::BoardSeen { computer: its, .. }
            | A::Room(KeptRoom { computer: its, .. }),
        ) => computer == its,
        // There is one board for each Fonso, whatever computer it's from.
        (A::Board(KeptBoard { fonso, .. }) | A::ForgetBoard(fonso), earlier) => match earlier {
            A::Board(KeptBoard { fonso: its, .. })
            | A::BoardSeen { fonso: its, .. }
            | A::ForgetBoard(its) => fonso == its,
            _ => false,
        },
        (A::BoardSeen { fonso, .. }, A::BoardSeen { fonso: its, .. }) => fonso == its,
        (A::Room(KeptRoom { room, .. }) | A::ForgetRoom(room), earlier) => match earlier {
            A::Room(KeptRoom { room: its, .. })
            | A::RoomUsed { room: its, .. }
            | A::ForgetRoom(its) => room == its,
            _ => false,
        },
        (A::RoomUsed { room, .. }, A::RoomUsed { room: its, .. }) => room == its,
        (A::Memory(_), A::Memory(_))
        | (A::Dock { .. }, A::Dock { .. })
        | (A::DockFilter(_), A::DockFilter(_))
        | (A::BellOrder(_), A::BellOrder(_)) => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use phone_views::{BoardSeen, Part, SavedMemory};

    use super::*;

    fn part(computer: &str, body: &str) -> StoreAction {
        StoreAction::Part {
            computer: computer.into(),
            part: Part::Names,
            body: body.into(),
        }
    }

    fn answered(computer: &str, at: i64) -> StoreAction {
        StoreAction::LastAnswer {
            computer: computer.into(),
            at,
        }
    }

    fn dock(chosen: &str) -> StoreAction {
        StoreAction::Dock {
            order: Vec::new(),
            chosen: Some(chosen.into()),
        }
    }

    fn board(computer: &str, fonso: &str, body: &str) -> StoreAction {
        StoreAction::Board(KeptBoard {
            computer: computer.into(),
            fonso: fonso.into(),
            version: None,
            body: body.into(),
            seen: SEEN,
        })
    }

    const SEEN: BoardSeen = BoardSeen {
        at: 1,
        row: None,
        used: 1,
    };

    fn seen(computer: &str, fonso: &str) -> StoreAction {
        StoreAction::BoardSeen {
            computer: computer.into(),
            fonso: fonso.into(),
            seen: SEEN,
        }
    }

    fn room(computer: &str, room: &str, used: i64) -> StoreAction {
        StoreAction::Room(KeptRoom {
            room: room.into(),
            computer: computer.into(),
            body: b"events"[..].into(),
            used,
        })
    }

    fn used(room: &str, used: i64) -> StoreAction {
        StoreAction::RoomUsed {
            room: room.into(),
            used,
        }
    }

    #[test]
    fn of_the_rooms_that_are_left_each_stands_there_once() {
        let mut left = Unwritten::default();
        left.add(vec![room("studio", "rm_1", 1), room("studio", "rm_2", 2)]);
        left.add(vec![used("rm_1", 3), used("rm_1", 4)]);
        let expected = [
            room("studio", "rm_1", 1),
            room("studio", "rm_2", 2),
            used("rm_1", 4),
        ];
        assert_eq!(left.for_cache, expected);
        // Another computer serves the first one now.
        left.add(vec![room("workshop", "rm_1", 5), forget("studio")]);
        assert_eq!(
            left.for_cache,
            [room("workshop", "rm_1", 5), forget("studio")]
        );
        left.add(vec![StoreAction::ForgetRoom("rm_1".into())]);
        let expected = [forget("studio"), StoreAction::ForgetRoom("rm_1".into())];
        assert_eq!(left.for_cache, expected);
    }

    fn forget(computer: &str) -> StoreAction {
        StoreAction::Forget(computer.into())
    }

    #[test]
    fn each_file_gets_again_exactly_what_it_refused() {
        let memory = || StoreAction::Memory(SavedMemory::default());
        let order = || StoreAction::BellOrder(BellOrder::NewestFirst);
        let table = [
            // The action, and whether it's for `sent.db` and for `cache.db`.
            (part("studio", "names"), false, true),
            (answered("studio", 1), false, true),
            (memory(), false, true),
            (board("studio", "ada", "board"), false, true),
            (seen("studio", "ada"), false, true),
            (StoreAction::ForgetBoard("ada".into()), false, true),
            (room("studio", "rm_1", 1), false, true),
            (used("rm_1", 2), false, true),
            (StoreAction::ForgetRoom("rm_1".into()), false, true),
            (dock("ada"), true, false),
            (order(), true, false),
            (forget("studio"), true, true),
        ];
        for (action, is_for_sent, is_for_cache) in table {
            for (sent, cache) in [(true, true), (true, false), (false, true), (false, false)] {
                let mut left = Unwritten::default();
                left.add(vec![action.clone()]);
                left.have_taken(sent, cache);
                let again = |is_for: bool, taken: bool| {
                    let is_left = is_for && !taken;
                    is_left.then(|| action.clone()).into_iter().collect()
                };
                let expected = Unwritten {
                    for_sent: again(is_for_sent, sent),
                    for_cache: again(is_for_cache, cache),
                };
                assert_eq!(left, expected, "{action:?}, taken by {sent} and {cache}");
                assert_eq!(left.is_empty(), expected == Unwritten::default());
            }
        }
    }

    #[test]
    fn of_the_boards_that_are_left_each_fonso_keeps_one() {
        let mut left = Unwritten::default();
        left.add(vec![
            board("studio", "ada", "old"),
            seen("studio", "ada"),
            board("studio", "bo", "bo's"),
        ]);
        left.add(vec![seen("studio", "ada")]);
        let expected = [
            board("studio", "ada", "old"),
            board("studio", "bo", "bo's"),
            seen("studio", "ada"),
        ];
        assert_eq!(left.for_cache, expected);
        // It has moved, and there is one board for each Fonso.
        left.add(vec![board("workshop", "ada", "new"), forget("studio")]);
        let expected = [board("workshop", "ada", "new"), forget("studio")];
        assert_eq!(left.for_cache, expected);
        left.add(vec![StoreAction::ForgetBoard("ada".into())]);
        let expected = [forget("studio"), StoreAction::ForgetBoard("ada".into())];
        assert_eq!(left.for_cache, expected);
    }

    #[test]
    fn of_what_is_left_only_the_newest_stays_and_in_its_order() {
        let mut left = Unwritten::default();
        left.add(vec![
            part("studio", "old"),
            part("workshop", "old"),
            dock("ada"),
        ]);
        left.have_taken(false, false);
        left.add(vec![
            part("studio", "new"),
            answered("studio", 1),
            dock("lin"),
        ]);
        let expected = [
            part("workshop", "old"),
            part("studio", "new"),
            answered("studio", 1),
        ];
        assert_eq!(left.for_cache, expected);
        assert_eq!(left.for_sent, [dock("lin")]);

        // Nothing from before an unpairing is left, and what comes after it stays behind it.
        left.add(vec![forget("studio"), part("studio", "paired anew")]);
        let expected = [
            part("workshop", "old"),
            forget("studio"),
            part("studio", "paired anew"),
        ];
        assert_eq!(left.for_cache, expected);
        assert_eq!(left.for_sent, [dock("lin"), forget("studio")]);
    }
}
