//! What can't be seen in the sources and somebody has to decide. Everything else follows from the types of Rust.

use std::collections::BTreeSet;

use crate::Trouble;
use crate::model::{LeftOut, Model, Shape};

/// Crates that `phone-bytes` doesn't use itself, and the one that shows what of them crosses. Kotlin has their types in the package of
/// that one.
pub const SHOWN_BY: &[(&str, &str)] = &[
    ("alfonso_chat", "phone_chat"),
    ("alfonso_chat_facts", "phone_chat"),
    ("alfonso_chat_rows", "phone_chat"),
    ("service_answers", "phone_wire"),
    ("signed_answers", "phone_changes"),
];

/// A library can expose the public types of crates that the app doesn't depend on directly.
pub const REEXPORTED_BY: &[(&str, &str)] = &[
    ("alfonso_chat_facts", "alfonso_chat"),
    ("alfonso_chat_rows", "alfonso_chat"),
];

/// Words from crates that aren't ours, which this tool doesn't read. When such a crate gets another word, the code that is written here
/// doesn't compile any more.
pub const FOREIGN: &[Foreign] = &[
    Foreign {
        name: "cingulate_grant::Decision",
        shown_by: "phone_signed",
        docs: "What a yes to a permission does.",
        words: &["Install", "Use", "InstallAndUse", "KeepExisting"],
    },
    Foreign {
        name: "cingulate_grant::Effect",
        shown_by: "phone_signed",
        docs: "What an ability does with a thing.",
        words: &["Read", "Change", "Send"],
    },
    Foreign {
        name: "cingulate_grant::ResourceKind",
        shown_by: "phone_signed",
        docs: "What kind of thing a permission is about.",
        words: &[
            "Repository",
            "Account",
            "MailDomain",
            "Host",
            "Folder",
            "Target",
            "Email",
            "Website",
        ],
    },
    Foreign {
        name: "cingulate_grant::SubjectKind",
        shown_by: "phone_signed",
        docs: "What kind of thing it is that a permission lets somebody use.",
        words: &[
            "Bot",
            "Connection",
            "Package",
            "Ability",
            "Credential",
            "Secret",
        ],
    },
    Foreign {
        name: "cingulate_statements::Operation",
        shown_by: "phone_signed",
        docs: "What a program may do with entries of the vault: read their values, or only see that they exist.",
        words: &["Read", "List"],
    },
    Foreign {
        name: "cingulate_statements::Undoable",
        shown_by: "phone_signed",
        docs: "The Fonso's own word on whether a command can be undone.",
        words: &["Yes", "No", "Unknown"],
    },
    Foreign {
        name: "occipital_lang::Tone",
        shown_by: "phone_commands",
        docs: "How a fact of a service looks. The shared library decides it.",
        words: &["Neutral", "Info", "Success", "Warning", "Danger"],
    },
    // The crate declares these variants in a macro, so the source reader cannot see the enum.
    Foreign {
        name: "cause_words::Step",
        shown_by: "outbox_words",
        docs: "What the person can do about a cause, if the app can open that page.",
        words: &[
            "SignInAgain",
            "OpenSignIns",
            "UnlockVault",
            "ReplaceKey",
            "RemoveOneKey",
            "OpenSettings",
            "OpenPermissions",
            "OpenApprovals",
            "SignInToCortexkit",
            "OpenUpdates",
            "UpdateApp",
            "RestartModule",
            "InstallProgram",
            "ChooseModel",
            "DownloadModel",
            "RaiseLimit",
            "OpenProvider",
            "OpenFonsos",
            "OpenAutomations",
            "RepairRoom",
            "OpenComputers",
        ],
    },
];

/// See [`FOREIGN`].
pub struct Foreign {
    /// Its crate and its name there.
    pub name: &'static str,
    /// The crate of ours that shows it, perhaps under another name. Kotlin takes that one.
    pub shown_by: &'static str,
    pub docs: &'static str,
    pub words: &'static [&'static str],
}

/// What goes down. Nearly everything hangs on the first one, and the others are what the calls about an alert give.
pub const DOWN: &[&str] = &[
    "phone_bytes::Down",
    "phone_bytes::AlertSays",
    "phone_alerts::Target",
];

/// What Kotlin sends.
pub const UP: &[&str] = &[
    "phone_bytes::Opening",
    "phone_core::Command",
    "phone_core::Signal",
    "phone_core::View",
    "phone_bytes::Arrived",
];

/// The crates whose types stand in the package of the bridge itself. Each other crate has a package of its own below that one, with its
/// name without `phone_`, because many use the same names for different things.
pub const AT_THE_TOP: &[&str] = &[
    "phone_board",
    "phone_bytes",
    "phone_core",
    "phone_feature",
    "phone_link",
    "phone_merge",
    "phone_pictures",
    "phone_store",
    "phone_views",
    "phone_wire",
];

/// Packages with another name than their crate.
pub const PACKAGES: &[(&str, &str)] = &[
    ("approval_standing", "approvalstanding"),
    ("approval_words", "approvalwords"),
    ("chat_files", "files"),
    ("chat_outbox", "outbox"),
    ("mail_page", "mailrules"),
    ("outbox_words", "outboxwords"),
    ("package_words", "packagewords"),
    ("phone_all", "features"),
];

/// The pages of the features. From here on a page is compared with the one before it.
pub const PAGE_OF_FEATURE: &str = "phone_all::Page";

/// What stands around such a page in everything that goes down.
pub const AROUND_THE_PAGE: &[&str] = &["phone_bytes::Down", "phone_bytes::OfFeature"];

/// Types for the same thing in crates that don't know each other. Kotlin has only the second one.
pub const THE_SAME: &[(&str, &str)] = &[("chat_outbox::ComputerId", "phone_merge::ComputerKey")];

/// Crates whose types hold private words almost everywhere. In Rust, only the type of the whole page keeps them out of its `Debug`, and
/// the type of a single row shows them. A screen in Kotlin works with single rows, so there no type of these crates shows in its
/// `toString` what it holds.
pub const PRIVATE: &[&str] = &[
    "add_computer_page",
    "mail_page",
    "phone_mail",
    "phone_permissions",
];

/// Pages that come in steps of their own sort. Their classes are written by hand in `Merged.kt` in `bridge/`, with the function that
/// puts a step into its place.
pub const MERGED: &[&str] = &[
    "Approval", "Chat", "Document", "Notes", "Room", "Search", "Step",
];

/// Contents that have no page of their own, and the one that they belong to. `chatWithChatPictures` in `Merged.kt` puts the first one
/// into its place.
pub const PART_OF: &[(&str, &str)] = &[
    ("ChatFaces", "Chat"),
    ("ChatLinks", "Chat"),
    ("ChatPictures", "Chat"),
    ("RoomLinks", "Room"),
];

/// Types that would have the name of the class that a screen gets for the whole page.
pub const RENAMED: &[(&str, &str)] = &[
    // `Part` is one of the things that a computer is asked for. This one is a part of the app that a computer may not offer.
    ("phone_wire::parts::Part", "AppPart"),
    ("phone_core::VersionPage", "VersionContent"),
    ("phone_mail::MailPage", "MailContent"),
    // The page of a card there is called `Page`, too.
    ("phone_recovery::opening::Page", "OpeningPage"),
    // The same with the page of a device that wants to join.
    ("phone_devices::account_removal::Page", "RemovalSheet"),
    ("approval_words::standing::VaultWords", "VaultHoldWords"),
    ("package_words::catalog::PageSays", "CatalogSays"),
    ("package_words::catalog::PackageSays", "CatalogPackageSays"),
    ("package_words::install::PageSays", "InstallSays"),
    ("package_words::project::PageSays", "ProjectSays"),
];

