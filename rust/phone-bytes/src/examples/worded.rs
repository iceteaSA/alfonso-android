//! Pages that a test of the screens has made by hand, with the words that the app really has for them. So the pictures show the sentences of the
//! shared rules in each language, and nobody writes them down a second time in Kotlin.
//!
//! Kotlin sends the page as JSON: a list with the name of the class first and its members behind it, in the order in which they stand in Rust.
//! What doesn't cross to Kotlin is missing there, and stands as an extra member below.

use std::sync::Arc;

use card_words::filed;
use permission_words::permissions::Around;
use permission_words::{App, CheckBy, Device, Language};
use phone_all::{AnswerWords, FoldersPage, FoldersWords, HistoryPage, HistoryWords, OpenAnswer};
use phone_approval::{At, CardText, Kind, NoCheck, Paragraph, Part, PathStep, Target};
use phone_core::{
    Batch, Content, Given, Next, PermissionsFacts, PermissionsFound, PermissionsShown, View,
};
use phone_permissions as allowed;
use phone_views::Now;
use sentences::{Of, Piece, Sentence, TimeForm};
use serde_json::Value;

use super::Example;
use crate::features::OfFeature;
use crate::phone::Down;

/// Something that Kotlin has written down.
trait Told: Sized {
    fn told(from: &Value) -> Self;
}

impl Told for bool {
    fn told(from: &Value) -> Self {
        from.as_bool().unwrap_or_default()
    }
}

impl Told for i64 {
    fn told(from: &Value) -> Self {
        from.as_i64().unwrap_or_default()
    }
}

impl Told for u64 {
    fn told(from: &Value) -> Self {
        i64::told(from).unsigned_abs()
    }
}

impl Told for u32 {
    fn told(from: &Value) -> Self {
        i64::told(from).try_into().unwrap_or_default()
    }
}

/// A text, also one that has a type of its own in Kotlin.
fn text(from: &Value) -> &str {
    let inside = || from.get(1).and_then(Value::as_str);
    from.as_str().or_else(inside).unwrap_or_default()
}

/// The same for a number.
fn number(from: &Value) -> u64 {
    u64::told(from.get(1).unwrap_or(from))
}

impl Told for String {
    fn told(from: &Value) -> Self {
        text(from).to_owned()
    }
}

impl Told for Arc<str> {
    fn told(from: &Value) -> Self {
        text(from).into()
    }
}

impl<T: Told> Told for Option<T> {
    fn told(from: &Value) -> Self {
        (!from.is_null()).then(|| T::told(from))
    }
}

impl<T: Told> Told for Vec<T> {
    fn told(from: &Value) -> Self {
        from.as_array().into_iter().flatten().map(T::told).collect()
    }
}

impl<T: Told> Told for Arc<[T]> {
    fn told(from: &Value) -> Self {
        Vec::told(from).into()
    }
}

impl<T: Told> Told for Arc<T> {
    fn told(from: &Value) -> Self {
        Self::new(T::told(from))
    }
}

impl<T: Told> Told for Box<T> {
    fn told(from: &Value) -> Self {
        Self::new(T::told(from))
    }
}

impl<A: Told, B: Told> Told for (A, B) {
    fn told(from: &Value) -> Self {
        (A::told(&from[1]), B::told(&from[2]))
    }
}

macro_rules! texts {
    ($($type:ty),* $(,)?) => {$(
        impl Told for $type {
            fn told(from: &Value) -> Self {
                text(from).into()
            }
        }
    )*};
}

texts!(
    allowed::ComputerKey,
    allowed::FonsoId,
    allowed::RowKey,
    phone_folders::RowKey,
);

macro_rules! numbers {
    ($($type:path),* $(,)?) => {$(
        impl Told for $type {
            fn told(from: &Value) -> Self {
                $type(number(from))
            }
        }
    )*};
}

numbers!(
    allowed::QuestionId,
    phone_history::QuestionId,
    phone_folders::SheetId,
);

impl Told for allowed::TheirWords {
    fn told(from: &Value) -> Self {
        Self::of(text(from), 10_000).expect("a computer has written something")
    }
}

