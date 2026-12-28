//! Turns the answers of a person's computers into Rust types, and does nothing else.
//!
//! Each answer is the JSON body of one call or one notice of a watch. The crate has no connection, clock, file
//! access or thread, and it decides nothing: what an answer means for a screen, when to ask again and which of two
//! computers is right belong to the crates above it.
//!
//! | Service call | Read with | Gives |
//! |---|---|---|
//! | `agent.fleet_identity` | [`read_fleet_identity`] | names, pictures, labels |
//! | `agent.where_many` | [`read_where_many`] | [`Place`]: which computer holds each Fonso |
//! | `fleet.status` | [`read_fleet_status`] | [`FullFleet`], which becomes a [`FleetList`] |
//! | `fleet.status_watch` | [`read_fleet_notice`] | [`FleetNotice`], which changes a [`FleetList`] |
//! | `ask.list_pending_for_user` | [`read_asks`] | [`AskRow`]: questions waiting for the person |
//! | `ask.watch_pending_for_user` | [`read_ask_notice`] | [`AskNotice`], which changes an [`AskList`] |
//! | `consent.list_pending` | [`read_approvals`] | [`ApprovalRow`]: approvals waiting for the person |
//! | `consent.watch_pending` | [`read_approval_notice`] | [`ApprovalNotice`], which changes an [`ApprovalList`] |
//! | `rooms.list_for_user` | [`read_rooms`] | [`RoomRow`]: the person's rooms, and [`PendingRoom`]: those being made |
//! | `rooms.watch_for_user` | [`read_room_notice`] | [`RoomNotice`], which changes a [`RoomList`] |
//! | `callosum.own_proof_read` | [`read_own_proof`] | [`OwnProof`]: whether the computer accepts this phone |
//! | `callosum.restore_read`, `callosum.restore_watch` | [`restore::read`] | a whole restore status |
//! | `push.sender_keys` | [`read_sender_keys`] | [`NamedSenderKeys`]: the keys that the computer signs its alerts with, and what else it wants to hear about |
//! | `push.secrets_read` | [`read_push_secrets`] | [`PushSecret`]: what a computer and this phone alone know, for sealing alerts |
//! | `push.sender_key_ack` | [`read_sender_key_ack`] | the id of the key that it seals with for this phone |
//! | `presence.report` | nothing: a computer has only taken it, or refuses it | [`person_is`] writes it: where the person is |
//! | `upload.begin` | [`read_begun_upload`] | [`BegunUpload`]: a file that comes in pieces, and what the model takes |
//! | `upload.chunk`, `upload.status` | [`read_committed`] | how much of it is there |
//! | `upload.finish` | [`read_finished_upload`] | [`FinishedUpload`]: what a message names, or a path in the project |
//! | `upload.place` | [`read_placed_upload`] | the path in the project |
//! | `upload.abort` | [`read_aborted_upload`] | whether there was something to throw away |
//! | `attachment.begin` | [`read_begun_attachment`] | [`BegunAttachment`]: a photo for an answer, and how large its pieces are |
//! | `attachment.append` | [`read_landed_piece`] | which piece is there now |
//! | `attachment.status` | [`read_attachment_status`] | [`AttachmentStatus`]: which pieces are there |
//! | `attachment.commit` | [`read_committed_attachment`] | [`CommittedAttachment`]: whether an answer can name it |
//! | `session.details`, its `attachments` | [`read_attachment_limits`] | [`AttachmentLimits`]: what a chat takes in one message |
//! | `callosum.consent_key_status`, `callosum.consent_key_register` | [`read_consent_key`] | whether the computer has the key with which this phone signs approvals |
//! | `callosum.tap_key_status`, `callosum.tap_key_register` | [`read_consent_key`], too | whether it has the second key, which signs without asking the person |
//! | `secret.phone_keys_register` | [`read_phone_keys_registered`] | whether the vault has this phone's keys |
//! | `secret.approve` | [`read_secret_approval`] | [`RequestResult`]: what the vault has granted |
//! | `page.bundle` | [`read_page_bundle`] | [`PageBundle`]: a page of the web that a Fonso has made, sealed |
//! | the artifact that it names | [`read_page_manifest`] | [`PageManifest`]: the files that this page may have |
//! | `access.approve` | [`read_access_approval`] | the request that the vault has granted |
//! | `usage.use_saved_reset` | [`SavedResetReply::read`] | [`SavedResetReply`]: whether a saved reset was used, or why not |
//!
//! What a refusal says about a Fonso that moves is an [`OnAMove`], whichever service has refused.
//!
//! # Lists with a watch
//!
//! [`AskList`], [`RoomList`] and [`ApprovalList`] take the notices of a watch and the whole answers, in the order in
//! which they come. They never ask for anything themselves. They say when the whole list has to be read
//! (`must_be_read`) and from where to open the watch again (`cursor`), and the caller does it when it sees fit.
//!
//! # What reading leaves out
//!
//! Lists are read row by row. A row that can't be read is left out of the list and returned beside it as an
//! [`Unreadable`], because it may still wait for the person. Unknown fields are ignored. An unknown word in a field
//! that has a set of words is kept as `Other`. Only an answer that isn't the expected shape at all is an
//! [`Unexpected`]. The keys of a computer, what a vault has granted and the files of a sealed page are the exceptions: they
//! are read as a whole or not at all.
//!
//! A body may be the bare answer or stand inside `{"result": ...}`; every function takes both.
//!
//! # What a call is
//!
//! [`operations`] names every operation that this app calls, and says of each whether it's a question, a change or a watch.
//!
//! # Paths
//!
//! [`paths`] knows how a path begins on each kind of computer, what its last part is, and which ones a phone never opens.

#[macro_use]
mod words;