/// The keys of rows that aren't simply a member of the row, as Kotlin finds them.
pub const KEYS: &[(&str, &str)] = &[
    (
        "phone_views::RoomLine",
        "when (room) {\n        is RoomEntry.Making -> room.making.room\n        is RoomEntry.Room -> room.room.room\n    }",
    ),
    (
        "phone_views::RoomPageRow",
        "when (this) {\n        is There -> row.key\n        is Waits -> place\n    }",
    ),
];

/// Tuples with more than two members, by the member that holds them, and the names for Kotlin.
pub const TUPLES: &[(&str, &str, &[&str])] = &[
    (
        "phone_chat::Changes::files",
        "ChangedFile",
        &["what", "path", "added", "removed"],
    ),
    (
        "package_words::install::PageSays::only_here",
        "OnlyHereSays",
        &["list", "choice", "words"],
    ),
];

/// Members that cross as another type than the one they have in Rust.
pub const CROSS_AS: &[CrossAs] = &[
    CrossAs {
        member: "approval_words::Shown::card",
        ty: "Option<ApprovalCard>",
        seen_from: &["phone_bytes"],
        how: "phone_bytes::shown::approval_card({})",
        back: None,
        example: "None",
    },
    CrossAs {
        member: "approval_words::GlanceWords::card",
        ty: "Option<ApprovalCard>",
        seen_from: &["phone_bytes"],
        how: "phone_bytes::shown::approval_card({})",
        back: None,
        example: "None",
    },
    CrossAs {
        member: "approval_words::ComparisonWords::rows",
        ty: "Vec<ApprovalSentenceSlot>",
        seen_from: &["phone_bytes"],
        how: "phone_bytes::shown::approval_sentence_slots({})",
        back: None,
        example: "random.some::<_, Vec<_>>(|random| random.maybe(make_in_sentences_sentence))",
    },
    CrossAs {
        member: "approval_words::PermissionRow::abilities",
        ty: "Vec<ApprovalSentenceSlot>",
        seen_from: &["phone_bytes"],
        how: "phone_bytes::shown::approval_sentence_slots({})",
        back: None,
        example: "random.some::<_, Vec<_>>(|random| random.maybe(make_in_sentences_sentence))",
    },
    CrossAs {
        member: "approval_words::SignedWords::lengths",
        ty: "Vec<ApprovalSentenceSlot>",
        seen_from: &["phone_bytes"],
        how: "phone_bytes::shown::approval_sentence_slots({})",
        back: None,
        example: "random.some::<_, Vec<_>>(|random| random.maybe(make_in_sentences_sentence))",
    },
    // Rust keeps the list closed, so that nobody can look for a file in another way than its own.
    CrossAs {
        member: "phone_documents::WebPage::files",
        ty: "Vec<PageFile>",
        seen_from: &["phone_documents"],
        how: "phone_documents::PageFiles::all({})",
        back: None,
        example: "phone_documents::PageFiles::new(random.some::<_, Vec<_>>(|random| make_in_documents_page_file(random)))",
    },
    CrossAs {
        member: "phone_question::Photos::can_add",
        ty: "CanAdd",
        seen_from: &["phone_bytes"],
        how: "phone_bytes::shown::can_add({})",
        back: None,
        example: "if random.yes() { Ok(random.below(5)) } else { Err(make_in_question_no_photo(random)) }",
    },
    // "It had none" and "nobody has said it" would both be `null`.
    CrossAs {
        member: "phone_project::Fact::<Option<phone_project::Kind>>::CantRead::last",
        ty: "Option<LastKind>",
        seen_from: &["phone_bytes"],
        how: "phone_bytes::shown::last_kind({})",
        back: None,
        example: "random.maybe(|random| random.maybe(make_in_project_kind))",
    },
    // It can only be taken out once, by the page. So the tests remember what was in it.
    CrossAs {
        member: "phone_all::OnSecrets::Types::2",
        ty: "TypedSecret",
        seen_from: &["phone_bytes"],
        how: "phone_bytes::examples::typed_secret({})",
        back: Some("phone_bytes::shown::typed({})"),
        example: "crate::shown::typed(crate::TypedSecret(phone_core::Zeroizing::new(random.bytes())))",
    },
    CrossAs {
        member: "phone_core::OnApproval::Send::1",
        ty: "TypedSecret",
        seen_from: &["phone_bytes"],
        how: "phone_bytes::examples::typed_secret({})",
        back: Some("phone_bytes::shown::typed({})"),
        example: "crate::shown::typed(crate::TypedSecret(phone_core::Zeroizing::new(random.bytes())))",
    },
    // The members of these types are private in Rust, so that nobody copies them without a thought. Kotlin gets each as a type that
    // says in its text only what it is, and that can be wiped.
    CrossAs {
        member: "phone_feature::AskAndroid::SaveFile::bytes",
        ty: "WipedBytes",
        seen_from: &["phone_bytes"],
        how: "phone_bytes::shown::wiped({})",
        back: Some("phone_bytes::shown::to_be_wiped({})"),
        example: "phone_feature::WipedBytes::new(random.bytes())",
    },
    CrossAs {
        member: "phone_feature::AndroidEnd::Opened::0",
        ty: "WipedBytes",
        seen_from: &["phone_bytes"],
        how: "phone_bytes::shown::wiped({})",
        back: Some("phone_bytes::shown::to_be_wiped({})"),
        example: "phone_feature::WipedBytes::new(random.bytes())",
    },
    CrossAs {
        member: "phone_feature::PasskeyGave::Value::0",
        ty: "WipedBytes",
        seen_from: &["phone_bytes"],
        how: "phone_bytes::shown::wiped({})",
        back: Some("phone_bytes::shown::to_be_wiped({})"),
        example: "phone_feature::WipedBytes::new(random.bytes())",
    },
    CrossAs {
        member: "phone_all::OpenHiring::Again::saved",
        ty: "SavedForm",
        seen_from: &["phone_bytes"],
        how: "phone_bytes::shown::saved_form({})",
        back: Some("phone_bytes::shown::form_again({})"),
        example: "phone_hiring::Saved::new(random.bytes())",
    },
    CrossAs {
        member: "phone_all::HiringAt::Form::saved",
        ty: "SavedForm",
        seen_from: &["phone_bytes"],
        how: "phone_bytes::shown::saved_form({})",
        back: Some("phone_bytes::shown::form_again({})"),
        example: "phone_hiring::Saved::new(random.bytes())",
    },
    CrossAs {
        member: "phone_recovery::opening::Page::Words::words",
        ty: "RecoveryWords",
        seen_from: &["phone_bytes"],
        how: "phone_bytes::shown::recovery_words({})",
        back: None,
        example: "crate::examples::recovery_words(random)",
    },
    // A list has no place for another list.
    CrossAs {
        member: "phone_display::Table::rows",
        ty: "Vec<CardRow>",
        seen_from: &["phone_bytes"],
        how: "phone_bytes::shown::card_rows({})",
        back: None,
        example: "random.some(|random| random.some(|random| random.some(make_in_display_piece)))",
    },
    CrossAs {
        member: "phone_core::TextColors::Lines::lines",
        ty: "Vec<LineColors>",
        seen_from: &["phone_bytes"],
        how: "phone_bytes::shown::line_colors({})",
        back: None,
        example: "random.some(|random| random.some(make_in_words_styled))",
    },
    // The outbox knows only the word of the computer, and one program can have two of them.
    CrossAs {
        member: "phone_chat::ProgramCard::program",
        ty: "Option<Program>",
        seen_from: &["phone_programs"],
        how: "({}).as_deref().map(phone_programs::Program::named)",
        back: None,
        example: "random.maybe(|random| random.text())",
    },
    // A list has no place for something that is missing.
    CrossAs {
        member: "phone_secrets::Card::waiting",
        ty: "Vec<WaitingOn>",
        seen_from: &["phone_bytes"],
        how: "phone_bytes::shown::waiting_on({})",
        back: None,
        example: "random.some(|random| random.maybe(make_in_secrets_at))",
    },
    // The core has boxes in it that nobody can look into. The bridge knows what is in them.
    CrossAs {
        member: "phone_core::Kind::Feature::0",
        ty: "OnFeature",
        seen_from: &["phone_bytes"],
        how: "phone_bytes::OnFeature::of({})",
        back: Some("({}).into_core()"),
        example: "crate::generated::examples::make_on_feature(random).into_core()",
    },
    // For the core it's a name that is written in Rust's code.
    CrossAs {
        member: "phone_core::View::Feature::0",
        ty: "String",
        seen_from: &["phone_core"],
        how: "(*{}).to_owned()",
        back: Some("phone_bytes::name_of_feature({}).ok_or(Malformed)?"),
        example: "phone_all::NAMES[random.below(phone_all::NAMES.len())]",
    },
    // Numbers of their own types, which a macro makes. A screen only gives them back.
    CrossAs {
        member: "phone_devices::account_removal::Sheet::account",
        ty: "u64",
        seen_from: &["phone_core"],
        how: "({}).0",
        back: Some("phone_devices::account_removal::AccountLifetime({})"),
        example: "phone_devices::account_removal::AccountLifetime(random.number() as u64)",
    },
    CrossAs {
        member: "phone_devices::account_removal::Sheet::id",
        ty: "u64",
        seen_from: &["phone_core"],
        how: "({}).0",
        back: Some("phone_devices::account_removal::SheetId({})"),
        example: "phone_devices::account_removal::SheetId(random.number() as u64)",
    },
    CrossAs {
        member: "phone_devices::account_removal::DisplayedActions::revision",
        ty: "u64",
        seen_from: &["phone_core"],
        how: "({}).0",
        back: Some("phone_devices::account_removal::ActionRevision({})"),
        example: "phone_devices::account_removal::ActionRevision(random.number() as u64)",
    },
];