/// `Name { members in order; extra: value }`
macro_rules! structs {
    ($($type:path { $($member:ident),* $(; $($extra:ident: $value:expr),*)? })*) => {$(
        impl Told for $type {
            fn told(from: &Value) -> Self {
                let mut at = 0;
                $(
                    at += 1;
                    let $member = Told::told(&from[at]);
                )*
                let _ = at;
                Self { $($member,)* $($($extra: $value,)*)? }
            }
        }
    )*};
}

/// One variant, as `Name`, `Name { members; extra: value }` or `Name(members; value)`.
macro_rules! variant {
    ($from:ident $name:ident) => {
        Self::$name
    };
    ($from:ident $name:ident { $($member:ident),* $(; $($extra:ident: $value:expr),*)? }) => {{
        let mut at = 0;
        $(
            at += 1;
            let $member = Told::told(&$from[at]);
        )*
        let _ = at;
        Self::$name { $($member,)* $($($extra: $value,)*)? }
    }};
    ($from:ident $name:ident ( $($member:ident),* $(; $($value:expr),*)? )) => {{
        let mut at = 0;
        $(
            at += 1;
            let $member = Told::told(&$from[at]);
        )*
        let _ = at;
        Self::$name($($member,)* $($($value,)*)?)
    }};
}

macro_rules! enums {
    ($($type:path { $($name:ident $({ $($members:tt)* })? $(( $($values:tt)* ))?),* $(,)? })*) => {$(
        impl Told for $type {
            fn told(from: &Value) -> Self {
                let name = from.as_str().or_else(|| from[0].as_str()).unwrap_or_default();
                match name {
                    $(stringify!($name) => variant!(from $name $({ $($members)* })? $(( $($values)* ))?),)*
                    _ => panic!("{} has no {name}", stringify!($type)),
                }
            }
        }
    )*};
}

// Sentences

structs! {
    Sentence { language, pieces }
    filed::Paragraph { lines }
    allowed::PermissionText { subject, scope, line, removal_note }
}

enums! {
    Language { English, Turkish, Spanish, German, French, SimplifiedChinese }
    Piece {
        Words(text), Name { text, of, id }, Quote { text, from }, Count(count), Size(bytes), Money { nanos, currency },
        Time { at, form }, Countdown { until }, Duration(millis),
    }
    Of { Fonso, Computer, Project, Provider, Program, Module, Model, Other, Workspace, Plugin, Address }
    TimeForm { Moment, Day, Left }
}

// The permissions

structs! {
    allowed::ComputerName { key, name, mark }
    allowed::WhichComputer { paired, name, short_id }
    allowed::Module { id, name }
    allowed::HolderRow { key, name, needs_id, count }
    allowed::Row {
        key, parent, holder, held_by, through_worker, subject, sentence, line, read, module, identity, broad, effect, everywhere, counts,
        methods, mail, ends, fonso_is_on, places, elsewhere, revoked, removed_only_on, offer
    }
    allowed::Ends { at, over, with }
    allowed::MailRule { account, from, to, connection, sent_from, reads_like_another }
    allowed::Place { computer, seen, state, stopped_by, waiting, can_confirm, problem, read_problem }
    allowed::OtherRow { row, holder, words, names_actions, mail }
    allowed::RemovalOn { computer, state }
    allowed::AllowedOn { computer, state }
    allowed::Elsewhere { computer, state, why }
    allowed::Said { id, computer, module, subject, message; why: None }
    allowed::WentBackNotice { computer, to_ms, noticed_at_ms, can_dismiss }
    allowed::ConfirmAll { computer, count }
    allowed::Page { holders, nothing, checked_at, notes, said, went_back }
    allowed::HolderPage { holder, rows, checked_at, notes, said, changes_at, confirm_all }
    allowed::Found { holder, rows }
    PermissionsFound { text, found, checked_at, notes, said }
    allowed::Question {
        id, change, row, holder, holder_name, needs_id, held_by, subject, sentence, names_actions, read, mail, removal_note,
        asks_again, counts_again, choices, fleet_targets, silent, elsewhere; also_ends: Vec::new()
    }
    allowed::Sheet {
        id, change, computer, holder, holder_name, needs_id, parts, belongs_together, waiting, left_out, asks_again, counts_again, not_known,
        state
    }
    allowed::SheetPart { lines, computers, ends_at_ms }
    allowed::LeftOut { row, why }
    phone_signed::PermissionLine { text, leaves_out }
    phone_signed::Computer { machine_id, short_id, name, named_by, needs_id }
}