mod answer;
mod approval_list;
mod approvals;
mod asks;
mod attachments;
mod consent_key;
mod fleet_list;
mod fleet_row;
mod identity;
mod models;
mod moments;
mod moves;
pub mod operations;
mod own_proof;
mod pages;
pub mod parts;
mod persona;
mod places;
mod presence;
mod push_secrets;
pub mod restore;
mod rooms;
mod routing;
mod saved_resets;
mod sender_keys;
mod served;
/// The names of the services on a computer.
pub mod services;
mod shown;
mod tap_key;
mod uploads;
mod vault;
mod watched_list;

pub use answer::{Conditional, Listed, Unexpected, Unreadable};
pub use approval_list::{ApprovalList, ApprovalNotice, ApprovalNoticeKind, read_approval_notice};
pub use approvals::{ApprovalPage, ApprovalRow, read_approval, read_approvals};
pub use asks::{
    ASK_FEATURES, AskList, AskNotice, AskRow, SilenceMode, SilencePolicy, ask_get, read_ask,
    read_ask_notice, read_asks,
};
pub use attachments::{
    ATTACHMENT_APPEND, ATTACHMENT_BEGIN, ATTACHMENT_BYTES, ATTACHMENT_COMMIT, ATTACHMENT_STATUS,
    AttachmentRefusal, AttachmentState, AttachmentStatus, BegunAttachment, CommittedAttachment,
    LEAST_ATTACHMENT_PIECE, MEDIA_APPEND, NewAttachment, attachment_piece, named_attachment,
    read_attachment_status, read_begun_attachment, read_committed_attachment, read_landed_piece,
};
pub use consent_key::{
    CONSENT_KEY_REGISTER, CONSENT_KEY_STATUS, ConsentKey, ConsentKeyRefusal, ConsentKeyState,
    consent_key, read_consent_key, read_refused_key,
};
pub use fleet_list::{
    FleetChanges, FleetList, FleetNotice, FleetNoticeKind, FullFleet, read_fleet_notice,
    read_fleet_status,
};
pub use fleet_row::{
    Activity, ApplyMode, Board, FleetRow, HarnessSwitch, Held, HeldState, Hold, HoldClaim,
    HoldHolder, HoldLayer, LaneSummary, LastTurnFailed, PlanApplies, Project, ReleaseReason,
    ReleasedHere, ReportLink, Repository, RowGroup, RunningWork, Seat, Session, SwitchState,
    WaitingPlan, Workspace,
};
pub use identity::{FleetIdentity, read_fleet_identity};
pub use models::WhyEmpty;
pub use moments::read_moment;
pub use moves::OnAMove;
pub use own_proof::{OwnProof, ProofReason, ProofState, read_own_proof};
pub use pages::{
    ManifestFile, OmissionReason, PAGE_BUNDLE, PageBundle, PageBundleReply, PageManifest,
    PageNetwork, PageOmission, PageRefusal, PageTarget, read_page_bundle, read_page_manifest,
};
pub use persona::{PersonaIdentity, PersonaInfo, PersonaSource};
pub use places::{Place, PlaceStatus, read_where_many};
pub use presence::{PERSON_HOLDS, PRESENCE_REPORT, PersonIs, person_is};
pub use push_secrets::{PushSecret, SECRETS_READ, read_push_secrets};
pub use rooms::{
    PendingRoom, PendingRoomState, RoomList, RoomNotice, RoomRow, Rooms, read_room,
    read_room_notice, read_rooms,
};
pub use routing::{ROUTE_RETRIES, route_retry_delay};
pub use saved_resets::{SavedReset, SavedResetReply, Settles, USE_SAVED_RESET};
pub use sender_keys::{
    NamedSenderKeys, SENDER_KEY_ACK, SENDER_KEYS, SenderKey, SenderKeyRefusal, SenderKeyState,
    acknowledged_keys, is_key_id, is_seal_key, read_sender_key_ack, read_sender_keys,
};
pub use served::read_served_time;
pub use service_answers::{
    ACCESS_APPROVE, ApprovalState, Json, RefusalClass, RequestResult, SECRET_APPROVE, VaultCode,
    VaultRefusal, VaultReply, paths, read_access_approval, read_secret_approval, vault_sentence,
};
pub use shown::{ListChanges, ReadMark};
pub use tap_key::{TAP_KEY_REGISTER, TAP_KEY_STATUS, TapKeyReason, TapKeyRefusal, tap_key};
pub use uploads::{
    AttachmentLimits, BegunUpload, FinishedUpload, FolderRefusal, NewUpload, RefusedUpload,
    UPLOAD_ABORT, UPLOAD_BEGIN, UPLOAD_CHUNK, UPLOAD_FINISH, UPLOAD_PLACE, UPLOAD_STATUS,
    UploadDestination, UploadRefusal, named_upload, read_aborted_upload, read_attachment_limits,
    read_begun_upload, read_committed, read_finished_upload, read_placed_upload,
    read_refused_upload, upload_piece,
};
pub use vault::{
    PHONE_KEYS_REGISTER, PhoneKeysStatus, phone_keys, read_phone_keys_registered, vault_sync_is_off,
};
pub use watched_list::{NoticeKind, WatchNotice, WatchedList};

/// The types of the shared crate for names and places that the answers here are made of.
pub use cortexkit_agent_identity::{
    AgentFleetIdentityReply, AgentMoving, FleetAgentIdentity, FleetAgentRole, FleetAvatar,
    FleetAvatarType, FleetProject, FleetWorkspace, MoveDiagnostic, MoveError, MoveErrorCode,
    MoveReason, MoveSide, MoveStatus, MoveStep, MoveWarning, MoveWarningCode, Presence,
    is_valid_box_id,
};