/// See [`CROSS_AS`].
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CrossAs {
    /// The full name of the member.
    pub member: &'static str,
    /// The type that crosses, as code in the module `seen_from` would write it.
    pub ty: &'static str,
    pub seen_from: &'static [&'static str],
    /// The value of that type, from the reference `{}`.
    pub how: &'static str,
    /// What Rust makes of the value `{}` that comes up. Without it, it only goes down.
    pub back: Option<&'static str>,
    /// A made-up value of the type in Rust, for the tests.
    pub example: &'static str,
}

/// Only the bridge itself uses these. Everything else can be seen by the screens. A name with a variant is for this variant.
pub const INTERNAL: &[&str] = &[
    // Only what `host/` has really checked may say this.
    "phone_approval::Checked",
    "phone_bytes::Arrived",
    "phone_bytes::Down",
    "phone_all::Page",
    "phone_bytes::OfFeature",
    "phone_bytes::Opening",
    "phone_core::Answer",
    "phone_core::Ask",
    "phone_core::Batch",
    "phone_core::Command",
    "phone_core::Config",
    "phone_core::Content",
    "phone_core::Given",
    "phone_core::Kind::Answer",
    "phone_core::Kind::Malformed",
    "phone_core::Next",
    "phone_core::PhoneAddress",
    "phone_core::PhoneNetwork",
    "phone_core::ProofAnswer",
    "phone_core::Question",
    "phone_core::Reply",
    "phone_core::Signal",
    "phone_core::VersionPage",
];

/// Types that a page gives out and a screen only gives back. One that a screen has made up could change something that the person hasn't
/// seen. So their constructors are `internal` in Kotlin, and the screens, which are in other modules, can't call them.
pub const GIVEN_BACK: &[&str] = &[
    "phone_automations::QuestionId",
    "phone_commands::PreviewId",
    "phone_devices::account_removal::DisplayedActions",
    "phone_devices::account_removal::Sheet",
    "phone_folders::RowKey",
    "phone_folders::SheetId",
    "phone_history::QuestionId",
    "phone_panel::DecisionId",
    "phone_programs::PageId",
    "phone_recovery::PageId",
    "phone_project::QuestionId",
    "phone_secrets::CardKey",
    "phone_secrets::FieldId",
    "phone_secrets::ReportKey",
    "phone_secrets::RowKey",
    "phone_secrets::SavingId",
    "phone_secrets::SeenEdit",
    "phone_secrets::SheetId",
    "phone_signins::Place",
    "phone_signins::Seen",
    "phone_signins::SheetId",
    "phone_verify::SheetId",
];

/// Members that don't cross, and what Rust puts there: when the value comes up, and when a test makes one. Without the first it's a
/// value that only goes down.
///
/// A whole variant can stand here, too, of a type that only comes up: then Kotlin can't give it.
const LEFT_OUT: &[(&str, Option<&str>, Option<&str>)] = &[
    // The picture is named beside it, and nobody shows the id.
    ("phone_alerts::Show::fonso", None, None),
    // Rust itself writes into the record what has happened.
    ("phone_alerts::Show::not_opened", None, None),
    // The question to Android has a number of its own.
    ("phone_approval::Check::number", None, None),
    // Only the rules of the page need it.
    ("phone_approval::Section::preselected", None, None),
    // What a computer says about a refusal gets its words in Rust, and the page has them beside it.
    ("phone_context::Summary::reasons", None, Some("None")),
    ("phone_feature::Fonso::model_change", None, Some("None")),
    ("phone_wire::FleetRow::paused", None, Some("None")),
    ("phone_join::WhyNotPaired::Failed::0", None, Some("None")),
    ("phone_folders::Page::causes", None, Some("None")),
    ("phone_folders::Row::causes", None, Some("None")),
    ("phone_folders::Tapped::causes", None, Some("None")),
    ("phone_hiring::Reason::reasons", None, Some("None")),
    ("phone_hiring::FormPage::register", None, Some("None")),
    ("phone_makeup::NotSaved::reasons", None, Some("None")),
    ("phone_makeup::Said::Refused::reasons", None, Some("None")),
    ("phone_setup::Refusal::Code::reasons", None, Some("None")),
    ("phone_history::Deleting::Refused::why", None, Some("None")),
    ("phone_history::Missing::Refused::why", None, Some("None")),
    (
        "phone_permissions::Asking::CantSign::why",
        None,
        Some("None"),
    ),
    (
        "phone_permissions::Asking::NoAnswer::why",
        None,
        Some("None"),
    ),
    (
        "phone_permissions::Asking::NotAllowed::why",
        None,
        Some("None"),
    ),
    (
        "phone_permissions::Asking::CantRead::why",
        None,
        Some("None"),
    ),
    ("phone_permissions::Note::Silent::why", None, Some("None")),
    (
        "phone_permissions::Note::NotAllowed::why",
        None,
        Some("None"),
    ),
    (
        "phone_permissions::Note::ModuleOff::why",
        None,
        Some("None"),
    ),
    (
        "phone_permissions::Note::ModuleUnread::why",
        None,
        Some("None"),
    ),
    (
        "phone_permissions::PlaceState::Revoked::why",
        None,
        Some("None"),
    ),
    (
        "phone_permissions::PlaceState::Pending::why",
        None,
        Some("None"),
    ),
    (
        "phone_permissions::PlaceState::NotRevoked::1",
        None,
        Some("None"),
    ),
    ("phone_permissions::Said::why", None, Some("None")),
    // What else a revoke ends stands beside the question in words, for each of its choices.
    (
        "phone_permissions::Question::also_ends",
        None,
        Some("Vec::new()"),
    ),
    ("phone_voice::Failure::causes", None, Some("None")),
    ("phone_voice::Failure::answered_on", None, Some("None")),
    // The catalog already renders these phrases in the installation page's words.
    (
        "phone_install::More::TemplateSettingsChanged::0",
        None,
        Some("phone_install::TemplateSays::default()"),
    ),
    (
        "phone_install::More::TemplateChanged::0",
        None,
        Some("phone_install::TemplateSays::default()"),
    ),
    (
        "phone_chat::Own::state",
        None,
        Some("chat_outbox::State::OnItsWay"),
    ),
    // Rust counts in bytes and a screen in letters, which are in the tint of the note.
    ("phone_notes::Place::bytes", None, None),
    // Only `phone-all` knows what is in them, and so the bridge gives it beside them, see `phone_bytes::OfFeature`.
    ("phone_core::Content::Feature::page", None, Some("None")),
    (
        "phone_core::Given::Opens::what",
        None,
        Some("phone_feature::Parcel::new(())"),
    ),
    // Taps that the rules of a page give inside Rust, because only they know what was on the screen. As a command of a screen the core
    // refuses them.
    ("phone_changes::Tap::UseSavedReset", None, None),
    ("phone_changes::Tap::OpenAgain", None, None),
    ("phone_changes::Tap::ParkClosed", None, None),
    ("phone_changes::Tap::ApplyPlan", None, None),
    ("phone_changes::Tap::StartMove", None, None),
    ("phone_changes::Tap::StopMove", None, None),
    ("phone_changes::Tap::OfAFeature", None, None),
    ("phone_changes::Tap::PublishPermission", None, None),
    // What stands in a sealed field comes as `OnSecrets::Types`, and the page itself finds out what the rules need of it.
    ("phone_secrets::Edit::Sealed", None, None),
    // Nobody on a screen should have to know what good random bytes are.
    (
        "phone_join::SignInWith::GitHub::0",
        Some("fresh_random_bytes()?"),
        Some("fresh_random_bytes().expect(\"random bytes\")"),
    ),
    (
        "phone_join::SignInWith::Apple::0",
        Some("fresh_random_bytes()?"),
        Some("fresh_random_bytes().expect(\"random bytes\")"),
    ),
    (
        "phone_core::OnJoining::SecondAccount::0",
        Some("fresh_random_bytes()?"),
        Some("fresh_random_bytes().expect(\"random bytes\")"),
    ),
];