enums! {
    allowed::HolderKey {
        Fonso(id), FonsoAndWorkers(id), AnyFonso, Project(folder), Modules, Installed(id), Programs, Flows, Yours, Others,
    }
    allowed::PermissionIdentity { GitHub, Plugin { id } }
    allowed::Effect { Allowed, Refused, Unknown }
    allowed::EndsWith { Worker, FlowVersion, Itself }
    allowed::Mail { Rule(rule), Unreadable { id } }
    allowed::MailTo { Address(address), AnyoneAt(domain), Anyone, RepliesTo(address) }
    allowed::Waiting { NeedsCheck, Other }
    allowed::StoppedBy { Refusal(other), Another }
    allowed::Seen { WithTheList, NotSince(at) }
    allowed::PlaceState {
        Allowed, Revoking { asks_the_person }, Revoked { stopping; why: None }, Pending { since, message; why: None }, NotKnown, NotReached,
        NotRevoked(why; None), Kept(kept), Signed { change, state },
    }
    allowed::SignedChange { Confirm, AllowAgain }
    allowed::SignedState { UnderWay, Unsure, Telling, Refused, NotReached, NotKnown }
    allowed::NotRevoked { NotVerified, RowChanged, Unavailable, Refused { code } }
    allowed::Kept { Here, Removing { on }, Everywhere { on }, Failed { on }, Unreadable }
    allowed::RemovalState { Removed, Queued, Pending, NotConfirmed, Other }
    allowed::AllowedState { Active, Removed, Expired, Replaced, Queued, Pending, NotConfirmed, Refused, Other }
    allowed::NotHere { NotPaired, NotRead, NotKnown, NotThereYet }
    allowed::Offer { Revoke, AllowAgain, OnComputer, Nothing }
    allowed::Note {
        NotYetRead { computer, since }, Silent { computer, since; why: None }, NotAllowed { computer; why: None },
        StillStarting { computer, takes_long }, ModuleOff { computer, module, read_at; why: None }, ModuleUnread { computer, module, has_older_rows; why: None }, NotKept { computer, module, count },
        ModuleIncomplete { computer, module }, RowsUnreadable { computer, module, count },
    }
    PermissionsShown { Holders(page), Holder(page), Search(found), Question }
    allowed::Asking {
        Reading, Ask(question), Sign(sheet), NothingLeft(rows), CantSign { computer; why: None }, Over, NotHere,
        NoAnswer { computer; why: None }, NotAllowed { computer; why: None }, CantRead { computer, module; why: None },
    }
    allowed::Change { Revoke, AllowAgain }
    allowed::Choice { Everywhere, These { computers }, Only(computer) }
    allowed::SheetState { Ready, Signing, NotSigned(why) }
    allowed::NotSigned { NotVerified, Time(state), NotPossible }
    allowed::WhyLeftOut { Changed, ModuleAway { module, computer }, NotReady, NotBefore(at), NotPossible }
    phone_signed::TimeState { Open, CheckClock, PermissionOver, DeliveryOver, RequestOver }
    phone_approval::NotHere {
        Preparing, NoScreenLock, NoFinger, NoSensor, NotAccepted, NotAcceptedAtTheVault, VaultTakesNoPhones, VaultRefusesThisPhone,
        VaultWantsAWord { phone }, VaultIsElsewhere,
    }
}

// The history

structs! {
    CardText { text, at }
    Target { kind, label, id, is_named }
    Paragraph { parts }
    PathStep { parts }
    phone_history::Page {
        rows, choices, is_about_one, fonsos, is_reading, is_refreshing, more, empty, notes, can_delete, deletions
    }
    phone_history::Choices { by, fonso }
    phone_history::Note { computer, why, down_to }
    phone_history::Row { key, at, who, for_whom, what, asked, given, by, computer, wording }
    phone_history::Named { id, name }
    phone_history::Given { effect, answer }
    phone_history::Deletion { computer, state, is_over }
    phone_history::Question { id, computer }
    phone_history::Detail { label, text, is_command }
    phone_history::Answer {
        key, at, computer, who, for_whom, what, summary, title, prompt, target, facts, details, refused, picked, given, by, is_verified,
        is_shortened, is_incomplete, permissions_of, wording
    }
}