pub fn left_out(path: &str) -> Option<LeftOut> {
    let (_, up, test) = LEFT_OUT.iter().find(|(of, ..)| *of == path)?;
    Some(LeftOut {
        path: path.to_owned(),
        up: up.map(Into::into),
        test: test.map(Into::into),
    })
}

/// How a test makes a value of a type that hides something. The other members have their own names.
pub const MADE_FOR_TESTS: &[(&str, &str)] = &[
    (
        "phone_alerts::Show",
        "phone_alerts::Show { tag, group, title, text, public_text, face, ticket, target, timeout, quiet, fonso: None, not_opened: None }",
    ),
    (
        "phone_notes::Place",
        "phone_notes::Place { bytes: 0..1, first_line, last_line }",
    ),
    (
        "phone_approval::Section",
        "phone_approval::Section::for_tests(key, label, item_noun, (min, max), options, signs_grants)",
    ),
    ("phone_run::Picture", "crate::examples::picture(random)"),
    (
        "phone_approval::Check",
        "phone_approval::Check { number: phone_approval::CheckId::for_tests(7), question, who, place, option, about }",
    ),
];

/// Variants whose comment stands at the variant with the same name in another type.
pub const DOCS_FROM: &[(&str, &str)] = &[
    ("phone_core::OnQuestion", "phone_question::Event"),
    ("phone_core::OnJoining", "phone_join::Event"),
    ("phone_core::OnDeleting", "phone_deletion::Event"),
    ("phone_bytes::OnFeature", "phone_core::OnFeature"),
];

/// Names for members that have none in Rust, where the name of their type says too little.
const NAMES: &[(&str, &str)] = &[
    ("phone_mail::OnMail::Pressed::0", "key"),
    ("phone_mail::OnMail::Picked::0", "key"),
    ("phone_mail::OnMail::Searched::0", "text"),
    ("phone_mail::OnMail::Touching::0", "touches"),
    ("phone_mail::OnMail::AddRule::0", "field"),
    ("phone_mail::OnMail::RemoveRule::0", "field"),
    ("phone_mail::OnMail::TypedFrom::0", "text"),
    ("phone_mail::OnMail::RemoveFrom::0", "address"),
    ("phone_mail::OnMail::TypedSubject::0", "text"),
    ("phone_mail::OnMail::SawEnd::0", "key"),
    ("phone_mail::OnMail::Handled::0", "number"),
    ("phone_mail::SideEffect::Help::0", "paragraphs"),
    ("mail_page::page::Reading::Since::0", "at"),
    ("mail_page::page::Note::NotCheckedSince::0", "at"),
    ("phone_all::OnHiring::Make::0", "value"),
    ("phone_all::Picks::Make::0", "value"),
    ("phone_all::PlaceToMake::Project::0", "name"),
    ("phone_all::PlaceToMake::Workspace::0", "name"),
    ("phone_all::RegisterWords::Making::0", "sentence"),
    ("phone_all::RegisterWords::TryAgain::0", "sentence"),
    ("phone_all::RegisterWords::AtProject::0", "sentence"),
    ("phone_all::RegisterWords::AtWorkspace::0", "sentence"),
    ("phone_all::RegisterWords::NotVerified::0", "sentence"),
    ("phone_all::RegisterWords::Made::0", "sentence"),
    ("phone_hiring::NewProject::Named::0", "name"),
    ("phone_hiring::NewWorkspace::Named::0", "name"),
    ("package_words::Line::Ours::0", "sentence"),
    ("package_words::Line::Own::0", "text"),
    ("package_words::Line::Prose::0", "prose"),
    ("package_words::catalog::ButtonSays::Review::0", "label"),
    ("package_words::catalog::ButtonSays::Checking::0", "label"),
    ("package_words::catalog::ButtonSays::Not::0", "label"),
    ("approval_words::CheckTitle::Card::0", "title"),
    ("approval_words::CheckTitle::App::0", "sentence"),
    ("approval_words::Headline::Card::0", "title"),
    ("approval_words::Headline::App::0", "sentence"),
    ("approval_words::SettingValue::Own::0", "text"),
    ("approval_words::SettingValue::App::0", "sentence"),
    ("approval_words::Covers::Fonso::0", "id"),
    ("approval_words::Covers::Project::0", "id"),
    ("approval_words::Covers::Workspace::0", "id"),
    ("phone_approval::At::Card::0", "path"),
    ("phone_approval::Change::Added::0", "text"),
    ("phone_approval::Change::Removed::0", "text"),
    ("phone_approval::Ending::Allowed::0", "text"),
    ("phone_approval::Ending::Declined::0", "text"),
    ("phone_approval::Ending::Unclear::0", "text"),
    ("phone_approval::Silence::Option::0", "text"),
    ("phone_approval::Silence::Words::0", "text"),
    ("phone_approval::Who::Program::0", "text"),
    ("phone_history::Who::Other::0", "text"),
    ("sentences::Piece::Words::0", "text"),
    ("sentences::Piece::Count::0", "number"),
    ("sentences::Piece::Size::0", "bytes"),
    ("sentences::Piece::Duration::0", "millis"),
    ("phone_chat::Why::ProgramIsOff::0", "name"),
    ("phone_chat::Why::Restoring::0", "text"),
    ("phone_display::Opens::Artifact::0", "id"),
    ("phone_display::Opens::Fonso::0", "id"),
    ("phone_display::Opens::Question::0", "id"),
    ("phone_display::Opens::Shell::0", "id"),
    ("phone_display::Opens::Work::0", "id"),
    ("phone_display::Copies::Text::0", "text"),
    ("phone_programs::ModelsWhy::Program::0", "line"),
    (
        "phone_programs::FailedWhy::Connection::0",
        "download_connection",
    ),
    ("phone_programs::FailedWhy::Message::0", "their_words"),
    ("phone_programs::Refusal::Message::0", "their_words"),
    ("phone_core::Content::RoomLinks::0", "links"),
    ("phone_makeup::WhyNotSaved::ProviderDown::0", "name"),
    ("phone_question::QuestionText::Thread::0", "index"),
    ("phone_journey::Refusal::StillArrives::0", "service"),
    ("phone_journey::Refusal::NotReady::0", "service"),
    ("phone_journey::Refusal::TargetCannotRead::0", "service"),
    ("phone_journey::Refusal::NoProjectFolder::0", "name"),
    ("phone_journey::Refusal::NoWorkspaceFolder::0", "name"),
    ("phone_journey::Refusal::Other::0", "message"),
    ("phone_journey::Busy::With::0", "service"),
    ("phone_journey::Says::CannotRead::0", "service"),
    ("phone_journey::Says::DoesntRun::0", "service"),
    ("phone_journey::StepNote::GetsReady::0", "service"),
    ("phone_journey::StepNote::WaitsFor::0", "service"),
    ("phone_journey::Stuck::CouldntTakeOver::0", "service"),
    ("phone_journey::Stuck::BrokeItsWord::0", "service"),
    ("phone_journey::WhyStopped::ByService::0", "service"),
    ("phone_journey::Lost::NotCarried::0", "count"),
    ("phone_journey::StartState::Refused::0", "why"),
    ("phone_journey::List::Are::0", "targets"),
    ("phone_all::OnJourney::Pick::0", "member"),
    ("phone_all::OnJourney::Stop::0", "cut"),
    ("phone_all::OnMakeupPreview::Shows::0", "tab"),
    ("phone_artifacts::ShortType::Named::0", "word"),
    ("phone_artifacts::About::Link::0", "host"),
    ("phone_notices::LeadsTo::Web::0", "address"),
    ("phone_notices::Does::ReadAll::0", "up_to"),
    ("phone_panel::Below::NotChanged::0", "why"),
    ("phone_panel::ListIs::NothingFound::0", "search"),
    ("phone_panel::OnPanel::OpensChange::0", "seen"),
    ("phone_panel::OnPanel::KeepsModel::0", "seen"),
    ("phone_members::How::Refused::0", "why"),
    ("phone_members::RepairEnd::Refused::0", "why"),
    ("phone_setup::ModelList::NothingToChoose::0", "why"),
    ("phone_members::Did::Dismiss::0", "send_id"),
    ("phone_journey::WhyStopped::ByService::1", "said"),
    ("phone_core::OnDeleting::EnterCode::0", "code"),
    ("phone_core::OnDeleting::Held::0", "hold"),
    ("phone_core::OnAccount::CancelDeletion::0", "deletion"),
    ("phone_devices::DeletionStands::Cancelled::0", "by"),
    ("phone_join::Trouble::AddressHasAccount::0", "ways"),
    ("phone_deletion::Line::AddressHasAccount::0", "ways"),
    ("phone_views::FilterValue::Workspace::0", "id"),
    ("phone_views::FilterValue::Project::0", "id"),
    ("phone_views::FilterValue::Program::0", "word"),
    ("phone_views::FilterValue::Label::0", "label"),
    ("phone_all::OnBudgets::CheckProject::0", "project"),
    ("phone_all::OnBudgets::OpenApproval::1", "approval"),
    ("phone_all::OnMakeup::OpensTool::0", "tag"),
    ("phone_all::OnSignIns::ChoosePlan::1", "plan"),
    ("phone_all::OnSignIns::ChooseVersion::1", "version"),
    ("phone_all::OnSignIns::RetryVault::0", "computer"),
    ("phone_all::OnRun::TextSize::0", "percent"),
    ("phone_all::SignInsAt::Access::1", "grant"),
    ("phone_all::shells::OnShells::Open::0", "command"),
    ("phone_worker::Notice::Refused::0", "code"),
    ("phone_all::OnSecrets::Types::2", "typed"),
    ("phone_all::OnSecrets::DeleteElsewhere::0", "key"),
    ("phone_all::OnSecrets::RetryVault::0", "computer"),
    ("phone_core::OnApproval::Send::0", "tap"),
    ("phone_core::OnApproval::Send::1", "typed"),
    ("phone_makeup::Key::Tool::0", "tag"),
    ("phone_makeup::Key::Running::0", "id"),
    ("phone_makeup::Key::Flow::0", "id"),
    ("phone_makeup::Key::Skill::0", "id"),
    ("phone_makeup::Key::Plugin::0", "id"),
    ("phone_makeup::Key::PluginAgain::0", "id"),
    ("phone_makeup::Key::PluginAgain::1", "nth"),
    ("phone_makeup::Key::Ability::0", "id"),
    ("phone_makeup::Key::Section::0", "ability"),
    ("phone_makeup::Key::Section::1", "list"),
    ("phone_makeup::Key::Choice::0", "ability"),
    ("phone_makeup::Key::Choice::1", "list"),
    ("phone_makeup::Key::Choice::2", "choice"),
    ("phone_all::ReachAt::Service::0", "service"),
    ("phone_all::ReachAt::Group::0", "service"),
    ("phone_all::ReachAt::Group::1", "group"),
    ("phone_core::View::Feature::0", "feature"),
    ("phone_bytes::OnFeature::Open::0", "page"),
    ("phone_bytes::OnFeature::Input::0", "page"),
    ("phone_bytes::OnFeature::Input::1", "input"),
    ("phone_bytes::OnFeature::Close::0", "page"),
    ("phone_bytes::OnFeature::OnTop::0", "page"),
    ("phone_feature::GoTo::Web::0", "address"),
    ("phone_alerts::AlertText::Fixed::0", "fixed"),
    ("phone_alerts::Tells::Review::0", "review"),
    ("phone_bytes::Came::Message::0", "fields"),
    ("phone_core::WritingField::Question::0", "question"),
    ("phone_core::WritingField::Question::1", "field"),
    ("phone_core::WritingField::Note::0", "document"),
    ("phone_core::WritingField::Note::1", "field"),
    ("phone_documents::Shows::Large::0", "bytes"),
    ("phone_core::OpenPage::Search::0", "chat"),
    ("phone_core::OpenPage::SetupRequest::0", "handle"),
    ("phone_views::OnDetails::Work::0", "id"),
    ("phone_shells::Copied::TooLarge::0", "bytes"),
    ("phone_shells::What::Lost::0", "bytes"),
    ("phone_shells::What::Gone::0", "line"),
    ("phone_shells::What::New::0", "line"),
    ("phone_core::Content::ChatFaces::0", "number"),
    ("phone_core::Content::ChatFaces::1", "faces"),
    ("phone_core::Content::ChatLinks::0", "number"),
    ("phone_core::Content::ChatLinks::1", "links"),
    ("phone_core::Content::ChatPictures::0", "number"),
    ("phone_core::Content::ChatPictures::1", "rows"),
    ("phone_documents::Shape::Of::0", "width"),
    ("phone_documents::Shape::Of::1", "height"),
    ("phone_documents::Stored::Folder::0", "name"),
    ("phone_documents::Stored::Own::0", "path"),
    ("phone_core::Signal::DocumentGone::0", "name"),
    ("phone_core::RowsFrom::At::0", "row"),
    ("phone_core::RowsFrom::Before::0", "row"),
    ("phone_core::CopyIs::There::0", "path"),
    ("phone_core::OnChat::TakesBack::0", "key"),
    ("phone_documents::Opens::Question::0", "question"),
    ("phone_documents::Within::Question::0", "question"),
    ("phone_documents::Trouble::Refused::0", "code"),
    ("phone_question::PhotoProblem::Refused::0", "code"),
    ("phone_words::Block::Paragraph::0", "text"),
    ("phone_words::Block::Quote::0", "blocks"),
    ("phone_words::Block::Other::0", "texts"),
    ("phone_words::Adds::Blocks::0", "blocks"),
    ("phone_words::Adds::Items::0", "items"),
    ("phone_words::Adds::Rows::0", "rows"),
    ("phone_words::Named::Fonso::0", "id"),
    ("phone_words::Target::Question::0", "id"),
    ("phone_bytes::CanAdd::More::0", "count"),
    ("phone_signed::Facts::Permissions::0", "permissions"),
    ("phone_core::FileField::Question::0", "question"),
    ("phone_core::FileField::Question::1", "of"),
    ("phone_core::Prompt::Account::0", "what"),
    ("phone_core::Prompt::Card::0", "kind"),
    ("phone_core::Content::Shortcuts::0", "shortcuts"),
    ("phone_core::TextIs::Shown::0", "version"),
    ("phone_views::OnRoom::Older::0", "gap"),
    ("phone_views::OnRoom::GoTo::0", "post"),
    ("phone_views::OnRoom::Read::0", "seq"),
    ("phone_chat::Shows::Trouble::0", "why"),
    ("phone_chat::Shows::Closed::0", "why"),
    ("phone_chat::Who::Worker::0", "kind"),
    ("phone_chat::Says::Pictures::0", "pictures"),
    ("phone_details::WorkTime::InState::0", "since"),
    ("phone_notes::Problem::Refused::0", "code"),
    ("phone_notes::Copy::None::0", "why"),
    ("phone_rooms::RowKey::Event::0", "seq"),
    ("phone_rooms::RowKey::Sent::0", "command"),
    ("phone_rooms::RowKey::Gap::0", "after"),
    ("phone_chat::Who::Fonso::0", "name"),
    ("phone_chat::Who::Fonso::1", "id"),
    ("phone_chat::Who::Other::0", "what"),
    ("phone_chat::Who::Other::1", "name"),
    ("phone_core::Selected::Between::0", "one"),
    ("phone_core::Selected::Between::1", "other"),
    ("phone_core::Kind::OnDetails::0", "fonso"),
    ("phone_core::Kind::OnDetails::1", "what"),
    ("phone_core::Kind::OnRoom::0", "room"),
    ("phone_core::Kind::OnRoom::1", "what"),
    ("phone_views::RoomPageRow::Waits::key", "place"),
    ("outbox_words::Help::Step::0", "step"),
    ("outbox_words::Help::InstallProgram::0", "program"),
    ("outbox_words::Help::SwitchProgramOn::0", "program"),
    ("outbox_words::Help::ChooseFolder::0", "path"),
    ("phone_quotas::WhyNoReading::Says::0", "text"),
    ("phone_approval::End::At::0", "at"),
    ("phone_approval::GlanceLine::Question::0", "question"),
    ("phone_approval::GlanceLine::Secret::0", "secret"),
    ("phone_approval::Part::Lookalike::0", "text"),
    ("phone_approval::Outcome::NotDone::0", "reason"),
    ("phone_approval::Place::On::0", "computer"),
    ("phone_approval::TicksAllow::These::0", "permissions"),
    ("phone_board::Meta::ChangedAt::0", "at"),
    ("phone_changes::FormAnswer::Several::0", "choices"),
    ("phone_changes::Whom::Fonso::0", "fonso"),
    ("phone_core::Answer::Key::0", "key"),
    ("phone_core::Ask::CheckToRun::0", "title"),
    ("phone_core::Ask::DeleteKey::0", "key"),
    ("phone_core::Ask::UnwrapKeys::0", "wrapped"),
    ("phone_core::Ask::WrapKey::0", "key"),
    ("phone_core::Content::Chat::0", "number"),
    ("phone_core::Content::Chat::1", "batch"),
    ("phone_core::Content::Commands::0", "number"),
    ("phone_core::Content::Commands::1", "facts"),
    ("phone_core::Content::Home::0", "rows"),
    ("phone_core::Content::Home::1", "facts"),
    ("phone_core::Content::Bell::0", "rows"),
    ("phone_core::Content::Bell::1", "facts"),
    ("phone_core::Content::Permissions::0", "number"),
    ("phone_core::AskingWords::Question::0", "words"),
    ("phone_core::AskingWords::Sheet::0", "words"),
    ("phone_core::AskingWords::Instead::0", "words"),
    ("phone_core::Content::Permissions::1", "facts"),
    ("phone_core::Content::Question::0", "number"),
    ("phone_core::Content::Question::1", "page"),
    ("phone_core::Given::TakeBack::0", "question"),
    ("phone_core::Kind::Answer::0", "question"),
    ("phone_core::Kind::Answer::1", "answer"),
    ("phone_core::Kind::Layout::0", "layout"),
    ("phone_core::Kind::OnPage::0", "page"),
    ("phone_core::Kind::OnPage::1", "input"),
    ("phone_core::Kind::OnMessage::0", "message"),
    ("phone_core::Kind::OnMessage::1", "what"),
    ("phone_core::Kind::AlertsOf::0", "is_on"),
    ("phone_core::Kind::OnRecord::0", "page"),
    ("phone_core::Kind::OnRecord::1", "what"),
    ("phone_core::Kind::Clear::0", "rows"),
    ("phone_core::OnRecord::Piece::0", "number"),
    ("phone_core::End::RecordPiece::0", "text"),
    ("phone_core::End::Shared::0", "file"),
    ("phone_core::Kind::Told::0", "command"),
    ("phone_core::Kind::RemovePhone::0", "review"),
    ("phone_core::OnLeaving::Anyway::0", "review"),
    ("phone_core::LeavingStep::Refused::0", "word"),
    ("phone_core::OnJoining::Accepted::0", "yes"),
    ("phone_core::OnJoining::CloseOffer::0", "offer"),
    ("phone_core::OnJoining::Confirm::0", "computer"),
    ("phone_core::OnJoining::EnterCode::0", "code"),
    ("phone_core::OnJoining::LookAgain::0", "computer"),
    ("phone_core::OnJoining::Rename::0", "name"),
    ("phone_core::OnJoining::Returned::0", "address"),
    ("phone_core::OnJoining::Scanned::0", "text"),
    ("phone_core::OnCard::Typed::0", "version"),
    ("phone_core::OnCard::Typed::1", "text"),
    ("phone_core::OnPermissions::Confirm::0", "question"),
    ("phone_core::OnPermissions::Confirm::1", "computer"),
    ("phone_core::ProofAnswer::Chain::0", "certificates"),
    ("phone_core::ProofAnswer::Signature::0", "signature"),
    ("phone_core::Refused::Code::0", "code"),
    ("phone_core::Signal::LocalNetwork::0", "is_allowed"),
    ("phone_core::Signal::Metered::0", "is_metered"),
    ("phone_core::Signal::PictureGone::0", "file"),
    ("phone_join::AndroidAnswer::Google::0", "token"),
    ("phone_join::AndroidAnswer::Passkey::0", "json"),
    ("phone_join::Phase::Words::0", "words"),
    ("phone_question::Field::Own::0", "question"),
    ("phone_question::Field::Question::0", "question"),
    ("phone_question::Notice::NotDone::0", "what"),
    ("phone_question::Notice::NotDone::1", "why"),
    ("phone_question::Problem::Refused::0", "code"),
    ("phone_question::RecordedWhole::Rounds::0", "rounds"),
    ("phone_question::Silence::AheadAt::0", "at"),
    ("phone_question::Way::Reached::0", "at"),
    ("phone_question::Why::Refused::0", "code"),
    ("phone_question::Why::AgainBlocked::0", "reason"),
    ("phone_question::ClosedActions::Blocked::0", "reason"),
    ("phone_question::EarlierOutcome::Answered::0", "answer"),
    ("phone_question::EarlierOutcome::Defaulted::0", "answer"),
    ("phone_core::OnCommands::Pick::0", "command"),
    ("phone_commands::Given::Choice::0", "value"),
    ("phone_commands::Given::Switch::0", "is_on"),
    ("phone_commands::Field::Switch::0", "is_on"),
    ("phone_commands::Field::Fonso::0", "name"),
    ("phone_commands::Notice::NothingRan::0", "why"),
    ("phone_commands::How::NothingRan::0", "why"),
    ("phone_commands::How::OtherWord::0", "word"),
    ("phone_commands::WhyNothing::Said::0", "word"),
    ("phone_commands::WhyNothing::Refused::0", "code"),
    ("phone_core::Signal::Front::0", "on_screen"),
    ("phone_core::Given::TakeAway::0", "gone"),
    ("phone_core::Ask::LookAtApprovalKey::0", "key"),
    ("phone_core::Answer::Signed::0", "signature"),
    ("phone_core::OnPermissions::PutAway::0", "said"),
    ("phone_permissions::HolderKey::Project::0", "folder"),
    ("phone_permissions::Seen::NotSince::0", "at"),
    ("phone_permissions::MailTo::Address::0", "address"),
    ("phone_permissions::MailTo::AnyoneAt::0", "domain"),
    ("phone_permissions::MailTo::RepliesTo::0", "address"),
    ("phone_signed::Who::Plugin::0", "name"),
    ("phone_signed::Who::Module::0", "name"),
    ("phone_signed::VaultEntries::One::0", "id"),
    ("phone_signed::VaultEntries::Category::0", "category"),
    ("phone_signed::OnlyNo::Unreadable::0", "part"),
    ("phone_signed::OnlyNo::Contradiction::0", "about"),
    ("phone_signed::OnlyNo::UnknownWord::0", "member"),
    ("phone_signed::RunsOn::Member::0", "computer"),
    ("phone_signed::Value::Number::0", "digits"),
    ("phone_signed::Value::List::0", "values"),
    ("phone_signed::Value::Object::0", "members"),
];