enums! {
    At { Card(path), Piece, AsWritten }
    Part { Words(text), Code(text), Lookalike(text) }
    Kind {
        Consent, ToolPermission, MacosPermission, SandboxEscape, Install, FlowDecision, Permission, Settings, SecretUse, VaultAccess,
        RecoveryTransfer, RecoveryFile, Other(text),
    }
    NoCheck { NoScreenLock, NoFinger, NoSensor, KeyGone, Other }
    phone_history::Whose { You, YourFonsos, Everybody }
    phone_history::More { None, Can, Loading }
    phone_history::Empty { NothingYet, NoneOfThese }
    phone_history::Missing { Unreached, NeedsUpdate, Refused { code; why: None }, Unreadable, Reading, Entries(count) }
    phone_history::Who { Fonso(named), Worker { of, title }, Other(text), NotNamed }
    phone_history::What { Request(kind), PermissionGiven, DenialLifted, PermissionRemoved, HistoryDeleted }
    phone_history::Effect { Allowed, NotAllowed, AllowedAgain, Revoked, Removed, Deleted, NotKnown }
    phone_history::By { You(device), Fonso(named), NotKnown }
    phone_history::Device { ThisPhone, Other { name, kind }, AlfonsoOn(name), NoLongerPaired { name, kind }, NotKnown }
    phone_history::DeviceKind { Computer, Phone, NotKnown }
    phone_history::Deleting {
        Verifying, Sending, Checking, Done, NotVerified, NoCheck(why), NotReached, StillThere, NotKnown, Refused { code; why: None },
    }
}

impl Told for phone_history::EntryWording {
    fn told(from: &Value) -> Self {
        let code = text(&from[1]);
        Self {
            // The rules only have the codes of the languages that the app speaks.
            language: ["en", "tr", "es", "de", "fr"]
                .into_iter()
                .find(|known| *known == code)
                .unwrap_or("zh-Hans"),
            texts: Told::told(&from[2]),
        }
    }
}

// The folders

structs! {
    phone_folders::Page {
        computer, workspaces, projects, nothing, is_reading, trouble, unreadable, tapped, was_changed, sheet; causes: None
    }
    phone_folders::Row { key, name, path, state, why; causes: None }
    phone_folders::Tapped { kind, name, path, state; causes: None }
    phone_folders::Sheet { id, kind, name, path, state }
    phone_views::ComputerName { name, mark }
}

enums! {
    phone_folders::Trouble { Away, NotOffered, NoAnswer, Refused, Unreadable }
    phone_folders::Kind { Workspace, Project }
    phone_folders::State { Approved, ToApprove, Waiting, Reading, NotNow(why), CannotVerify }
    phone_folders::NotNow { Away, NotOffered, NotRead }
    phone_folders::Why { Changed, Declined, NoCheck, Refused, NotSent, NotConfirmed }
    phone_folders::TappedState { Waiting, Reading, Ended(why) }
    phone_folders::SheetState { Reading, Ready, NotRead, Away, NotOffered, Changed, CannotVerify }
}

/// The page in these bytes, with its words. Its Fonsos have no faces, and no computer has given a reason.
///
/// # Panics
///
/// When it can't be read, because the test has to hear of that.
pub fn page(told: &[u8]) -> Example {
    let told: Value = serde_json::from_slice(told).expect("JSON");
    let language = phone_causes::app_language(text(&told["language"]));
    let check = match text(&told["check"]) {
        "Fingerprint" | "Face" | "ScreenLock" => CheckBy::Icon,
        _ => CheckBy::ThenVerify,
    };
    match text(&told["page"]) {
        "permissions" => {
            let facts = permissions(&told, language, check);
            let batch = Batch {
                view: View::Permissions,
                revision: 1,
                content: Content::Permissions(1, Box::new(facts)),
            };
            made(batch, None)
        }
        "history" => {
            let its: phone_history::Page = Told::told(&told["its"]);
            let question: Option<phone_history::Question> = Told::told(&told["question"]);
            let answer: Option<phone_history::Answer> = Told::told(&told["answer"]);
            let answer = answer.map(|its| {
                Arc::new(OpenAnswer {
                    words: AnswerWords::new(&its, language),
                    its,
                    face: None,
                })
            });
            let page = HistoryPage {
                words: Arc::new(HistoryWords::of(&its, question.as_ref(), language, check)),
                its: Arc::new(its),
                answer,
                question,
                faces: Arc::new([]),
                troubles: Arc::new([]),
            };
            feature("history", phone_all::Page::History(page))
        }
        "folders" => {
            let its: phone_folders::Page = Told::told(&told["its"]);
            let on: Arc<phone_views::ComputerName> = Told::told(&told["on"]);
            let is_starting = bool::told(&told["isStarting"]);
            let is_explained = bool::told(&told["isExplained"]);
            let words = FoldersWords::new(&its, &on, is_starting, is_explained, language);
            let page = FoldersPage {
                on,
                is_starting,
                words: Arc::new(words),
                its: Arc::new(its),
                trouble: None,
                row_troubles: Arc::new([]),
                tapped_troubles: Arc::new([]),
            };
            feature("folders", phone_all::Page::Folders(page))
        }
        "verify" => {
            use phone_verify::{Approve, Asks, Back, Close, Decline, Scope, Sheet, SheetId, Stage};

            let name = text(&told["computer"]);
            let computer = text(&told["key"]);
            let asked_by = text(&told["askedBy"]);
            let on = card_words::on_computer(name, Some(computer), language);
            let words = card_words::read_beside(
                text(&told["summary"]),
                &told["words"],
                asked_by,
                &on,
                &card_words::Reader {
                    language,
                    names: &(),
                },
            )
            .expect("the recorded verification question has display words");
            let sheet = Sheet {
                id: SheetId(1),
                computer: computer.to_owned(),
                asked_by: Some(asked_by.to_owned()),
                asks: Asks::Words(words.into()),
                scope: Scope::AllDevices,
                ends_at: None,
                stage: Stage::Open,
                key_note: None,
                approve: Approve::Works,
                decline: Decline::Works,
                close: Some(Close::WithoutAnswering),
                back: Back::Closes,
                failure: None,
                works_from: 0,
            };
            feature(
                "verify",
                phone_all::Page::Verify(phone_all::verify::VerifyPage {
                    sheet: Some(Arc::new(sheet)),
                    computer: None,
                    said: None,
                }),
            )
        }
        other => panic!("no page is called {other:?}"),
    }
}

fn permissions(told: &Value, language: Language, check: CheckBy) -> PermissionsFacts {
    let mut shown: PermissionsShown = Told::told(&told["shown"]);
    let asking: Option<allowed::Asking> = Told::told(&told["asking"]);
    let cannot_sign: Option<phone_approval::NotHere> = Told::told(&told["cannotSign"]);
    let fonsos: Vec<(String, String)> = Told::told(&told["fonsos"]);
    let fonso = |id: &str| {
        let mut all = fonsos.iter();
        all.find(|(its, _)| its == id).map(|(_, name)| name.clone())
    };
    let app = App {
        language,
        check,
        device: Device::AndroidPhone,
        computer: &|_| None,
        fonso: &fonso,
        project: &|_| None,
        workspace: &|_| None,
        provider: &|_| None,
        saved: &|_| None,
    };
    let around = Around {
        app: &app,
        several_computers: true,
        now: i64::told(&told["real"]),
    };
    let now = Now {
        steady: i64::told(&told["steady"]),
        real: i64::told(&told["real"]),
    };
    PermissionsFacts {
        words: phone_core::permissions_in_words(
            &mut shown,
            asking.as_ref(),
            cannot_sign.as_ref(),
            &around,
            now,
        ),
        shown,
        asking,
        cannot_sign,
        troubles: Arc::new([]),
        headings: Arc::new([]),
        also_ends: None,
        warnings: Vec::new(),
    }
}

fn feature(name: &'static str, page: phone_all::Page) -> Example {
    let content = Content::Feature {
        number: 1,
        page: None,
        is_over: false,
    };
    let batch = Batch {
        view: View::Feature(name),
        revision: 1,
        content,
    };
    let page = OfFeature::Page {
        follows: None,
        page: Box::new(page),
    };
    made(batch, Some(page))
}

fn made(batch: Batch, feature: Option<OfFeature>) -> Example {
    let next = Next {
        given: Given::Batch(batch),
        loop_ran: 1,
    };
    let down = Down {
        next,
        ahead: 0,
        feature,
    };
    Example {
        bytes: crate::down(&down),
        text: String::new(),
        record: String::new(),
    }
}