/// What a value of such a type is called where Rust has no name for it. Without a line here it's the name of the type.
const NAMES_BY_TYPE: &[(&str, &str)] = &[
    ("chat_outbox::RequestTooLong", "size"),
    ("phone_secrets::ChangeBlocked", "why"),
    ("phone_core::OnDeleting", "what"),
    ("phone_views::FilterNews", "news"),
    ("phone_install::AccessOperation", "operation"),
    ("phone_secrets::KeepEnd", "end"),
    ("phone_join::ProxyTrouble", "why"),
    ("phone_all::HireOf", "hire"),
    ("phone_all::MakingNow", "making"),
    ("phone_all::ProposalNow", "proposal"),
    ("phone_all::ReadNow", "now"),
    ("phone_bytes::WipedBytes", "bytes"),
    ("phone_catalog::NoButton", "why"),
    ("phone_connections::NotStarted", "why"),
    ("phone_core::CallNumber", "call"),
    ("phone_core::CallOrder", "order"),
    ("phone_core::CallReport", "report"),
    ("phone_core::CallsFacts", "facts"),
    ("phone_core::OnCall", "what"),
    ("phone_feature::AndroidEnd", "end"),
    ("phone_feature::AskAndroid", "what"),
    ("phone_feature::PasskeyGave", "gave"),
    ("phone_hiring::CannotHire", "why"),
    ("phone_recovery::AskPasskey", "ask"),
    ("phone_recovery::NoMake", "why"),
    ("phone_setup::MoveQuestion", "question"),
    ("phone_setup::WhyNot", "why"),
    ("phone_call::CameraTrouble", "why"),
    ("phone_core::OnVoice", "what"),
    ("phone_core::RecordFacts", "facts"),
    ("phone_core::StorageFacts", "facts"),
    ("phone_core::RecorderOrder", "order"),
    ("phone_core::FieldsFacts", "facts"),
    ("phone_voice::NotBegun", "why"),
    ("phone_core::OnStep", "what"),
    ("phone_core::OnSearch", "what"),
    ("phone_core::OpenStep", "step"),
    ("phone_core::OpenDocument", "document"),
    ("phone_core::OnDocument", "what"),
    ("phone_bytes::OnFeature", "what"),
    ("phone_question::NoPhoto", "why"),
    ("phone_documents::NoPage", "why"),
    ("phone_documents::PageTrouble", "why"),
    ("phone_documents::Trouble", "why"),
    ("phone_documents::WebPage", "page"),
    ("phone_documents::ManifestFault", "fault"),
    ("phone_core::ToShare", "share"),
    ("phone_core::InShare", "share"),
    ("phone_core::ShareFacts", "facts"),
    ("phone_core::NotesNews", "news"),
    ("phone_core::SearchNews", "news"),
    ("phone_core::StepNews", "news"),
    ("phone_core::DocumentNews", "news"),
    ("phone_core::VersionPage", "page"),
    ("phone_core::OpenNotes", "notes"),
    ("phone_core::OnNotes", "what"),
    ("phone_core::OpenChat", "chat"),
    ("phone_core::OpenTranscript", "transcript"),
    ("phone_core::OnChat", "what"),
    ("phone_core::OnCommands", "what"),
    ("phone_views::DetailsNews", "news"),
    ("phone_views::RoomNews", "news"),
    ("phone_notes::SetNumber", "set"),
    ("phone_notes::CannotOpen", "why"),
    ("phone_notes::CannotShow", "why"),
    ("phone_notes::CannotQuote", "why"),
    ("phone_rooms::PostRow", "post"),
    ("phone_details::ClosedAsk", "ask"),
    ("phone_details::WorkKind", "kind"),
    ("phone_rooms::ListedRoom", "room"),
    ("phone_approval::NoCheck", "why"),
    ("phone_board::OwnWords", "words"),
    ("phone_board::WhichFonso", "fonso"),
    ("phone_core::AppFacts", "facts"),
    ("phone_core::Closed", "why"),
    ("phone_core::OnApproval", "what"),
    ("phone_core::OnJoining", "what"),
    ("phone_core::OnLeaving", "step"),
    ("phone_core::OnQuestion", "what"),
    ("phone_core::OpenPage", "page"),
    ("phone_core::PhoneNetwork", "network"),
    ("phone_core::ProofAnswer", "answer"),
    ("phone_core::Refused", "why"),
    ("phone_core::RoomsFacts", "facts"),
    ("phone_join::AndroidAnswer", "answer"),
    ("phone_join::ProofReason", "why"),
    ("phone_join::Refusal", "why"),
    ("phone_join::SignInWith", "way"),
    ("phone_join::WhyNotPaired", "why"),
    ("phone_views::BellOrder", "order"),
    ("phone_views::DockCommand", "command"),
    ("phone_views::FonsoNews", "news"),
    ("phone_core::AccountFacts", "facts"),
    ("phone_core::AlertsAre", "how"),
    ("phone_core::PushAddress", "address"),
    ("phone_core::OnAccount", "what"),
    ("phone_core::OnCard", "what"),
    ("phone_core::OnPermissions", "what"),
    ("phone_core::ToFonso", "message"),
    ("phone_core::ApprovalKeyIs", "key"),
    ("phone_core::SmallerPhoto", "photo"),
    ("phone_core::InField", "draft"),
    ("phone_core::PermissionsForm", "form"),
    ("phone_core::PermissionsFound", "found"),
    ("chat_outbox::FileTrouble", "why"),
    ("phone_permissions::HolderPage", "page"),
    ("phone_permissions::ComputerName", "computer"),
    ("phone_permissions::MailRule", "rule"),
    ("phone_permissions::NotRevoked", "why"),
    ("phone_approval::AtVault", "step"),
    ("phone_approval::SignedLine", "line"),
    ("phone_approval::NotHere", "why"),
    ("phone_signed::OnlyNo", "why"),
    ("phone_signed::NothingOn", "why"),
    ("phone_signed::VaultGrant", "grant"),
    ("phone_wire::VaultCode", "code"),
    ("phone_devices::CardRow", "row"),
];

/// A type that holds one text and shows it only through functions.
#[derive(Debug)]
pub struct Leaf {
    pub path: &'static str,
    /// The text of `{}`, as `&str`.
    pub write: &'static str,
    /// The value from the text `{}`, which is a `&str`. An error is `Malformed`.
    pub read: &'static str,
    /// Makes one for a test, from `random`.
    pub random: &'static str,
}

const LEAVES: &[Leaf] = &[
    Leaf::id("phone_merge::FonsoId"),
    Leaf::id("phone_merge::ComputerKey"),
    Leaf::id("phone_merge::RoomId"),
    Leaf::id("phone_merge::QuestionId"),
    Leaf::id("phone_merge::ApprovalId"),
    Leaf::id("phone_notes::ReviewId"),
    Leaf::id("phone_notes::NoteKey"),
    Leaf::id("phone_notes::DraftId"),
    Leaf::id("phone_notes::SetNumber"),
    Leaf::id("phone_board::OwnWords"),
    Leaf::name(
        "phone_permissions::RowKey",
        "{}.into()",
        "phone_permissions::RowKey::from(&*random.id::<String>())",
    ),
    Leaf {
        path: "phone_permissions::TheirWords",
        write: "{}.as_str()",
        read: "crate::examples::their_words({})",
        random: "their_words(&random.id::<String>())",
    },
    Leaf {
        path: "phone_devices::Typed",
        // Nobody can read it, so this only finds one that a test has made.
        write: "crate::examples::typed({})",
        read: "phone_devices::Typed::new({})",
        random: "phone_devices::Typed::new(random.text::<String>())",
    },
    Leaf::name(
        "phone_hiring::Words",
        "phone_hiring::Words::from({})",
        "phone_hiring::Words::from(random.text::<String>())",
    ),
    Leaf::name(
        "phone_rooms::Words",
        "phone_rooms::Words::for_tests({})",
        "phone_rooms::Words::for_tests(random.text::<String>())",
    ),
    Leaf::name(
        "phone_devices::Digits",
        "phone_devices::Digits::for_tests({})",
        "phone_devices::Digits::for_tests(random.id::<String>())",
    ),
    Leaf {
        path: "phone_alerts::Ticket",
        write: "&{}.to_hex()",
        read: "phone_alerts::Ticket::for_tests({})",
        random: "phone_alerts::Ticket::for_tests(random.exactly())",
    },
    Leaf::name(
        "phone_changes::Words",
        "{}.into()",
        "phone_changes::Words::from(random.id::<String>())",
    ),
    Leaf {
        path: "phone_join::Secret",
        write: "{}.expose()",
        read: "phone_join::Secret::new({})",
        random: "phone_join::Secret::new(random.id::<String>())",
    },
    Leaf::name(
        "phone_join::Address",
        "phone_join::Address::new({})",
        "phone_join::Address::new(&random.id::<String>())",
    ),
    Leaf {
        path: "phone_wire::Json",
        write: "{}.get()",
        read: "json({})?",
        random: "some_json(random)",
    },
    Leaf::name(
        "chat_outbox::ComputerId",
        "chat_outbox::ComputerId::new({})",
        "chat_outbox::ComputerId::new(random.id::<String>())",
    ),
    Leaf::name(
        "chat_outbox::FileId",
        "chat_outbox::FileId::new({})",
        "chat_outbox::FileId::new(random.id::<String>())",
    ),
    Leaf::name(
        "phone_voice::RecordingId",
        "phone_voice::RecordingId::new({})",
        "phone_voice::RecordingId::new(random.id::<String>())",
    ),
    Leaf::name(
        "chat_outbox::MessageId",
        "chat_outbox::MessageId::new({})",
        "chat_outbox::MessageId::new(random.id::<String>())",
    ),
];

impl Leaf {
    /// A name or an id that shows its text with `as_str`.
    const fn name(path: &'static str, read: &'static str, random: &'static str) -> Self {
        Self {
            path,
            write: "{}.as_str()",
            read,
            random,
        }
    }

    /// The usual id of a thing of the computers.
    const fn id(path: &'static str) -> Self {
        Self::name(path, "{}.into()", "random.id()")
    }
}

pub fn leaf(path: &str) -> Option<&'static Leaf> {
    LEAVES.iter().find(|leaf| leaf.path == path)
}

pub fn name(path: &str) -> Option<&'static str> {
    NAMES
        .iter()
        .find(|(of, _)| *of == path)
        .map(|(_, name)| *name)
}

pub fn renamed(path: &str) -> Option<String> {
    let line = RENAMED.iter().find(|(of, _)| *of == path);
    line.map(|(_, name)| (*name).to_owned())
}

pub fn package(of: &str, module: &[String]) -> Option<&'static str> {
    // Recorded card text still uses the `causes` package in Kotlin even though the Rust types are now shared.
    if module == ["card_words", "filed"] {
        return Some("causes");
    }
    if AT_THE_TOP.contains(&of) {
        return None;
    }
    let line = PACKAGES.iter().find(|(its, _)| *its == of);
    let name = line.map_or(of.trim_start_matches("phone_"), |(_, package)| package);
    // The tool runs once and ends, so nothing is lost by keeping it.
    Some(Box::leak(name.replace('_', "").into_boxed_str()))
}

pub fn name_by_type(path: &str) -> Option<&'static str> {
    NAMES_BY_TYPE
        .iter()
        .find(|(of, _)| *of == path)
        .map(|(_, name)| *name)
}

/// A line that is for nothing is a mistake, or the type has another name by now.
pub fn check_that_all_are_used(model: &Model) -> Result<(), Trouble> {
    let mut paths = BTreeSet::new();
    for ty in &model.types {
        paths.insert(ty.path.clone());
        let its = |of: &str, member: &str| format!("{of}::{member}");
        match &ty.shape {
            Shape::Struct(members) => {
                paths.extend(members.iter().map(|member| its(&ty.path, &member.rust)))
            }
            Shape::Words(variants) | Shape::Variants(variants) => {
                for variant in variants {
                    let path = its(&ty.path, &variant.name);
                    paths.extend(
                        variant
                            .members
                            .iter()
                            .map(|member| its(&path, &member.rust)),
                    );
                    paths.insert(path);
                }
            }
            Shape::Wrapper(_) | Shape::Leaf(_) => {}
        }
        paths.extend(ty.left_out.iter().map(|its| its.path.clone()));
    }
    let lines = (NAMES
        .iter()
        .chain(NAMES_BY_TYPE)
        .chain(KEYS)
        .chain(RENAMED)
        .map(|(path, _)| path))
    .chain(LEFT_OUT.iter().map(|(path, ..)| path))
    .chain(MADE_FOR_TESTS.iter().map(|(path, _)| path))
    .chain(DOCS_FROM.iter().map(|(path, _)| path))
    .chain(LEAVES.iter().map(|leaf| &leaf.path))
    .chain(INTERNAL)
    .chain(GIVEN_BACK);
    for path in lines {
        if !paths.contains(*path) {
            return Err(format!(
                "a line of the choices names {path}, and nothing with this name crosses"
            ));
        }
    }
    Ok(())
}
