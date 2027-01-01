// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.

//! From bytes to the types of the core.
#![allow(
    clippy::all,
    clippy::pedantic,
    dead_code,
    unused_imports,
    unused_parens,
    unused_variables,
    missing_docs
)]

use phone_flat as flat;

use crate::pieces::{fresh_random_bytes, ip, json};
use crate::up::Malformed;

pub(crate) fn in_sentences_sentence(
    from: flat::InSentencesSentence<'_>,
) -> Result<sentences::Sentence, Malformed> {
    Ok(sentences::Sentence {
        language: in_sentences_language(from.language())?,
        pieces: match from.pieces() {
            Some(it) => it
                .iter()
                .map(|it| Ok(in_sentences_piece(it)?))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
    })
}

pub(crate) fn in_sentences_language(
    from: flat::InSentencesLanguage,
) -> Result<sentences::Language, Malformed> {
    Ok(match from {
        flat::InSentencesLanguage::English => sentences::Language::English,
        flat::InSentencesLanguage::Turkish => sentences::Language::Turkish,
        flat::InSentencesLanguage::Spanish => sentences::Language::Spanish,
        flat::InSentencesLanguage::German => sentences::Language::German,
        flat::InSentencesLanguage::French => sentences::Language::French,
        flat::InSentencesLanguage::SimplifiedChinese => sentences::Language::SimplifiedChinese,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_sentences_piece(
    from: flat::InSentencesPiece<'_>,
) -> Result<sentences::Piece, Malformed> {
    Ok(match from.variant() {
        flat::InSentencesPieceVariant::Words => {
            sentences::Piece::Words(from.text().ok_or(Malformed)?.into())
        }
        flat::InSentencesPieceVariant::Name => sentences::Piece::Name {
            text: from.text().ok_or(Malformed)?.into(),
            of: in_sentences_of(from.of())?,
            id: match from.id() {
                Some(it) => Some(it.into()),
                None => None,
            },
        },
        flat::InSentencesPieceVariant::Quote => sentences::Piece::Quote {
            text: from.text().ok_or(Malformed)?.into(),
            from: match from.from() {
                Some(it) => Some(it.into()),
                None => None,
            },
        },
        flat::InSentencesPieceVariant::Count => sentences::Piece::Count(from.number()),
        flat::InSentencesPieceVariant::Size => sentences::Piece::Size(from.bytes()),
        flat::InSentencesPieceVariant::Money => sentences::Piece::Money {
            nanos: from.nanos(),
            currency: from.currency().ok_or(Malformed)?.into(),
        },
        flat::InSentencesPieceVariant::Time => sentences::Piece::Time {
            at: from.at(),
            form: in_sentences_time_form(from.form())?,
        },
        flat::InSentencesPieceVariant::Countdown => sentences::Piece::Countdown {
            until: from.until(),
        },
        flat::InSentencesPieceVariant::Duration => sentences::Piece::Duration(from.millis()),
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_sentences_of(from: flat::InSentencesOf) -> Result<sentences::Of, Malformed> {
    Ok(match from {
        flat::InSentencesOf::Fonso => sentences::Of::Fonso,
        flat::InSentencesOf::Computer => sentences::Of::Computer,
        flat::InSentencesOf::Project => sentences::Of::Project,
        flat::InSentencesOf::Provider => sentences::Of::Provider,
        flat::InSentencesOf::Program => sentences::Of::Program,
        flat::InSentencesOf::Module => sentences::Of::Module,
        flat::InSentencesOf::Model => sentences::Of::Model,
        flat::InSentencesOf::Other => sentences::Of::Other,
        flat::InSentencesOf::Workspace => sentences::Of::Workspace,
        flat::InSentencesOf::Plugin => sentences::Of::Plugin,
        flat::InSentencesOf::Address => sentences::Of::Address,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_sentences_time_form(
    from: flat::InSentencesTimeForm,
) -> Result<sentences::TimeForm, Malformed> {
    Ok(match from {
        flat::InSentencesTimeForm::Moment => sentences::TimeForm::Moment,
        flat::InSentencesTimeForm::Day => sentences::TimeForm::Day,
        flat::InSentencesTimeForm::Clock => sentences::TimeForm::Clock,
        flat::InSentencesTimeForm::Left => sentences::TimeForm::Left,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_files_file(from: flat::InFilesFile<'_>) -> Result<chat_files::File, Malformed> {
    Ok(chat_files::File {
        id: chat_outbox::FileId::new(from.id()),
        stored_as: from.stored_as().into(),
        name: from.name().into(),
        mime: from.mime().into(),
        size: from.size(),
        sha256: from.sha256().into(),
        long_side: match from.long_side() {
            Some(it) => Some(it),
            None => None,
        },
    })
}

pub(crate) fn view(from: flat::View<'_>) -> Result<phone_core::View, Malformed> {
    Ok(match from.variant() {
        flat::ViewVariant::App => phone_core::View::App,
        flat::ViewVariant::Home => phone_core::View::Home,
        flat::ViewVariant::Bell => phone_core::View::Bell,
        flat::ViewVariant::Filter => phone_core::View::Filter,
        flat::ViewVariant::Rooms => phone_core::View::Rooms,
        flat::ViewVariant::Room => phone_core::View::Room(from.room().ok_or(Malformed)?.into()),
        flat::ViewVariant::Fonso => phone_core::View::Fonso(from.fonso().ok_or(Malformed)?.into()),
        flat::ViewVariant::Details => {
            phone_core::View::Details(from.fonso().ok_or(Malformed)?.into())
        }
        flat::ViewVariant::Question => phone_core::View::Question,
        flat::ViewVariant::Approval => phone_core::View::Approval,
        flat::ViewVariant::Notes => phone_core::View::Notes,
        flat::ViewVariant::Version => phone_core::View::Version,
        flat::ViewVariant::Document => phone_core::View::Document,
        flat::ViewVariant::Account => phone_core::View::Account,
        flat::ViewVariant::Chat => phone_core::View::Chat,
        flat::ViewVariant::Commands => phone_core::View::Commands,
        flat::ViewVariant::Step => phone_core::View::Step,
        flat::ViewVariant::Search => phone_core::View::Search,
        flat::ViewVariant::Permissions => phone_core::View::Permissions,
        flat::ViewVariant::Share => phone_core::View::Share {
            query: from.query().ok_or(Malformed)?.into(),
        },
        flat::ViewVariant::Fields => phone_core::View::Fields,
        flat::ViewVariant::Calls => phone_core::View::Calls,
        flat::ViewVariant::Shortcuts => phone_core::View::Shortcuts,
        flat::ViewVariant::Record => phone_core::View::Record,
        flat::ViewVariant::Storage => phone_core::View::Storage,
        flat::ViewVariant::Feature => phone_core::View::Feature(
            crate::name_of_feature(from.feature().ok_or(Malformed)?.into()).ok_or(Malformed)?,
        ),
        _ => return Err(Malformed),
    })
}

pub(crate) fn field(from: flat::Field<'_>) -> Result<phone_store::Field, Malformed> {
    Ok(match from.variant() {
        flat::FieldVariant::Fonso => {
            phone_store::Field::Fonso(from.fonso().ok_or(Malformed)?.into())
        }
        flat::FieldVariant::Room => phone_store::Field::Room(from.room().ok_or(Malformed)?.into()),
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_notes_document(
    from: flat::InNotesDocument<'_>,
) -> Result<phone_notes::Document, Malformed> {
    Ok(match from.variant() {
        flat::InNotesDocumentVariant::File => phone_notes::Document::File {
            fonso: from.fonso().ok_or(Malformed)?.into(),
            path: from.path().ok_or(Malformed)?.into(),
        },
        flat::InNotesDocumentVariant::Attachment => phone_notes::Document::Attachment {
            question: from.question().ok_or(Malformed)?.into(),
            artifact: from.artifact().ok_or(Malformed)?.into(),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_devices_displayed_actions(
    from: flat::InDevicesDisplayedActions<'_>,
) -> Result<phone_devices::account_removal::DisplayedActions, Malformed> {
    Ok(phone_devices::account_removal::DisplayedActions {
        sheet: in_devices_sheet(from.sheet())?,
        revision: phone_devices::account_removal::ActionRevision(from.revision()),
    })
}

pub(crate) fn in_devices_sheet(
    from: flat::InDevicesSheet<'_>,
) -> Result<phone_devices::account_removal::Sheet, Malformed> {
    Ok(phone_devices::account_removal::Sheet {
        account: phone_devices::account_removal::AccountLifetime(from.account()),
        id: phone_devices::account_removal::SheetId(from.id()),
    })
}

pub(crate) fn approval_key(
    from: flat::ApprovalKey<'_>,
) -> Result<phone_merge::ApprovalKey, Malformed> {
    Ok(phone_merge::ApprovalKey {
        computer: from.computer().into(),
        id: from.id().into(),
    })
}

pub(crate) fn waits_key(from: flat::WaitsKey<'_>) -> Result<phone_views::WaitsKey, Malformed> {
    Ok(phone_views::WaitsKey {
        feature: from.feature().into(),
        code: from.code().into(),
        computer: from.computer().into(),
        since: from.since(),
    })
}

pub(crate) fn in_changes_owed(
    from: flat::InChangesOwed<'_>,
) -> Result<phone_changes::Owed, Malformed> {
    Ok(match from.variant() {
        flat::InChangesOwedVariant::NoticeRead => phone_changes::Owed::NoticeRead {
            notice: from.notice(),
        },
        flat::InChangesOwedVariant::NoticesRead => phone_changes::Owed::NoticesRead(
            in_changes_all_read(from.all_read().ok_or(Malformed)?)?,
        ),
        flat::InChangesOwedVariant::NoticeDismissed => phone_changes::Owed::NoticeDismissed {
            notice: from.notice(),
        },
        flat::InChangesOwedVariant::NoticeMuted => phone_changes::Owed::NoticeMuted {
            notice: from.notice(),
            scope: in_changes_mute_scope(from.scope())?,
            time: in_changes_mute_time(from.time())?,
        },
        flat::InChangesOwedVariant::RoomRead => phone_changes::Owed::RoomRead {
            room: from.room().ok_or(Malformed)?.into(),
            through: from.through(),
        },
        flat::InChangesOwedVariant::PostSettled => phone_changes::Owed::PostSettled {
            room: from.room().ok_or(Malformed)?.into(),
            post: from.post().ok_or(Malformed)?.into(),
        },
        flat::InChangesOwedVariant::CardAllowed => phone_changes::Owed::CardAllowed {
            card: from.card().ok_or(Malformed)?.into(),
            round: from.round(),
            command: from.command(),
            answer: phone_changes::CardAnswer(from.answer().ok_or(Malformed)?.into()),
            until: from.until(),
            left_out: match from.left_out() {
                Some(it) => it
                    .iter()
                    .map(|it| Ok(in_changes_not_granted(it)?))
                    .collect::<Result<_, Malformed>>()?,
                None => Default::default(),
            },
        },
        flat::InChangesOwedVariant::SenderKeys => phone_changes::Owed::SenderKeys {
            ids: match from.ids() {
                Some(it) => it
                    .iter()
                    .map(|it| Ok(it.into()))
                    .collect::<Result<_, Malformed>>()?,
                None => Default::default(),
            },
            seal_key: match from.seal_key() {
                Some(it) => Some(it.into()),
                None => None,
            },
            secret_ids: match from.secret_ids() {
                Some(it) => it
                    .iter()
                    .map(|it| Ok(pair_of_text_and_text(it)?))
                    .collect::<Result<_, Malformed>>()?,
                None => Default::default(),
            },
        },
        flat::InChangesOwedVariant::Here => phone_changes::Owed::Here {
            person: person_is(from.person().ok_or(Malformed)?)?,
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_changes_all_read(
    from: flat::InChangesAllRead<'_>,
) -> Result<phone_changes::AllRead, Malformed> {
    Ok(phone_changes::AllRead {
        through: from.through(),
        unread: match from.unread() {
            Some(it) => it
                .iter()
                .map(|it| Ok(it))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
        how: in_changes_how_read(from.how())?,
    })
}

pub(crate) fn in_changes_how_read(
    from: flat::InChangesHowRead<'_>,
) -> Result<phone_changes::HowRead, Malformed> {
    Ok(match from.variant() {
        flat::InChangesHowReadVariant::AtOnce => phone_changes::HowRead::AtOnce,
        flat::InChangesHowReadVariant::Unanswered => {
            phone_changes::HowRead::Unanswered(from.number())
        }
        flat::InChangesHowReadVariant::NeedsNumbers => phone_changes::HowRead::NeedsNumbers,
        flat::InChangesHowReadVariant::OneByOne => phone_changes::HowRead::OneByOne,
        flat::InChangesHowReadVariant::Listed => phone_changes::HowRead::Listed,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_changes_mute_scope(
    from: flat::InChangesMuteScope,
) -> Result<phone_changes::MuteScope, Malformed> {
    Ok(match from {
        flat::InChangesMuteScope::Sender => phone_changes::MuteScope::Sender,
        flat::InChangesMuteScope::Kind => phone_changes::MuteScope::Kind,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_changes_mute_time(
    from: flat::InChangesMuteTime,
) -> Result<phone_changes::MuteTime, Malformed> {
    Ok(match from {
        flat::InChangesMuteTime::Day => phone_changes::MuteTime::Day,
        flat::InChangesMuteTime::Week => phone_changes::MuteTime::Week,
        flat::InChangesMuteTime::Forever => phone_changes::MuteTime::Forever,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_changes_not_granted(
    from: flat::InChangesNotGranted<'_>,
) -> Result<phone_changes::NotGranted, Malformed> {
    Ok(phone_changes::NotGranted {
        request: from.request().into(),
        code: vault_code(from.code())?,
    })
}

pub(crate) fn vault_code(from: flat::VaultCode<'_>) -> Result<phone_wire::VaultCode, Malformed> {
    Ok(match from.variant() {
        flat::VaultCodeVariant::ApprovalInvalid => phone_wire::VaultCode::ApprovalInvalid,
        flat::VaultCodeVariant::PhoneNotRegistered => phone_wire::VaultCode::PhoneNotRegistered,
        flat::VaultCodeVariant::PhoneNotAttested => phone_wire::VaultCode::PhoneNotAttested,
        flat::VaultCodeVariant::PhoneKeyConflict => phone_wire::VaultCode::PhoneKeyConflict,
        flat::VaultCodeVariant::ApprovalKeyUnproven => phone_wire::VaultCode::ApprovalKeyUnproven,
        flat::VaultCodeVariant::PairingUnavailable => phone_wire::VaultCode::PairingUnavailable,
        flat::VaultCodeVariant::StoreError => phone_wire::VaultCode::StoreError,
        flat::VaultCodeVariant::NotFound => phone_wire::VaultCode::NotFound,
        flat::VaultCodeVariant::PhoneAccessOff => phone_wire::VaultCode::PhoneAccessOff,
        flat::VaultCodeVariant::SyncNotReady => phone_wire::VaultCode::SyncNotReady,
        flat::VaultCodeVariant::LocalProgramsDisabled => {
            phone_wire::VaultCode::LocalProgramsDisabled
        }
        flat::VaultCodeVariant::HomeElsewhere => phone_wire::VaultCode::HomeElsewhere,
        flat::VaultCodeVariant::SetupIncomplete => phone_wire::VaultCode::SetupIncomplete,
        flat::VaultCodeVariant::RemoteSetupIncomplete => {
            phone_wire::VaultCode::RemoteSetupIncomplete
        }
        flat::VaultCodeVariant::AlreadyDecided => phone_wire::VaultCode::AlreadyDecided,
        flat::VaultCodeVariant::Expired => phone_wire::VaultCode::Expired,
        flat::VaultCodeVariant::StatementChanged => phone_wire::VaultCode::StatementChanged,
        flat::VaultCodeVariant::PrincipalNotEnrolled => phone_wire::VaultCode::PrincipalNotEnrolled,
        flat::VaultCodeVariant::EnrollmentNameInUse => phone_wire::VaultCode::EnrollmentNameInUse,
        flat::VaultCodeVariant::EnrollmentNameHasGrants => {
            phone_wire::VaultCode::EnrollmentNameHasGrants
        }
        flat::VaultCodeVariant::GrantConflict => phone_wire::VaultCode::GrantConflict,
        flat::VaultCodeVariant::CredentialReplaced => phone_wire::VaultCode::CredentialReplaced,
        flat::VaultCodeVariant::GrantRevocationsPending => {
            phone_wire::VaultCode::GrantRevocationsPending
        }
        flat::VaultCodeVariant::LimitExceeded => phone_wire::VaultCode::LimitExceeded,
        flat::VaultCodeVariant::InvalidParams => phone_wire::VaultCode::InvalidParams,
        flat::VaultCodeVariant::UnknownMethod => phone_wire::VaultCode::UnknownMethod,
        flat::VaultCodeVariant::Other => {
            phone_wire::VaultCode::Other(from.word().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn person_is(from: flat::PersonIs<'_>) -> Result<phone_wire::PersonIs, Malformed> {
    Ok(match from.variant() {
        flat::PersonIsVariant::InFront => phone_wire::PersonIs::InFront {
            chat_of: match from.chat_of() {
                Some(it) => Some(it.into()),
                None => None,
            },
        },
        flat::PersonIsVariant::InBack => phone_wire::PersonIs::InBack,
        flat::PersonIsVariant::Locked => phone_wire::PersonIs::Locked,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_programs_program(
    from: flat::InProgramsProgram<'_>,
) -> Result<phone_programs::Program, Malformed> {
    Ok(match from.variant() {
        flat::InProgramsProgramVariant::ClaudeCode => phone_programs::Program::ClaudeCode,
        flat::InProgramsProgramVariant::Antigravity => phone_programs::Program::Antigravity,
        flat::InProgramsProgramVariant::OpenCode => phone_programs::Program::OpenCode,
        flat::InProgramsProgramVariant::Pi => phone_programs::Program::Pi,
        flat::InProgramsProgramVariant::ModelRunner => phone_programs::Program::ModelRunner,
        flat::InProgramsProgramVariant::Other => {
            phone_programs::Program::Other(from.word().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_words_target(
    from: flat::InWordsTarget<'_>,
) -> Result<phone_words::Target, Malformed> {
    Ok(match from.variant() {
        flat::InWordsTargetVariant::Web => phone_words::Target::Web {
            address: from.address().ok_or(Malformed)?.into(),
            misled: match from.misled() {
                Some(it) => Some(in_words_misled(it)?),
                None => None,
            },
        },
        flat::InWordsTargetVariant::File => phone_words::Target::File {
            path: from.path().ok_or(Malformed)?.into(),
            line: match from.line() {
                Some(it) => Some(it),
                None => None,
            },
        },
        flat::InWordsTargetVariant::Artifact => phone_words::Target::Artifact {
            id: from.id().ok_or(Malformed)?.into(),
            words: match from.words() {
                Some(it) => Some(it.into()),
                None => None,
            },
        },
        flat::InWordsTargetVariant::Question => {
            phone_words::Target::Question(from.id().ok_or(Malformed)?.into())
        }
        flat::InWordsTargetVariant::Nothing => phone_words::Target::Nothing,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_words_misled(
    from: flat::InWordsMisled<'_>,
) -> Result<phone_words::Misled, Malformed> {
    Ok(phone_words::Misled {
        says: from.says().into(),
        leads: from.leads().into(),
        address: from.address().into(),
    })
}

pub(crate) fn bell_order(from: flat::BellOrder) -> Result<phone_views::BellOrder, Malformed> {
    Ok(match from {
        flat::BellOrder::OldestFirst => phone_views::BellOrder::OldestFirst,
        flat::BellOrder::NewestFirst => phone_views::BellOrder::NewestFirst,
        _ => return Err(Malformed),
    })
}

pub(crate) fn filter_value(
    from: flat::FilterValue<'_>,
) -> Result<phone_views::FilterValue, Malformed> {
    Ok(match from.variant() {
        flat::FilterValueVariant::Workspace => {
            phone_views::FilterValue::Workspace(from.id().ok_or(Malformed)?.into())
        }
        flat::FilterValueVariant::Program => {
            phone_views::FilterValue::Program(from.word().ok_or(Malformed)?.into())
        }
        flat::FilterValueVariant::Label => {
            phone_views::FilterValue::Label(from.label().ok_or(Malformed)?.into())
        }
        flat::FilterValueVariant::Computer => {
            phone_views::FilterValue::Computer(from.computer().ok_or(Malformed)?.into())
        }
        flat::FilterValueVariant::Project => {
            phone_views::FilterValue::Project(from.id().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_details_work_key(
    from: flat::InDetailsWorkKey<'_>,
) -> Result<phone_details::WorkKey, Malformed> {
    Ok(phone_details::WorkKey {
        kind: in_details_work_kind(from.kind())?,
        id: from.id().into(),
    })
}

pub(crate) fn in_details_work_kind(
    from: flat::InDetailsWorkKind<'_>,
) -> Result<phone_details::WorkKind, Malformed> {
    Ok(match from.variant() {
        flat::InDetailsWorkKindVariant::Mason => phone_details::WorkKind::Mason,
        flat::InDetailsWorkKindVariant::Sidekick => phone_details::WorkKind::Sidekick,
        flat::InDetailsWorkKindVariant::Consult => phone_details::WorkKind::Consult,
        flat::InDetailsWorkKindVariant::Campaign => phone_details::WorkKind::Campaign,
        flat::InDetailsWorkKindVariant::Other => {
            phone_details::WorkKind::Other(from.word().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_rooms_row_key(
    from: flat::InRoomsRowKey<'_>,
) -> Result<phone_rooms::RowKey, Malformed> {
    Ok(match from.variant() {
        flat::InRoomsRowKeyVariant::Event => phone_rooms::RowKey::Event(from.seq()),
        flat::InRoomsRowKeyVariant::Sent => {
            phone_rooms::RowKey::Sent(from.command().ok_or(Malformed)?.into())
        }
        flat::InRoomsRowKeyVariant::Gap => phone_rooms::RowKey::Gap(from.after()),
        flat::InRoomsRowKeyVariant::New => phone_rooms::RowKey::New,
        _ => return Err(Malformed),
    })
}

pub(crate) fn link_in(from: flat::LinkIn<'_>) -> Result<phone_core::LinkIn, Malformed> {
    Ok(match from.variant() {
        flat::LinkInVariant::Chat => {
            phone_core::LinkIn::Chat(in_documents_chat(from.chat().ok_or(Malformed)?)?)
        }
        flat::LinkInVariant::Board => {
            phone_core::LinkIn::Board(from.fonso().ok_or(Malformed)?.into())
        }
        flat::LinkInVariant::Elsewhere => phone_core::LinkIn::Elsewhere,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_documents_chat(
    from: flat::InDocumentsChat<'_>,
) -> Result<phone_documents::Chat, Malformed> {
    Ok(phone_documents::Chat {
        computer: from.computer().into(),
        harness: from.harness().into(),
        session: from.session().into(),
    })
}

pub(crate) fn in_documents_opens(
    from: flat::InDocumentsOpens<'_>,
) -> Result<phone_documents::Opens, Malformed> {
    Ok(match from.variant() {
        flat::InDocumentsOpensVariant::Not => phone_documents::Opens::Not,
        flat::InDocumentsOpensVariant::Web => phone_documents::Opens::Web {
            address: from.address().ok_or(Malformed)?.into(),
            misled: match from.misled() {
                Some(it) => Some(in_words_misled(it)?),
                None => None,
            },
        },
        flat::InDocumentsOpensVariant::Question => {
            phone_documents::Opens::Question(from.question().ok_or(Malformed)?.into())
        }
        flat::InDocumentsOpensVariant::Document => phone_documents::Opens::Document {
            source: in_documents_source(from.source().ok_or(Malformed)?)?,
            line: match from.line() {
                Some(it) => Some(it),
                None => None,
            },
            size: match from.size() {
                Some(it) => Some(it),
                None => None,
            },
            name: match from.name() {
                Some(it) => Some(it.into()),
                None => None,
            },
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_documents_source(
    from: flat::InDocumentsSource<'_>,
) -> Result<phone_documents::Source, Malformed> {
    Ok(match from.variant() {
        flat::InDocumentsSourceVariant::File => phone_documents::Source::File {
            computer: from.computer().ok_or(Malformed)?.into(),
            path: from.path().ok_or(Malformed)?.into(),
        },
        flat::InDocumentsSourceVariant::Artifact => phone_documents::Source::Artifact {
            computer: from.computer().ok_or(Malformed)?.into(),
            id: from.id().ok_or(Malformed)?.into(),
        },
        flat::InDocumentsSourceVariant::Attachment => phone_documents::Source::Attachment {
            computer: from.computer().ok_or(Malformed)?.into(),
            question: from.question().ok_or(Malformed)?.into(),
            index: from.index(),
        },
        flat::InDocumentsSourceVariant::Media => phone_documents::Source::Media {
            chat: in_documents_chat(from.chat().ok_or(Malformed)?)?,
            sha256: from.sha256().ok_or(Malformed)?.into(),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_question_attachment(
    from: flat::InQuestionAttachment<'_>,
) -> Result<phone_question::Attachment, Malformed> {
    Ok(phone_question::Attachment {
        title: match from.title() {
            Some(it) => Some(it.into()),
            None => None,
        },
        kind: in_question_attachment_kind(from.kind())?,
        mime: match from.mime() {
            Some(it) => Some(it.into()),
            None => None,
        },
        bytes: match from.bytes() {
            Some(it) => Some(it),
            None => None,
        },
        pixels: match from.pixels() {
            Some(it) => Some(pair_of_u32_and_u32(it)?),
            None => None,
        },
        opens: match from.opens() {
            Some(it) => Some(in_question_opens(it)?),
            None => None,
        },
        review_news: match from.review_news() {
            Some(it) => Some(in_question_attachment_news(it)?),
            None => None,
        },
    })
}

pub(crate) fn in_question_attachment_kind(
    from: flat::InQuestionAttachmentKind<'_>,
) -> Result<phone_question::AttachmentKind, Malformed> {
    Ok(match from.variant() {
        flat::InQuestionAttachmentKindVariant::File => phone_question::AttachmentKind::File,
        flat::InQuestionAttachmentKindVariant::Artifact => phone_question::AttachmentKind::Artifact,
        flat::InQuestionAttachmentKindVariant::Link => phone_question::AttachmentKind::Link,
        flat::InQuestionAttachmentKindVariant::Other => {
            phone_question::AttachmentKind::Other(from.word().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_question_opens(
    from: flat::InQuestionOpens<'_>,
) -> Result<phone_question::Opens, Malformed> {
    Ok(match from.variant() {
        flat::InQuestionOpensVariant::Artifact => {
            phone_question::Opens::Artifact(from.text().ok_or(Malformed)?.into())
        }
        flat::InQuestionOpensVariant::Inline => phone_question::Opens::Inline(from.number()),
        flat::InQuestionOpensVariant::Web => {
            phone_question::Opens::Web(from.text().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_question_attachment_news(
    from: flat::InQuestionAttachmentNews<'_>,
) -> Result<phone_question::AttachmentNews, Malformed> {
    Ok(phone_question::AttachmentNews {
        sentence: in_sentences_sentence(from.sentence())?,
        opens: from.opens().into(),
    })
}

pub(crate) fn in_question_again_action(
    from: flat::InQuestionAgainAction,
) -> Result<phone_question::AgainAction, Malformed> {
    Ok(match from {
        flat::InQuestionAgainAction::Open => phone_question::AgainAction::Open,
        flat::InQuestionAgainAction::Park => phone_question::AgainAction::Park,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_approval_no_check(
    from: flat::InApprovalNoCheck,
) -> Result<phone_approval::NoCheck, Malformed> {
    Ok(match from {
        flat::InApprovalNoCheck::NoScreenLock => phone_approval::NoCheck::NoScreenLock,
        flat::InApprovalNoCheck::NoFinger => phone_approval::NoCheck::NoFinger,
        flat::InApprovalNoCheck::NoSensor => phone_approval::NoCheck::NoSensor,
        flat::InApprovalNoCheck::KeyGone => phone_approval::NoCheck::KeyGone,
        flat::InApprovalNoCheck::Other => phone_approval::NoCheck::Other,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_documents_piece(
    from: flat::InDocumentsPiece<'_>,
) -> Result<phone_documents::Piece, Malformed> {
    Ok(phone_documents::Piece {
        block: from.block(),
        text: from.text(),
    })
}

pub(crate) fn version_shows(
    from: flat::VersionShows,
) -> Result<phone_core::VersionShows, Malformed> {
    Ok(match from {
        flat::VersionShows::AsItWas => phone_core::VersionShows::AsItWas,
        flat::VersionShows::Changes => phone_core::VersionShows::Changes,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_devices_card_id(
    from: flat::InDevicesCardId<'_>,
) -> Result<phone_devices::CardId, Malformed> {
    Ok(phone_devices::CardId {
        kind: in_devices_kind(from.kind())?,
        id: from.id().into(),
    })
}

pub(crate) fn in_devices_kind(from: flat::InDevicesKind) -> Result<phone_devices::Kind, Malformed> {
    Ok(match from {
        flat::InDevicesKind::Deletion => phone_devices::Kind::Deletion,
        flat::InDevicesKind::Removal => phone_devices::Kind::Removal,
        flat::InDevicesKind::Link => phone_devices::Kind::Link,
        flat::InDevicesKind::Device => phone_devices::Kind::Device,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_chat_file_opens(
    from: flat::InChatFileOpens<'_>,
) -> Result<phone_chat::FileOpens, Malformed> {
    Ok(phone_chat::FileOpens {
        by: in_chat_file_key(from.by())?,
        name: match from.name() {
            Some(it) => Some(it.into()),
            None => None,
        },
        mime: match from.mime() {
            Some(it) => Some(it.into()),
            None => None,
        },
    })
}

pub(crate) fn in_chat_file_key(
    from: flat::InChatFileKey<'_>,
) -> Result<phone_chat::FileKey, Malformed> {
    Ok(match from.variant() {
        flat::InChatFileKeyVariant::Checksum => {
            phone_chat::FileKey::Checksum(from.text().ok_or(Malformed)?.into())
        }
        flat::InChatFileKeyVariant::Artifact => phone_chat::FileKey::Artifact {
            id: from.id().ok_or(Malformed)?.into(),
            message: match from.message() {
                Some(it) => Some(it.into()),
                None => None,
            },
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_display_opens(
    from: flat::InDisplayOpens<'_>,
) -> Result<phone_display::Opens, Malformed> {
    Ok(match from.variant() {
        flat::InDisplayOpensVariant::Question => {
            phone_display::Opens::Question(from.id().ok_or(Malformed)?.into())
        }
        flat::InDisplayOpensVariant::Artifact => {
            phone_display::Opens::Artifact(from.id().ok_or(Malformed)?.into())
        }
        flat::InDisplayOpensVariant::Work => {
            phone_display::Opens::Work(from.id().ok_or(Malformed)?.into())
        }
        flat::InDisplayOpensVariant::Fonso => {
            phone_display::Opens::Fonso(from.id().ok_or(Malformed)?.into())
        }
        flat::InDisplayOpensVariant::Shell => {
            phone_display::Opens::Shell(from.id().ok_or(Malformed)?.into())
        }
        flat::InDisplayOpensVariant::File => phone_display::Opens::File {
            file: in_display_call_file(from.file().ok_or(Malformed)?)?,
            spot: match from.spot() {
                Some(it) => Some(in_display_spot(it)?),
                None => None,
            },
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_display_call_file(
    from: flat::InDisplayCallFile<'_>,
) -> Result<phone_display::CallFile, Malformed> {
    Ok(phone_display::CallFile {
        path: from.path().into(),
        computer: from.computer().into(),
        name: from.name().into(),
        folder: from.folder().into(),
    })
}

pub(crate) fn in_display_spot(
    from: flat::InDisplaySpot<'_>,
) -> Result<phone_display::Spot, Malformed> {
    Ok(phone_display::Spot {
        line: from.line(),
        found: match from.found() {
            Some(it) => Some(it.into()),
            None => None,
        },
    })
}

pub(crate) fn in_chat_level(from: flat::InChatLevel) -> Result<phone_chat::Level, Malformed> {
    Ok(match from {
        flat::InChatLevel::Conversation => phone_chat::Level::Conversation,
        flat::InChatLevel::Activity => phone_chat::Level::Activity,
        flat::InChatLevel::Work => phone_chat::Level::Work,
        flat::InChatLevel::Everything => phone_chat::Level::Everything,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_documents_opening(
    from: flat::InDocumentsOpening<'_>,
) -> Result<phone_documents::Opening, Malformed> {
    Ok(phone_documents::Opening {
        source: in_documents_source(from.source())?,
        name: match from.name() {
            Some(it) => Some(it.into()),
            None => None,
        },
        mime: match from.mime() {
            Some(it) => Some(it.into()),
            None => None,
        },
        line: match from.line() {
            Some(it) => Some(it),
            None => None,
        },
        within: in_documents_within(from.within())?,
        artifact_is_page: match from.artifact_is_page() {
            Some(it) => Some(it),
            None => None,
        },
    })
}

pub(crate) fn in_documents_within(
    from: flat::InDocumentsWithin<'_>,
) -> Result<phone_documents::Within, Malformed> {
    Ok(match from.variant() {
        flat::InDocumentsWithinVariant::Chat => {
            phone_documents::Within::Chat(in_documents_chat(from.chat().ok_or(Malformed)?)?)
        }
        flat::InDocumentsWithinVariant::Question => {
            phone_documents::Within::Question(from.question().ok_or(Malformed)?.into())
        }
        flat::InDocumentsWithinVariant::Elsewhere => phone_documents::Within::Elsewhere,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_commands_command_key(
    from: flat::InCommandsCommandKey<'_>,
) -> Result<phone_commands::CommandKey, Malformed> {
    Ok(phone_commands::CommandKey {
        service: from.service().into(),
        id: from.id().into(),
    })
}

pub(crate) fn in_permissions_holder_key(
    from: flat::InPermissionsHolderKey<'_>,
) -> Result<phone_permissions::HolderKey, Malformed> {
    Ok(match from.variant() {
        flat::InPermissionsHolderKeyVariant::Fonso => {
            phone_permissions::HolderKey::Fonso(from.fonso().ok_or(Malformed)?.into())
        }
        flat::InPermissionsHolderKeyVariant::FonsoAndWorkers => {
            phone_permissions::HolderKey::FonsoAndWorkers(from.fonso().ok_or(Malformed)?.into())
        }
        flat::InPermissionsHolderKeyVariant::AnyFonso => phone_permissions::HolderKey::AnyFonso,
        flat::InPermissionsHolderKeyVariant::Project => {
            phone_permissions::HolderKey::Project(from.folder().ok_or(Malformed)?.into())
        }
        flat::InPermissionsHolderKeyVariant::Modules => phone_permissions::HolderKey::Modules,
        flat::InPermissionsHolderKeyVariant::Installed => {
            phone_permissions::HolderKey::Installed(from.text().ok_or(Malformed)?.into())
        }
        flat::InPermissionsHolderKeyVariant::Programs => phone_permissions::HolderKey::Programs,
        flat::InPermissionsHolderKeyVariant::Flows => phone_permissions::HolderKey::Flows,
        flat::InPermissionsHolderKeyVariant::Yours => phone_permissions::HolderKey::Yours,
        flat::InPermissionsHolderKeyVariant::Others => phone_permissions::HolderKey::Others,
        _ => return Err(Malformed),
    })
}

pub(crate) fn share_to(from: flat::ShareTo<'_>) -> Result<phone_core::ShareTo, Malformed> {
    Ok(match from.variant() {
        flat::ShareToVariant::Fonso => {
            phone_core::ShareTo::Fonso(from.fonso().ok_or(Malformed)?.into())
        }
        flat::ShareToVariant::Room => phone_core::ShareTo::Room {
            room: from.room().ok_or(Malformed)?.into(),
            on: from.on().ok_or(Malformed)?.into(),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn writing_field(
    from: flat::WritingField<'_>,
) -> Result<phone_core::WritingField, Malformed> {
    Ok(match from.variant() {
        flat::WritingFieldVariant::Message => {
            phone_core::WritingField::Message(field(from.field().ok_or(Malformed)?)?)
        }
        flat::WritingFieldVariant::Question => phone_core::WritingField::Question(
            from.question().ok_or(Malformed)?.into(),
            in_question_field(from.question_field().ok_or(Malformed)?)?,
        ),
        flat::WritingFieldVariant::Note => phone_core::WritingField::Note(
            in_notes_document(from.document().ok_or(Malformed)?)?,
            in_notes_field(from.note_field().ok_or(Malformed)?)?,
        ),
        flat::WritingFieldVariant::Feature => phone_core::WritingField::Feature {
            feature: from.feature().ok_or(Malformed)?.into(),
            form: from.form().ok_or(Malformed)?.into(),
            name: from.name().ok_or(Malformed)?.into(),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_question_field(
    from: flat::InQuestionField<'_>,
) -> Result<phone_question::Field, Malformed> {
    Ok(match from.variant() {
        flat::InQuestionFieldVariant::Words => phone_question::Field::Words,
        flat::InQuestionFieldVariant::Question => {
            phone_question::Field::Question(from.question().ok_or(Malformed)?.into())
        }
        flat::InQuestionFieldVariant::Own => {
            phone_question::Field::Own(from.question().ok_or(Malformed)?.into())
        }
        flat::InQuestionFieldVariant::Reply => phone_question::Field::Reply,
        flat::InQuestionFieldVariant::Back => phone_question::Field::Back,
        flat::InQuestionFieldVariant::Note => phone_question::Field::Note,
        flat::InQuestionFieldVariant::AgainNote => phone_question::Field::AgainNote,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_notes_field(
    from: flat::InNotesField<'_>,
) -> Result<phone_notes::Field, Malformed> {
    Ok(match from.variant() {
        flat::InNotesFieldVariant::Words => {
            phone_notes::Field::Words(from.note().ok_or(Malformed)?.into())
        }
        flat::InNotesFieldVariant::Wording => {
            phone_notes::Field::Wording(from.note().ok_or(Malformed)?.into())
        }
        flat::InNotesFieldVariant::Answer => {
            phone_notes::Field::Answer(from.draft().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn call_number(from: flat::CallNumber<'_>) -> Result<phone_core::CallNumber, Malformed> {
    Ok(phone_core::CallNumber {
        high: from.high(),
        low: from.low(),
    })
}

pub(crate) fn in_call_camera_trouble(
    from: flat::InCallCameraTrouble,
) -> Result<phone_call::CameraTrouble, Malformed> {
    Ok(match from {
        flat::InCallCameraTrouble::Denied => phone_call::CameraTrouble::Denied,
        flat::InCallCameraTrouble::Failed => phone_call::CameraTrouble::Failed,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_call_side(from: flat::InCallSide) -> Result<phone_call::Side, Malformed> {
    Ok(match from {
        flat::InCallSide::Person => phone_call::Side::Person,
        flat::InCallSide::Fonso => phone_call::Side::Fonso,
        _ => return Err(Malformed),
    })
}

pub(crate) fn storage_row(from: flat::StorageRow) -> Result<phone_core::StorageRow, Malformed> {
    Ok(match from {
        flat::StorageRow::Chats => phone_core::StorageRow::Chats,
        flat::StorageRow::Files => phone_core::StorageRow::Files,
        flat::StorageRow::RoomsAndBoards => phone_core::StorageRow::RoomsAndBoards,
        flat::StorageRow::Creatures => phone_core::StorageRow::Creatures,
        flat::StorageRow::WaitingToSend => phone_core::StorageRow::WaitingToSend,
        flat::StorageRow::Record => phone_core::StorageRow::Record,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_programs_button(
    from: flat::InProgramsButton,
) -> Result<phone_programs::Button, Malformed> {
    Ok(match from {
        flat::InProgramsButton::NotNow => phone_programs::Button::NotNow,
        flat::InProgramsButton::Install => phone_programs::Button::Install,
        flat::InProgramsButton::SetUp => phone_programs::Button::SetUp,
        flat::InProgramsButton::TryAgain => phone_programs::Button::TryAgain,
        flat::InProgramsButton::Close => phone_programs::Button::Close,
        flat::InProgramsButton::Done => phone_programs::Button::Done,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_budgets_short_list(
    from: flat::InBudgetsShortList,
) -> Result<phone_budgets::ShortList, Malformed> {
    Ok(match from {
        flat::InBudgetsShortList::Fonsos => phone_budgets::ShortList::Fonsos,
        flat::InBudgetsShortList::Projects => phone_budgets::ShortList::Projects,
        flat::InBudgetsShortList::SignIns => phone_budgets::ShortList::SignIns,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_sign_ins_at(
    from: flat::InFeaturesSignInsAt<'_>,
) -> Result<phone_all::SignInsAt, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesSignInsAtVariant::List => phone_all::SignInsAt::List,
        flat::InFeaturesSignInsAtVariant::Computers => {
            phone_all::SignInsAt::Computers(in_signins_place(from.place().ok_or(Malformed)?)?)
        }
        flat::InFeaturesSignInsAtVariant::One => {
            phone_all::SignInsAt::One(in_signins_place(from.place().ok_or(Malformed)?)?)
        }
        flat::InFeaturesSignInsAtVariant::Access => phone_all::SignInsAt::Access(
            in_signins_place(from.place().ok_or(Malformed)?)?,
            from.grant().ok_or(Malformed)?.into(),
        ),
        flat::InFeaturesSignInsAtVariant::Credential => phone_all::SignInsAt::Credential {
            computer: from.computer().ok_or(Malformed)?.into(),
            id: from.id().ok_or(Malformed)?.into(),
        },
        flat::InFeaturesSignInsAtVariant::Provider => phone_all::SignInsAt::Provider {
            provider: from.provider().ok_or(Malformed)?.into(),
            computer: match from.provider_computer() {
                Some(it) => Some(it.into()),
                None => None,
            },
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_signins_place(
    from: flat::InSigninsPlace<'_>,
) -> Result<phone_signins::Place, Malformed> {
    Ok(phone_signins::Place {
        computer: from.computer().into(),
        id: from.id().into(),
        nth: u16::try_from(from.nth()).map_err(|_| Malformed)?,
    })
}

pub(crate) fn in_signins_seen(
    from: flat::InSigninsSeen<'_>,
) -> Result<phone_signins::Seen, Malformed> {
    Ok(phone_signins::Seen {
        place: in_signins_place(from.place())?,
        revision: from.revision(),
    })
}

pub(crate) fn in_signins_action(
    from: flat::InSigninsAction<'_>,
) -> Result<phone_signins::Action, Malformed> {
    Ok(match from.variant() {
        flat::InSigninsActionVariant::ClearCondition => phone_signins::Action::ClearCondition {
            confirmed: from.confirmed(),
        },
        flat::InSigninsActionVariant::TurnBackOn => phone_signins::Action::TurnBackOn,
        flat::InSigninsActionVariant::SignOut => phone_signins::Action::SignOut,
        flat::InSigninsActionVariant::KeepOnlyHere => phone_signins::Action::KeepOnlyHere,
        flat::InSigninsActionVariant::ShareAgain => phone_signins::Action::ShareAgain,
        flat::InSigninsActionVariant::Delete => phone_signins::Action::Delete,
        flat::InSigninsActionVariant::RemoveAccess => {
            phone_signins::Action::RemoveAccess(from.text().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_signins_cost(from: flat::InSigninsCost) -> Result<phone_signins::Cost, Malformed> {
    Ok(match from {
        flat::InSigninsCost::Default => phone_signins::Cost::Default,
        flat::InSigninsCost::PayPerUse => phone_signins::Cost::PayPerUse,
        flat::InSigninsCost::CoveredByPlan => phone_signins::Cost::CoveredByPlan,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_connections_connection_key(
    from: flat::InConnectionsConnectionKey<'_>,
) -> Result<phone_connections::ConnectionKey, Malformed> {
    Ok(phone_connections::ConnectionKey {
        computer: from.computer().into(),
        id: from.id().into(),
    })
}

pub(crate) fn in_secrets_card_key(
    from: flat::InSecretsCardKey<'_>,
) -> Result<phone_secrets::CardKey, Malformed> {
    Ok(phone_secrets::CardKey {
        name: from.name().into(),
        incarnation: from.incarnation().into(),
        vault: from.vault().into(),
    })
}

pub(crate) fn in_secrets_secret_kind(
    from: flat::InSecretsSecretKind,
) -> Result<phone_secrets::SecretKind, Malformed> {
    Ok(match from {
        flat::InSecretsSecretKind::Key => phone_secrets::SecretKind::Key,
        flat::InSecretsSecretKind::Login => phone_secrets::SecretKind::Login,
        flat::InSecretsSecretKind::Sudo => phone_secrets::SecretKind::Sudo,
        flat::InSecretsSecretKind::Other => phone_secrets::SecretKind::Other,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_secrets_row_key(
    from: flat::InSecretsRowKey<'_>,
) -> Result<phone_secrets::RowKey, Malformed> {
    Ok(phone_secrets::RowKey {
        id: from.id().into(),
        digest: match from.digest() {
            Some(it) => Some(it.into()),
            None => None,
        },
        on: from.on().into(),
        vault: from.vault().into(),
    })
}

pub(crate) fn in_secrets_elsewhere_key(
    from: flat::InSecretsElsewhereKey<'_>,
) -> Result<phone_secrets::ElsewhereKey, Malformed> {
    Ok(phone_secrets::ElsewhereKey {
        vault: from.vault().into(),
        computer: from.computer().into(),
        name: from.name().into(),
        items: match from.items() {
            Some(it) => it
                .iter()
                .map(|it| Ok(in_signed_synced_version(it)?))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
    })
}

pub(crate) fn in_signed_synced_version(
    from: flat::InSignedSyncedVersion<'_>,
) -> Result<phone_signed::SyncedVersion, Malformed> {
    Ok(phone_signed::SyncedVersion {
        item_id: from.item_id().into(),
        version: from.version(),
    })
}

pub(crate) fn in_secrets_report_key(
    from: flat::InSecretsReportKey<'_>,
) -> Result<phone_secrets::ReportKey, Malformed> {
    Ok(phone_secrets::ReportKey {
        vault: from.vault().into(),
        reading: from.reading(),
        computer: from.computer().into(),
        id: from.id().into(),
        digest: from.digest().into(),
    })
}

pub(crate) fn in_secrets_place_kind(
    from: flat::InSecretsPlaceKind,
) -> Result<phone_secrets::PlaceKind, Malformed> {
    Ok(match from {
        flat::InSecretsPlaceKind::Bearer => phone_secrets::PlaceKind::Bearer,
        flat::InSecretsPlaceKind::SignIn => phone_secrets::PlaceKind::SignIn,
        flat::InSecretsPlaceKind::Header => phone_secrets::PlaceKind::Header,
        flat::InSecretsPlaceKind::Query => phone_secrets::PlaceKind::Query,
        flat::InSecretsPlaceKind::Json => phone_secrets::PlaceKind::Json,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_secrets_field(
    from: flat::InSecretsField<'_>,
) -> Result<phone_secrets::Field, Malformed> {
    Ok(match from.variant() {
        flat::InSecretsFieldVariant::Key => phone_secrets::Field::Key,
        flat::InSecretsFieldVariant::User => phone_secrets::Field::User,
        flat::InSecretsFieldVariant::Password => phone_secrets::Field::Password,
        flat::InSecretsFieldVariant::Link => phone_secrets::Field::Link,
        flat::InSecretsFieldVariant::Sudo => phone_secrets::Field::Sudo,
        flat::InSecretsFieldVariant::Part => {
            phone_secrets::Field::Part(in_secrets_field_name(from.field_name().ok_or(Malformed)?)?)
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_secrets_field_name(
    from: flat::InSecretsFieldName<'_>,
) -> Result<phone_secrets::FieldName, Malformed> {
    Ok(phone_secrets::FieldName {
        name: from.name().into(),
        most: usize::try_from(from.most()).map_err(|_| Malformed)?,
    })
}

pub(crate) fn in_secrets_seen_edit(
    from: flat::InSecretsSeenEdit<'_>,
) -> Result<phone_secrets::SeenEdit, Malformed> {
    Ok(phone_secrets::SeenEdit {
        sheet: phone_secrets::SheetId(from.sheet()),
        state: from.state(),
    })
}

pub(crate) fn in_shells_choice(
    from: flat::InShellsChoice,
) -> Result<phone_shells::Choice, Malformed> {
    Ok(match from {
        flat::InShellsChoice::Own => phone_shells::Choice::Own,
        flat::InShellsChoice::WithWorkers => phone_shells::Choice::WithWorkers,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_part(
    from: flat::InFeaturesPart<'_>,
) -> Result<phone_all::shells::Part, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesPartVariant::End => phone_all::shells::Part::End,
        flat::InFeaturesPartVariant::From => phone_all::shells::Part::From(from.number()),
        flat::InFeaturesPartVariant::Before => phone_all::shells::Part::Before(from.number()),
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_history_whose(
    from: flat::InHistoryWhose,
) -> Result<phone_history::Whose, Malformed> {
    Ok(match from {
        flat::InHistoryWhose::You => phone_history::Whose::You,
        flat::InHistoryWhose::YourFonsos => phone_history::Whose::YourFonsos,
        flat::InHistoryWhose::Everybody => phone_history::Whose::Everybody,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_profile_technical(
    from: flat::InProfileTechnical,
) -> Result<phone_profile::Technical, Malformed> {
    Ok(match from {
        flat::InProfileTechnical::Everyday => phone_profile::Technical::Everyday,
        flat::InProfileTechnical::ComputerSavvy => phone_profile::Technical::ComputerSavvy,
        flat::InProfileTechnical::Hacker => phone_profile::Technical::Hacker,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_profile_reply_length(
    from: flat::InProfileReplyLength,
) -> Result<phone_profile::ReplyLength, Malformed> {
    Ok(match from {
        flat::InProfileReplyLength::Concise => phone_profile::ReplyLength::Concise,
        flat::InProfileReplyLength::Balanced => phone_profile::ReplyLength::Balanced,
        flat::InProfileReplyLength::Detailed => phone_profile::ReplyLength::Detailed,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_profile_scope(
    from: flat::InProfileScope<'_>,
) -> Result<phone_profile::Scope, Malformed> {
    Ok(phone_profile::Scope {
        kind: in_profile_scope_kind(from.kind())?,
        id: from.id().into(),
    })
}

pub(crate) fn in_profile_scope_kind(
    from: flat::InProfileScopeKind,
) -> Result<phone_profile::ScopeKind, Malformed> {
    Ok(match from {
        flat::InProfileScopeKind::Workspace => phone_profile::ScopeKind::Workspace,
        flat::InProfileScopeKind::Project => phone_profile::ScopeKind::Project,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_reach_at(
    from: flat::InFeaturesReachAt<'_>,
) -> Result<phone_all::ReachAt, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesReachAtVariant::Services => phone_all::ReachAt::Services,
        flat::InFeaturesReachAtVariant::Service => {
            phone_all::ReachAt::Service(from.service().ok_or(Malformed)?.into())
        }
        flat::InFeaturesReachAtVariant::Group => phone_all::ReachAt::Group(
            from.service().ok_or(Malformed)?.into(),
            from.group().ok_or(Malformed)?.into(),
        ),
        _ => return Err(Malformed),
    })
}

pub(crate) fn persona_info(
    from: flat::PersonaInfo<'_>,
) -> Result<phone_wire::PersonaInfo, Malformed> {
    Ok(phone_wire::PersonaInfo {
        title: match from.title() {
            Some(it) => Some(it.into()),
            None => None,
        },
        source: match from.source() {
            Some(it) => Some(persona_source(it)?),
            None => None,
        },
    })
}

pub(crate) fn persona_source(
    from: flat::PersonaSource<'_>,
) -> Result<phone_wire::PersonaSource, Malformed> {
    Ok(match from.variant() {
        flat::PersonaSourceVariant::BuiltIn => phone_wire::PersonaSource::BuiltIn,
        flat::PersonaSourceVariant::Package => phone_wire::PersonaSource::Package {
            name: from.name().ok_or(Malformed)?.into(),
            version: match from.version() {
                Some(it) => Some(it.into()),
                None => None,
            },
        },
        flat::PersonaSourceVariant::Workspace => phone_wire::PersonaSource::Workspace,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_hiring_persona_preview(
    from: flat::InHiringPersonaPreview<'_>,
) -> Result<phone_hiring::PersonaPreview, Malformed> {
    Ok(phone_hiring::PersonaPreview {
        selector: from.selector().into(),
        info: match from.info() {
            Some(it) => Some(persona_info(it)?),
            None => None,
        },
    })
}

pub(crate) fn in_features_picker(
    from: flat::InFeaturesPicker,
) -> Result<phone_all::Picker, Malformed> {
    Ok(match from {
        flat::InFeaturesPicker::Project => phone_all::Picker::Project,
        flat::InFeaturesPicker::Workspace => phone_all::Picker::Workspace,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_place_to_make(
    from: flat::InFeaturesPlaceToMake<'_>,
) -> Result<phone_all::PlaceToMake, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesPlaceToMakeVariant::LikeTheFonso => phone_all::PlaceToMake::LikeTheFonso,
        flat::InFeaturesPlaceToMakeVariant::Project => {
            phone_all::PlaceToMake::Project(from.name().ok_or(Malformed)?.into())
        }
        flat::InFeaturesPlaceToMakeVariant::Workspace => {
            phone_all::PlaceToMake::Workspace(from.name().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_setup_place(from: flat::InSetupPlace) -> Result<phone_setup::Place, Malformed> {
    Ok(match from {
        flat::InSetupPlace::Team => phone_setup::Place::Team,
        flat::InSetupPlace::Setup => phone_setup::Place::Setup,
        flat::InSetupPlace::Context => phone_setup::Place::Context,
        flat::InSetupPlace::Chat => phone_setup::Place::Chat,
        flat::InSetupPlace::Panel => phone_setup::Place::Panel,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_setup_model(
    from: flat::InSetupModel<'_>,
) -> Result<phone_setup::Model, Malformed> {
    Ok(phone_setup::Model {
        provider: from.provider().into(),
        model: from.model().into(),
        variant: match from.variant_it() {
            Some(it) => Some(it.into()),
            None => None,
        },
        service_tier: match from.service_tier() {
            Some(it) => Some(it.into()),
            None => None,
        },
    })
}

pub(crate) fn in_setup_quiet_kind(
    from: flat::InSetupQuietKind,
) -> Result<phone_setup::QuietKind, Malformed> {
    Ok(match from {
        flat::InSetupQuietKind::DoNotDisturb => phone_setup::QuietKind::DoNotDisturb,
        flat::InSetupQuietKind::Sleep => phone_setup::QuietKind::Sleep,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_setup_until(from: flat::InSetupUntil) -> Result<phone_setup::Until, Malformed> {
    Ok(match from {
        flat::InSetupUntil::OneHour => phone_setup::Until::OneHour,
        flat::InSetupUntil::Morning => phone_setup::Until::Morning,
        flat::InSetupUntil::IEndIt => phone_setup::Until::IEndIt,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_setup_apply_button(
    from: flat::InSetupApplyButton,
) -> Result<phone_setup::ApplyButton, Malformed> {
    Ok(match from {
        flat::InSetupApplyButton::AtReduction => phone_setup::ApplyButton::AtReduction,
        flat::InSetupApplyButton::Now => phone_setup::ApplyButton::Now,
        flat::InSetupApplyButton::WithNextMessage => phone_setup::ApplyButton::WithNextMessage,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_automations_view(
    from: flat::InAutomationsView<'_>,
) -> Result<phone_automations::View, Malformed> {
    Ok(match from.variant() {
        flat::InAutomationsViewVariant::All => phone_automations::View::All {
            search: from.search().ok_or(Malformed)?.into(),
            filter: in_automations_filter(from.filter().ok_or(Malformed)?)?,
        },
        flat::InAutomationsViewVariant::Kind => phone_automations::View::Kind {
            id: from.id().ok_or(Malformed)?.into(),
            filter: in_automations_filter(from.filter().ok_or(Malformed)?)?,
        },
        flat::InAutomationsViewVariant::Paused => phone_automations::View::Paused {
            filter: in_automations_filter(from.filter().ok_or(Malformed)?)?,
        },
        flat::InAutomationsViewVariant::Templates => phone_automations::View::Templates {
            search: from.search().ok_or(Malformed)?.into(),
        },
        flat::InAutomationsViewVariant::Template => {
            phone_automations::View::Template(from.text().ok_or(Malformed)?.into())
        }
        flat::InAutomationsViewVariant::Removed => phone_automations::View::Removed,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_automations_filter(
    from: flat::InAutomationsFilter<'_>,
) -> Result<phone_automations::Filter, Malformed> {
    Ok(phone_automations::Filter {
        fonsos: match from.fonsos() {
            Some(it) => it
                .iter()
                .map(|it| Ok(it.into()))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
        workspaces: match from.workspaces() {
            Some(it) => it
                .iter()
                .map(|it| Ok(it.into()))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
    })
}

pub(crate) fn in_automations_automation_key(
    from: flat::InAutomationsAutomationKey<'_>,
) -> Result<phone_automations::AutomationKey, Malformed> {
    Ok(phone_automations::AutomationKey {
        computer: from.computer().into(),
        id: from.id().into(),
    })
}

pub(crate) fn in_automations_action(
    from: flat::InAutomationsAction,
) -> Result<phone_automations::Action, Malformed> {
    Ok(match from {
        flat::InAutomationsAction::Pause => phone_automations::Action::Pause,
        flat::InAutomationsAction::Resume => phone_automations::Action::Resume,
        flat::InAutomationsAction::Uninstall => phone_automations::Action::Uninstall,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_review_action(
    from: flat::InFeaturesReviewAction,
) -> Result<phone_all::ReviewAction, Malformed> {
    Ok(match from {
        flat::InFeaturesReviewAction::Refresh => phone_all::ReviewAction::Refresh,
        flat::InFeaturesReviewAction::Check => phone_all::ReviewAction::Check,
        flat::InFeaturesReviewAction::CanGoOn => phone_all::ReviewAction::CanGoOn,
        flat::InFeaturesReviewAction::Reminders => phone_all::ReviewAction::Reminders,
        flat::InFeaturesReviewAction::MoreReminders => phone_all::ReviewAction::MoreReminders,
        flat::InFeaturesReviewAction::SwitchBackOn => phone_all::ReviewAction::SwitchBackOn,
        flat::InFeaturesReviewAction::KeepOff => phone_all::ReviewAction::KeepOff,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_project_kind(
    from: flat::InProjectKind<'_>,
) -> Result<phone_project::Kind, Malformed> {
    Ok(phone_project::Kind {
        id: from.id().into(),
        title: match from.title() {
            Some(it) => Some(it.into()),
            None => None,
        },
        summary: match from.summary() {
            Some(it) => Some(it.into()),
            None => None,
        },
    })
}

pub(crate) fn in_project_pack(
    from: flat::InProjectPack<'_>,
) -> Result<phone_project::Pack, Malformed> {
    Ok(phone_project::Pack {
        id: in_project_pack_id(from.id())?,
        title: match from.title() {
            Some(it) => Some(it.into()),
            None => None,
        },
        publisher: match from.publisher() {
            Some(it) => Some(it.into()),
            None => None,
        },
        mark: in_project_mark(from.mark())?,
    })
}

pub(crate) fn in_project_pack_id(
    from: flat::InProjectPackId<'_>,
) -> Result<phone_project::PackId, Malformed> {
    Ok(phone_project::PackId {
        name: from.name().into(),
        version: from.version().into(),
    })
}

pub(crate) fn in_project_mark(from: flat::InProjectMark) -> Result<phone_project::Mark, Malformed> {
    Ok(match from {
        flat::InProjectMark::Certified => phone_project::Mark::Certified,
        flat::InProjectMark::NotCertified => phone_project::Mark::NotCertified,
        flat::InProjectMark::NotKnown => phone_project::Mark::NotKnown,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_project_subject(
    from: flat::InProjectSubject<'_>,
) -> Result<phone_project::Subject, Malformed> {
    Ok(match from.variant() {
        flat::InProjectSubjectVariant::Kind => phone_project::Subject::Kind(match from.kind() {
            Some(it) => Some(in_project_kind(it)?),
            None => None,
        }),
        flat::InProjectSubjectVariant::Pack => {
            phone_project::Subject::Pack(in_project_pack(from.pack().ok_or(Malformed)?)?)
        }
        flat::InProjectSubjectVariant::DefaultPack => phone_project::Subject::DefaultPack,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_makeup_tab(from: flat::InMakeupTab) -> Result<phone_makeup::Tab, Malformed> {
    Ok(match from {
        flat::InMakeupTab::Tools => phone_makeup::Tab::Tools,
        flat::InMakeupTab::Flows => phone_makeup::Tab::Flows,
        flat::InMakeupTab::Skills => phone_makeup::Tab::Skills,
        flat::InMakeupTab::Workers => phone_makeup::Tab::Workers,
        flat::InMakeupTab::Plugins => phone_makeup::Tab::Plugins,
        flat::InMakeupTab::Abilities => phone_makeup::Tab::Abilities,
        flat::InMakeupTab::Memory => phone_makeup::Tab::Memory,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_makeup_way(from: flat::InMakeupWay) -> Result<phone_makeup::Way, Malformed> {
    Ok(match from {
        flat::InMakeupWay::Direct => phone_makeup::Way::Direct,
        flat::InMakeupWay::Pinned => phone_makeup::Way::Pinned,
        flat::InMakeupWay::Search => phone_makeup::Way::Search,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_makeup_use(from: flat::InMakeupUse) -> Result<phone_makeup::Use, Malformed> {
    Ok(match from {
        flat::InMakeupUse::Off => phone_makeup::Use::Off,
        flat::InMakeupUse::Search => phone_makeup::Use::Search,
        flat::InMakeupUse::Pinned => phone_makeup::Use::Pinned,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_makeup_preview_tab(
    from: flat::InMakeupPreviewTab,
) -> Result<phone_makeup::PreviewTab, Malformed> {
    Ok(match from {
        flat::InMakeupPreviewTab::Tools => phone_makeup::PreviewTab::Tools,
        flat::InMakeupPreviewTab::Flows => phone_makeup::PreviewTab::Flows,
        flat::InMakeupPreviewTab::Skills => phone_makeup::PreviewTab::Skills,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_notices_notice_key(
    from: flat::InNoticesNoticeKey<'_>,
) -> Result<phone_notices::NoticeKey, Malformed> {
    Ok(phone_notices::NoticeKey {
        computer: from.computer().into(),
        id: from.id(),
    })
}

pub(crate) fn in_notices_read_up_to(
    from: flat::InNoticesReadUpTo<'_>,
) -> Result<phone_notices::ReadUpTo, Malformed> {
    Ok(phone_notices::ReadUpTo {
        computer: from.computer().into(),
        through: from.through(),
    })
}

pub(crate) fn in_notices_mute_key(
    from: flat::InNoticesMuteKey<'_>,
) -> Result<phone_notices::MuteKey, Malformed> {
    Ok(phone_notices::MuteKey {
        computer: from.computer().into(),
        id: from.id(),
    })
}

pub(crate) fn in_quotas_account_key(
    from: flat::InQuotasAccountKey<'_>,
) -> Result<phone_quotas::AccountKey, Malformed> {
    Ok(match from.variant() {
        flat::InQuotasAccountKeyVariant::Shared => phone_quotas::AccountKey::Shared {
            provider: from.provider().ok_or(Malformed)?.into(),
            account: from.account().ok_or(Malformed)?.into(),
            person: match from.person() {
                Some(it) => Some(it.into()),
                None => None,
            },
        },
        flat::InQuotasAccountKeyVariant::SameKey => phone_quotas::AccountKey::SameKey {
            provider: from.provider().ok_or(Malformed)?.into(),
            key: from.key().ok_or(Malformed)?.into(),
        },
        flat::InQuotasAccountKeyVariant::Own => phone_quotas::AccountKey::Own {
            computer: from.computer().ok_or(Malformed)?.into(),
            provider: from.provider().ok_or(Malformed)?.into(),
            account: match from.own_account() {
                Some(it) => Some(it.into()),
                None => None,
            },
            person: match from.person() {
                Some(it) => Some(it.into()),
                None => None,
            },
            sign_in: match from.sign_in() {
                Some(it) => Some(it.into()),
                None => None,
            },
            number: from.number(),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_quotas_reset_kind(
    from: flat::InQuotasResetKind<'_>,
) -> Result<phone_quotas::ResetKind, Malformed> {
    Ok(match from.variant() {
        flat::InQuotasResetKindVariant::Session => phone_quotas::ResetKind::Session,
        flat::InQuotasResetKindVariant::Weekly => phone_quotas::ResetKind::Weekly,
        flat::InQuotasResetKindVariant::Full => phone_quotas::ResetKind::Full,
        flat::InQuotasResetKindVariant::ModelWeekly => phone_quotas::ResetKind::ModelWeekly,
        flat::InQuotasResetKindVariant::Other => {
            phone_quotas::ResetKind::Other(from.word().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_panel_speed(
    from: flat::InPanelSpeed<'_>,
) -> Result<phone_panel::Speed, Malformed> {
    Ok(match from.variant() {
        flat::InPanelSpeedVariant::Standard => phone_panel::Speed::Standard,
        flat::InPanelSpeedVariant::Fast => phone_panel::Speed::Fast,
        flat::InPanelSpeedVariant::Ultrafast => phone_panel::Speed::Ultrafast,
        flat::InPanelSpeedVariant::Other => phone_panel::Speed::Other {
            word: from.word().ok_or(Malformed)?.into(),
            name: from.name().ok_or(Malformed)?.into(),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_catalog_package_id(
    from: flat::InCatalogPackageId<'_>,
) -> Result<phone_catalog::PackageId, Malformed> {
    Ok(phone_catalog::PackageId {
        kind: from.kind().into(),
        name: from.name().into(),
    })
}

pub(crate) fn in_install_asked(
    from: flat::InInstallAsked<'_>,
) -> Result<phone_install::Asked, Malformed> {
    Ok(phone_install::Asked {
        computer: from.computer().into(),
        what: in_install_what(from.what())?,
        kind: in_install_package_kind(from.kind())?,
        name: from.name().into(),
        version: from.version().into(),
        content: match from.content() {
            Some(it) => Some(it.into()),
            None => None,
        },
        title: match from.title() {
            Some(it) => Some(it.into()),
            None => None,
        },
    })
}

pub(crate) fn in_install_what(
    from: flat::InInstallWhat<'_>,
) -> Result<phone_install::What, Malformed> {
    Ok(match from.variant() {
        flat::InInstallWhatVariant::Add => phone_install::What::Add,
        flat::InInstallWhatVariant::Update => phone_install::What::Update {
            from: match from.from() {
                Some(it) => Some(it.into()),
                None => None,
            },
        },
        flat::InInstallWhatVariant::ApproveHere => phone_install::What::ApproveHere,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_install_package_kind(
    from: flat::InInstallPackageKind<'_>,
) -> Result<phone_install::PackageKind, Malformed> {
    Ok(match from.variant() {
        flat::InInstallPackageKindVariant::Skill => phone_install::PackageKind::Skill,
        flat::InInstallPackageKindVariant::Persona => phone_install::PackageKind::Persona,
        flat::InInstallPackageKindVariant::Ability => phone_install::PackageKind::Ability,
        flat::InInstallPackageKindVariant::Flow => phone_install::PackageKind::Flow,
        flat::InInstallPackageKindVariant::Plugin => phone_install::PackageKind::Plugin,
        flat::InInstallPackageKindVariant::MemoryPack => phone_install::PackageKind::MemoryPack,
        flat::InInstallPackageKindVariant::Other => {
            phone_install::PackageKind::Other(from.word().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_connections_at(
    from: flat::InFeaturesConnectionsAt<'_>,
) -> Result<phone_all::ConnectionsAt, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesConnectionsAtVariant::List => phone_all::ConnectionsAt::List,
        flat::InFeaturesConnectionsAtVariant::One => phone_all::ConnectionsAt::One(
            in_features_open_connection(from.open_connection().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesConnectionsAtVariant::Tools => phone_all::ConnectionsAt::Tools(
            in_features_open_connection(from.open_connection().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesConnectionsAtVariant::History => phone_all::ConnectionsAt::History(
            in_features_open_connection(from.open_connection().ok_or(Malformed)?)?,
        ),
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_open_connection(
    from: flat::InFeaturesOpenConnection<'_>,
) -> Result<phone_all::OpenConnection, Malformed> {
    Ok(phone_all::OpenConnection {
        key: in_connections_connection_key(from.key())?,
        seen: match from.seen() {
            Some(it) => Some(phone_connections::Seen(
                it.bytes().try_into().map_err(|_| Malformed)?,
            )),
            None => None,
        },
    })
}

pub(crate) fn in_connections_effect(
    from: flat::InConnectionsEffect,
) -> Result<phone_connections::Effect, Malformed> {
    Ok(match from {
        flat::InConnectionsEffect::AskFirst => phone_connections::Effect::AskFirst,
        flat::InConnectionsEffect::Allow => phone_connections::Effect::Allow,
        flat::InConnectionsEffect::Block => phone_connections::Effect::Block,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_connections_rule_effect(
    from: flat::InConnectionsRuleEffect,
) -> Result<phone_connections::RuleEffect, Malformed> {
    Ok(match from {
        flat::InConnectionsRuleEffect::Allow => phone_connections::RuleEffect::Allow,
        flat::InConnectionsRuleEffect::Deny => phone_connections::RuleEffect::Deny,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_connections_tool_key(
    from: flat::InConnectionsToolKey<'_>,
) -> Result<phone_connections::ToolKey, Malformed> {
    Ok(phone_connections::ToolKey {
        name: from.name().into(),
        revision: from.revision().into(),
    })
}

pub(crate) fn in_connections_target_kind(
    from: flat::InConnectionsTargetKind,
) -> Result<phone_connections::TargetKind, Malformed> {
    Ok(match from {
        flat::InConnectionsTargetKind::Address => phone_connections::TargetKind::Address,
        flat::InConnectionsTargetKind::Site => phone_connections::TargetKind::Site,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_open_thread(
    from: flat::InFeaturesOpenThread<'_>,
) -> Result<phone_all::OpenThread, Malformed> {
    Ok(phone_all::OpenThread {
        fonso: from.fonso().into(),
        other: from.other().into(),
        computer: from.computer().into(),
        message: match from.message() {
            Some(it) => Some(it.into()),
            None => None,
        },
    })
}

pub(crate) fn in_members_draft(
    from: flat::InMembersDraft<'_>,
) -> Result<phone_members::Draft, Malformed> {
    Ok(phone_members::Draft {
        title: match from.title() {
            Some(it) => Some(it.into()),
            None => None,
        },
        joins: in_members_joins(from.joins())?,
        fonsos: match from.fonsos() {
            Some(it) => it
                .iter()
                .map(|it| Ok(in_members_named(it)?))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
        computer: match from.computer() {
            Some(it) => Some(it.into()),
            None => None,
        },
    })
}

pub(crate) fn in_members_joins(
    from: flat::InMembersJoins,
) -> Result<phone_members::Joins, Malformed> {
    Ok(match from {
        flat::InMembersJoins::InviteOnly => phone_members::Joins::InviteOnly,
        flat::InMembersJoins::Open => phone_members::Joins::Open,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_members_named(
    from: flat::InMembersNamed<'_>,
) -> Result<phone_members::Named, Malformed> {
    Ok(phone_members::Named {
        fonso: match from.fonso() {
            Some(it) => Some(it.into()),
            None => None,
        },
        name: match from.name() {
            Some(it) => Some(it.into()),
            None => None,
        },
    })
}

pub(crate) fn in_members_look(from: flat::InMembersLook) -> Result<phone_members::Look, Malformed> {
    Ok(match from {
        flat::InMembersLook::Nothing => phone_members::Look::Nothing,
        flat::InMembersLook::Members => phone_members::Look::Members,
        flat::InMembersLook::Invite => phone_members::Look::Invite,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_open_worker(
    from: flat::InFeaturesOpenWorker<'_>,
) -> Result<phone_all::worker::OpenWorker, Malformed> {
    Ok(phone_all::worker::OpenWorker {
        fonso: from.fonso().into(),
        work: in_details_work_key(from.work())?,
    })
}

pub(crate) fn in_worker_action(
    from: flat::InWorkerAction,
) -> Result<phone_worker::Action, Malformed> {
    Ok(match from {
        flat::InWorkerAction::Pause => phone_worker::Action::Pause,
        flat::InWorkerAction::Resume => phone_worker::Action::Resume,
        flat::InWorkerAction::Cancel => phone_worker::Action::Cancel,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_worker_loss(
    from: flat::InWorkerLoss<'_>,
) -> Result<phone_worker::Loss, Malformed> {
    Ok(phone_worker::Loss {
        commits: from.commits(),
        uncommitted: from.uncommitted(),
    })
}

pub(crate) fn in_mailrules_field(
    from: flat::InMailrulesField,
) -> Result<mail_page::facts::Field, Malformed> {
    Ok(match from {
        flat::InMailrulesField::From => mail_page::facts::Field::From,
        flat::InMailrulesField::Subject => mail_page::facts::Field::Subject,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_open(
    from: flat::InFeaturesOpen<'_>,
) -> Result<phone_all::Open, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOpenVariant::Programs => phone_all::Open::Programs(
            in_features_open_programs(from.open_programs().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesOpenVariant::Run => {
            phone_all::Open::Run(in_features_open_run(from.open_run().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOpenVariant::Budgets => phone_all::Open::Budgets(()),
        flat::InFeaturesOpenVariant::SignIns => phone_all::Open::SignIns(in_features_sign_ins_at(
            from.sign_ins_at().ok_or(Malformed)?,
        )?),
        flat::InFeaturesOpenVariant::Secrets => phone_all::Open::Secrets(in_features_open_secrets(
            from.open_secrets().ok_or(Malformed)?,
        )?),
        flat::InFeaturesOpenVariant::Shells => phone_all::Open::Shells(in_features_open_shells(
            from.open_shells().ok_or(Malformed)?,
        )?),
        flat::InFeaturesOpenVariant::Verify => phone_all::Open::Verify(in_features_open_verify(
            from.open_verify().ok_or(Malformed)?,
        )?),
        flat::InFeaturesOpenVariant::Folders => {
            phone_all::Open::Folders(from.computer().ok_or(Malformed)?.into())
        }
        flat::InFeaturesOpenVariant::History => phone_all::Open::History(in_features_open_history(
            from.open_history().ok_or(Malformed)?,
        )?),
        flat::InFeaturesOpenVariant::Profile => phone_all::Open::Profile(in_features_open_profile(
            from.open_profile().ok_or(Malformed)?,
        )?),
        flat::InFeaturesOpenVariant::Reach => {
            phone_all::Open::Reach(in_features_open_reach(from.open_reach().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOpenVariant::Hiring => phone_all::Open::Hiring(in_features_open_hiring(
            from.open_hiring().ok_or(Malformed)?,
        )?),
        flat::InFeaturesOpenVariant::Setup => {
            phone_all::Open::Setup(in_features_open_setup(from.open_setup().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOpenVariant::Journey => phone_all::Open::Journey(in_features_open_journey(
            from.open_journey().ok_or(Malformed)?,
        )?),
        flat::InFeaturesOpenVariant::Automations => {
            phone_all::Open::Automations(in_automations_view(from.view().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOpenVariant::Project => phone_all::Open::Project(in_features_open_project(
            from.open_project().ok_or(Malformed)?,
        )?),
        flat::InFeaturesOpenVariant::Makeup => phone_all::Open::Makeup(in_features_open_makeup(
            from.open_makeup().ok_or(Malformed)?,
        )?),
        flat::InFeaturesOpenVariant::MakeupPreview => phone_all::Open::MakeupPreview(
            in_features_open_makeup_preview(from.open_makeup_preview().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesOpenVariant::Context => phone_all::Open::Context(in_features_open_context(
            from.open_context().ok_or(Malformed)?,
        )?),
        flat::InFeaturesOpenVariant::Notices => phone_all::Open::Notices(in_features_open_notices(
            from.open_notices().ok_or(Malformed)?,
        )?),
        flat::InFeaturesOpenVariant::Quotas => phone_all::Open::Quotas(in_features_open_quotas(
            from.open_quotas().ok_or(Malformed)?,
        )?),
        flat::InFeaturesOpenVariant::Panel => {
            phone_all::Open::Panel(in_features_open_panel(from.open_panel().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOpenVariant::Catalog => phone_all::Open::Catalog(in_features_open_catalog(
            from.open_catalog().ok_or(Malformed)?,
        )?),
        flat::InFeaturesOpenVariant::Connections => phone_all::Open::Connections(
            in_features_connections_at(from.connections_at().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesOpenVariant::Recovery => phone_all::Open::Recovery(
            in_features_open_recovery(from.open_recovery().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesOpenVariant::Threads => phone_all::Open::Threads(in_features_open_thread(
            from.open_thread().ok_or(Malformed)?,
        )?),
        flat::InFeaturesOpenVariant::Artifacts => phone_all::Open::Artifacts(
            in_features_open_artifacts(from.open_artifacts().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesOpenVariant::Members => {
            phone_all::Open::Members(in_members_open(from.open().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOpenVariant::Worker => phone_all::Open::Worker(in_features_open_worker(
            from.open_worker().ok_or(Malformed)?,
        )?),
        flat::InFeaturesOpenVariant::Restore => phone_all::Open::Restore(in_features_open_restore(
            from.open_restore().ok_or(Malformed)?,
        )?),
        flat::InFeaturesOpenVariant::ComputerDevices => phone_all::Open::ComputerDevices(
            in_features_open_computer_devices(from.open_computer_devices().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesOpenVariant::Mail => {
            phone_all::Open::Mail(in_features_open_mail(from.open_mail().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOpenVariant::AllComputers => phone_all::Open::AllComputers(()),
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_open_programs(
    from: flat::InFeaturesOpenPrograms<'_>,
) -> Result<phone_all::OpenPrograms, Malformed> {
    Ok(phone_all::OpenPrograms {
        refused: match from.refused() {
            Some(it) => it
                .iter()
                .map(|it| Ok(in_features_refused_message(it)?))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
        in_sight: match from.in_sight() {
            Some(it) => it
                .iter()
                .map(|it| Ok(in_programs_shown(it)?))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
        sheet: match from.sheet() {
            Some(it) => Some(pair_of_computer_key_and_in_programs_program(it)?),
            None => None,
        },
    })
}

pub(crate) fn in_features_refused_message(
    from: flat::InFeaturesRefusedMessage<'_>,
) -> Result<phone_all::RefusedMessage, Malformed> {
    Ok(phone_all::RefusedMessage {
        card: phone_programs::CardId(from.card().into()),
        computer: from.computer().into(),
        program: match from.program() {
            Some(it) => Some(in_programs_program(it)?),
            None => None,
        },
        harness: from.harness().into(),
        is_broken: from.is_broken(),
    })
}

pub(crate) fn in_programs_shown(
    from: flat::InProgramsShown<'_>,
) -> Result<phone_programs::Shown, Malformed> {
    Ok(match from.variant() {
        flat::InProgramsShownVariant::Card => phone_programs::Shown::Card(phone_programs::CardId(
            from.card().ok_or(Malformed)?.into(),
        )),
        flat::InProgramsShownVariant::SignIn => phone_programs::Shown::SignIn {
            computer: from.computer().ok_or(Malformed)?.into(),
            sign_in: from.sign_in().ok_or(Malformed)?.into(),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_open_run(
    from: flat::InFeaturesOpenRun<'_>,
) -> Result<phone_all::OpenRun, Malformed> {
    Ok(phone_all::OpenRun {
        computer: from.computer().into(),
        run: from.run().into(),
        fonso: match from.fonso() {
            Some(it) => Some(it.into()),
            None => None,
        },
        text: u16::try_from(from.text()).map_err(|_| Malformed)?,
    })
}

pub(crate) fn in_features_open_secrets(
    from: flat::InFeaturesOpenSecrets<'_>,
) -> Result<phone_all::OpenSecrets, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOpenSecretsVariant::List => phone_all::OpenSecrets::List,
        flat::InFeaturesOpenSecretsVariant::Service => phone_all::OpenSecrets::Service {
            computer: from.computer().ok_or(Malformed)?.into(),
            provider: from.provider().ok_or(Malformed)?.into(),
            connection: from.connection().ok_or(Malformed)?.into(),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_open_shells(
    from: flat::InFeaturesOpenShells<'_>,
) -> Result<phone_all::shells::OpenShells, Malformed> {
    Ok(phone_all::shells::OpenShells {
        fonso: from.fonso().into(),
    })
}

pub(crate) fn in_features_open_verify(
    from: flat::InFeaturesOpenVerify<'_>,
) -> Result<phone_all::verify::OpenVerify, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOpenVerifyVariant::ByItself => phone_all::verify::OpenVerify::ByItself,
        flat::InFeaturesOpenVerifyVariant::Alert => phone_all::verify::OpenVerify::Alert {
            computer: from.computer().ok_or(Malformed)?.into(),
            reference: from.reference().ok_or(Malformed)?.into(),
            expires_at_ms: from.expires_at_ms(),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_open_history(
    from: flat::InFeaturesOpenHistory<'_>,
) -> Result<phone_all::OpenHistory, Malformed> {
    Ok(phone_all::OpenHistory {
        fonso: match from.fonso() {
            Some(it) => Some(it.into()),
            None => None,
        },
    })
}

pub(crate) fn in_features_open_profile(
    from: flat::InFeaturesOpenProfile<'_>,
) -> Result<phone_all::OpenProfile, Malformed> {
    Ok(phone_all::OpenProfile {
        shows_known: from.shows_known(),
    })
}

pub(crate) fn in_features_open_reach(
    from: flat::InFeaturesOpenReach<'_>,
) -> Result<phone_all::OpenReach, Malformed> {
    Ok(phone_all::OpenReach {
        computer: from.computer().into(),
        at: in_features_reach_at(from.at())?,
    })
}

pub(crate) fn in_features_open_hiring(
    from: flat::InFeaturesOpenHiring<'_>,
) -> Result<phone_all::OpenHiring, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOpenHiringVariant::New => phone_all::OpenHiring::New(match from.fonso() {
            Some(it) => Some(it.into()),
            None => None,
        }),
        flat::InFeaturesOpenHiringVariant::ChangeFirst => phone_all::OpenHiring::ChangeFirst {
            computer: from.computer().ok_or(Malformed)?.into(),
            question: from.question().ok_or(Malformed)?.into(),
        },
        flat::InFeaturesOpenHiringVariant::Again => phone_all::OpenHiring::Again {
            saved: crate::shown::form_again(crate::SavedForm(phone_core::Zeroizing::new(
                from.saved().ok_or(Malformed)?.bytes().to_vec(),
            ))),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_open_setup(
    from: flat::InFeaturesOpenSetup<'_>,
) -> Result<phone_all::OpenSetup, Malformed> {
    Ok(phone_all::OpenSetup {
        fonso: from.fonso().into(),
        place: in_setup_place(from.place())?,
        zone: in_setup_zone(from.zone())?,
    })
}

pub(crate) fn in_setup_zone(from: flat::InSetupZone<'_>) -> Result<phone_setup::Zone, Malformed> {
    Ok(phone_setup::Zone {
        offset: from.offset(),
        changes: match from.changes() {
            Some(it) => it
                .iter()
                .map(|it| Ok(in_setup_zone_change(it)?))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
    })
}

pub(crate) fn in_setup_zone_change(
    from: flat::InSetupZoneChange<'_>,
) -> Result<phone_setup::ZoneChange, Malformed> {
    Ok(phone_setup::ZoneChange {
        at: from.at(),
        offset: from.offset(),
    })
}

pub(crate) fn in_features_open_journey(
    from: flat::InFeaturesOpenJourney<'_>,
) -> Result<phone_all::OpenJourney, Malformed> {
    Ok(phone_all::OpenJourney {
        fonso: from.fonso().into(),
    })
}

pub(crate) fn in_features_open_project(
    from: flat::InFeaturesOpenProject<'_>,
) -> Result<phone_all::OpenProject, Malformed> {
    Ok(phone_all::OpenProject {
        computer: from.computer().into(),
        project: from.project().into(),
    })
}

pub(crate) fn in_features_open_makeup(
    from: flat::InFeaturesOpenMakeup<'_>,
) -> Result<phone_all::OpenMakeup, Malformed> {
    Ok(phone_all::OpenMakeup {
        fonso: from.fonso().into(),
        tab: match from.tab() {
            Some(it) => Some(in_makeup_tab(it)?),
            None => None,
        },
        draft: match from.draft() {
            Some(it) => Some(it.bytes().to_vec()),
            None => None,
        },
    })
}

pub(crate) fn in_features_open_makeup_preview(
    from: flat::InFeaturesOpenMakeupPreview<'_>,
) -> Result<phone_all::OpenMakeupPreview, Malformed> {
    Ok(phone_all::OpenMakeupPreview {
        computer: from.computer().into(),
        persona: in_hiring_persona_preview(from.persona())?,
        tab: in_makeup_preview_tab(from.tab())?,
    })
}

pub(crate) fn in_features_open_context(
    from: flat::InFeaturesOpenContext<'_>,
) -> Result<phone_all::OpenContext, Malformed> {
    Ok(phone_all::OpenContext {
        fonso: from.fonso().into(),
        view: in_features_context_view(from.view())?,
    })
}

pub(crate) fn in_features_context_view(
    from: flat::InFeaturesContextView,
) -> Result<phone_all::ContextView, Malformed> {
    Ok(match from {
        flat::InFeaturesContextView::Tab => phone_all::ContextView::Tab,
        flat::InFeaturesContextView::Panel => phone_all::ContextView::Panel,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_open_notices(
    from: flat::InFeaturesOpenNotices<'_>,
) -> Result<phone_all::OpenNotices, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOpenNoticesVariant::List => phone_all::OpenNotices::List,
        flat::InFeaturesOpenNoticesVariant::One => {
            phone_all::OpenNotices::One(in_notices_notice_key(from.notice().ok_or(Malformed)?)?)
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_open_quotas(
    from: flat::InFeaturesOpenQuotas<'_>,
) -> Result<phone_all::OpenQuotas, Malformed> {
    Ok(phone_all::OpenQuotas {
        account: match from.account() {
            Some(it) => Some(in_quotas_account_key(it)?),
            None => None,
        },
    })
}

pub(crate) fn in_features_open_panel(
    from: flat::InFeaturesOpenPanel<'_>,
) -> Result<phone_all::OpenPanel, Malformed> {
    Ok(phone_all::OpenPanel {
        fonso: from.fonso().into(),
    })
}

pub(crate) fn in_features_open_catalog(
    from: flat::InFeaturesOpenCatalog<'_>,
) -> Result<phone_all::OpenCatalog, Malformed> {
    Ok(phone_all::OpenCatalog {
        view: in_catalog_view(from.view())?,
        package: match from.package_it() {
            Some(it) => Some(in_catalog_package_id(it)?),
            None => None,
        },
        sheet: match from.sheet() {
            Some(it) => Some(in_install_asked(it)?),
            None => None,
        },
    })
}

pub(crate) fn in_catalog_view(
    from: flat::InCatalogView<'_>,
) -> Result<phone_catalog::View, Malformed> {
    Ok(phone_catalog::View {
        filter: in_catalog_filter(from.filter())?,
        search: from.search().into(),
        top: match from.top() {
            Some(it) => Some(in_catalog_package_id(it)?),
            None => None,
        },
    })
}

pub(crate) fn in_catalog_filter(
    from: flat::InCatalogFilter,
) -> Result<phone_catalog::Filter, Malformed> {
    Ok(match from {
        flat::InCatalogFilter::All => phone_catalog::Filter::All,
        flat::InCatalogFilter::Plugins => phone_catalog::Filter::Plugins,
        flat::InCatalogFilter::Skills => phone_catalog::Filter::Skills,
        flat::InCatalogFilter::Flows => phone_catalog::Filter::Flows,
        flat::InCatalogFilter::Personas => phone_catalog::Filter::Personas,
        flat::InCatalogFilter::MemoryPacks => phone_catalog::Filter::MemoryPacks,
        flat::InCatalogFilter::Abilities => phone_catalog::Filter::Abilities,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_open_recovery(
    from: flat::InFeaturesOpenRecovery<'_>,
) -> Result<phone_all::OpenRecovery, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOpenRecoveryVariant::Card => phone_all::OpenRecovery::Card {
            computer: from.computer().ok_or(Malformed)?.into(),
            card: from.card().ok_or(Malformed)?.into(),
        },
        flat::InFeaturesOpenRecoveryVariant::File => phone_all::OpenRecovery::File,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_open_artifacts(
    from: flat::InFeaturesOpenArtifacts<'_>,
) -> Result<phone_all::OpenArtifacts, Malformed> {
    Ok(phone_all::OpenArtifacts {
        fonso: from.fonso().into(),
        is_in_front: from.is_in_front(),
    })
}

pub(crate) fn in_members_open(
    from: flat::InMembersOpen<'_>,
) -> Result<phone_members::Open, Malformed> {
    Ok(match from.variant() {
        flat::InMembersOpenVariant::NewRoom => {
            phone_members::Open::NewRoom(in_members_draft(from.draft().ok_or(Malformed)?)?)
        }
        flat::InMembersOpenVariant::Room => {
            phone_members::Open::Room(from.room().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_open_restore(
    from: flat::InFeaturesOpenRestore<'_>,
) -> Result<phone_all::OpenRestore, Malformed> {
    Ok(phone_all::OpenRestore {
        computer: from.computer().into(),
    })
}

pub(crate) fn in_features_open_computer_devices(
    from: flat::InFeaturesOpenComputerDevices<'_>,
) -> Result<phone_all::OpenComputerDevices, Malformed> {
    Ok(phone_all::OpenComputerDevices {
        computer: from.computer().into(),
    })
}

pub(crate) fn in_features_open_mail(
    from: flat::InFeaturesOpenMail<'_>,
) -> Result<phone_all::OpenMail, Malformed> {
    Ok(phone_all::OpenMail {
        fonso: from.fonso().into(),
        place: in_features_mail_place(from.place())?,
    })
}

pub(crate) fn in_features_mail_place(
    from: flat::InFeaturesMailPlace,
) -> Result<phone_all::MailPlace, Malformed> {
    Ok(match from {
        flat::InFeaturesMailPlace::Row => phone_all::MailPlace::Row,
        flat::InFeaturesMailPlace::Page => phone_all::MailPlace::Page,
        _ => return Err(Malformed),
    })
}

pub(crate) fn opening(from: flat::Opening<'_>) -> Result<crate::Opening, Malformed> {
    Ok(crate::Opening {
        config: config(from.config())?,
        alerts_folder: std::path::PathBuf::from(from.alerts_folder()),
        world: match from.world() {
            Some(it) => Some(it.into()),
            None => None,
        },
    })
}

pub(crate) fn config(from: flat::Config<'_>) -> Result<phone_core::Config, Malformed> {
    Ok(phone_core::Config {
        starts: i32::try_from(from.starts()).map_err(|_| Malformed)?,
        computers: computers(from.computers())?,
        phone: in_join_given_names(from.phone())?,
        folder: std::path::PathBuf::from(from.folder()),
        cache_folder: std::path::PathBuf::from(from.cache_folder()),
        sizes: sizes(from.sizes())?,
        app_version: from.app_version().into(),
        fresh_cache: from.fresh_cache(),
        front: from.front(),
        files_folder: std::path::PathBuf::from(from.files_folder()),
        voice_folder: std::path::PathBuf::from(from.voice_folder()),
        view: view(from.view())?,
        open: match from.open() {
            Some(it) => Some(open_page(it)?),
            None => None,
        },
        decimal_mark: in_question_decimal_mark(from.decimal_mark())?,
        has_microphone: from.has_microphone(),
        network: match from.network() {
            Some(it) => Some(phone_network(it)?),
            None => None,
        },
        seed: from.seed(),
        on_screen: match from.on_screen() {
            Some(it) => it
                .iter()
                .map(|it| Ok(it.into()))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
    })
}

pub(crate) fn computers(from: flat::Computers) -> Result<phone_core::Computers, Malformed> {
    Ok(match from {
        flat::Computers::Real => phone_core::Computers::Real,
        flat::Computers::Demo => phone_core::Computers::Demo,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_join_given_names(
    from: flat::InJoinGivenNames<'_>,
) -> Result<phone_join::GivenNames, Malformed> {
    Ok(phone_join::GivenNames {
        by_person: match from.by_person() {
            Some(it) => Some(it.into()),
            None => None,
        },
        maker: from.maker().into(),
        model: from.model().into(),
    })
}

pub(crate) fn sizes(from: flat::Sizes<'_>) -> Result<phone_pictures::Sizes, Malformed> {
    Ok(phone_pictures::Sizes {
        dock: from.dock(),
        sheet: from.sheet(),
        list: from.list(),
        call: from.call(),
        look: from.look(),
    })
}

pub(crate) fn open_page(from: flat::OpenPage<'_>) -> Result<phone_core::OpenPage, Malformed> {
    Ok(match from.variant() {
        flat::OpenPageVariant::Question => phone_core::OpenPage::Question {
            question: from.question().ok_or(Malformed)?.into(),
            sender: match from.sender() {
                Some(it) => Some(it.into()),
                None => None,
            },
        },
        flat::OpenPageVariant::Approval => {
            phone_core::OpenPage::Approval(approval_key(from.approval().ok_or(Malformed)?)?)
        }
        flat::OpenPageVariant::Notes => {
            phone_core::OpenPage::Notes(open_notes(from.notes().ok_or(Malformed)?)?)
        }
        flat::OpenPageVariant::Document => {
            phone_core::OpenPage::Document(open_document(from.document().ok_or(Malformed)?)?)
        }
        flat::OpenPageVariant::Card => {
            phone_core::OpenPage::Card(in_devices_card_id(from.card().ok_or(Malformed)?)?)
        }
        flat::OpenPageVariant::Chat => {
            phone_core::OpenPage::Chat(open_chat(from.chat().ok_or(Malformed)?)?)
        }
        flat::OpenPageVariant::Transcript => {
            phone_core::OpenPage::Transcript(open_transcript(from.transcript().ok_or(Malformed)?)?)
        }
        flat::OpenPageVariant::Step => {
            phone_core::OpenPage::Step(open_step(from.step().ok_or(Malformed)?)?)
        }
        flat::OpenPageVariant::Search => phone_core::OpenPage::Search(from.search_chat()),
        flat::OpenPageVariant::Permissions => {
            phone_core::OpenPage::Permissions(permissions_form(from.form().ok_or(Malformed)?)?)
        }
        flat::OpenPageVariant::SetupRequest => phone_core::OpenPage::SetupRequest(from.handle()),
        _ => return Err(Malformed),
    })
}

pub(crate) fn open_notes(from: flat::OpenNotes<'_>) -> Result<phone_core::OpenNotes, Malformed> {
    Ok(match from.variant() {
        flat::OpenNotesVariant::On => {
            phone_core::OpenNotes::On(in_notes_document(from.document().ok_or(Malformed)?)?)
        }
        flat::OpenNotesVariant::Review => phone_core::OpenNotes::Review {
            review: from.review().ok_or(Malformed)?.into(),
            sender: match from.sender() {
                Some(it) => Some(it.into()),
                None => None,
            },
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn open_document(
    from: flat::OpenDocument<'_>,
) -> Result<phone_core::OpenDocument, Malformed> {
    Ok(match from.variant() {
        flat::OpenDocumentVariant::Named => phone_core::OpenDocument::Named(
            (in_documents_opening(from.opening().ok_or(Malformed)?)?).into(),
        ),
        flat::OpenDocumentVariant::Linked => phone_core::OpenDocument::Linked {
            from: link_in(from.from().ok_or(Malformed)?)?,
            link: (in_documents_opens(from.link().ok_or(Malformed)?)?).into(),
        },
        flat::OpenDocumentVariant::OnBoard => phone_core::OpenDocument::OnBoard {
            fonso: from.fonso().ok_or(Malformed)?.into(),
            target: in_words_target(from.target().ok_or(Malformed)?)?,
        },
        flat::OpenDocumentVariant::Attached => phone_core::OpenDocument::Attached {
            question: from.question().ok_or(Malformed)?.into(),
            attachment: (in_question_attachment(from.attachment().ok_or(Malformed)?)?).into(),
        },
        flat::OpenDocumentVariant::InChat => phone_core::OpenDocument::InChat {
            page: from.page(),
            file: (in_chat_file_opens(from.file().ok_or(Malformed)?)?).into(),
        },
        flat::OpenDocumentVariant::InCall => phone_core::OpenDocument::InCall {
            page: from.page(),
            opens: (in_display_opens(from.opens().ok_or(Malformed)?)?).into(),
        },
        flat::OpenDocumentVariant::Whole => phone_core::OpenDocument::Whole {
            page: from.page(),
            row: from.row().ok_or(Malformed)?.into(),
            what: in_chat_all_of(from.what().ok_or(Malformed)?)?,
        },
        flat::OpenDocumentVariant::QuestionWhole => phone_core::OpenDocument::QuestionWhole {
            page: from.page(),
            version: from.version(),
            text: in_question_question_text(from.text().ok_or(Malformed)?)?,
            block: from.block(),
            within: match from.within() {
                Some(it) => it
                    .iter()
                    .map(|it| Ok(it))
                    .collect::<Result<_, Malformed>>()?,
                None => Default::default(),
            },
        },
        flat::OpenDocumentVariant::RoomWhole => phone_core::OpenDocument::RoomWhole {
            room: from.room().ok_or(Malformed)?.into(),
            seq: from.seq(),
            block: from.block(),
            within: match from.within() {
                Some(it) => it
                    .iter()
                    .map(|it| Ok(it))
                    .collect::<Result<_, Malformed>>()?,
                None => Default::default(),
            },
        },
        flat::OpenDocumentVariant::SentWhole => phone_core::OpenDocument::SentWhole {
            command: chat_outbox::MessageId::new(from.command().ok_or(Malformed)?),
            block: from.block(),
            within: match from.within() {
                Some(it) => it
                    .iter()
                    .map(|it| Ok(it))
                    .collect::<Result<_, Malformed>>()?,
                None => Default::default(),
            },
        },
        flat::OpenDocumentVariant::ThreadWhole => phone_core::OpenDocument::ThreadWhole {
            page: from.page(),
            message: from.message().ok_or(Malformed)?.into(),
            block: from.block(),
            within: match from.within() {
                Some(it) => it
                    .iter()
                    .map(|it| Ok(it))
                    .collect::<Result<_, Malformed>>()?,
                None => Default::default(),
            },
        },
        flat::OpenDocumentVariant::Noted => {
            phone_core::OpenDocument::Noted(in_notes_document(from.document().ok_or(Malformed)?)?)
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_chat_all_of(from: flat::InChatAllOf<'_>) -> Result<phone_chat::AllOf, Malformed> {
    Ok(match from.variant() {
        flat::InChatAllOfVariant::Block => phone_chat::AllOf::Block {
            block: from.block(),
            within: match from.within() {
                Some(it) => it
                    .iter()
                    .map(|it| Ok(it))
                    .collect::<Result<_, Malformed>>()?,
                None => Default::default(),
            },
        },
        flat::InChatAllOfVariant::Reply => phone_chat::AllOf::Reply,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_question_question_text(
    from: flat::InQuestionQuestionText<'_>,
) -> Result<phone_question::QuestionText, Malformed> {
    Ok(match from.variant() {
        flat::InQuestionQuestionTextVariant::Question => phone_question::QuestionText::Question,
        flat::InQuestionQuestionTextVariant::Context => phone_question::QuestionText::Context,
        flat::InQuestionQuestionTextVariant::Why => phone_question::QuestionText::Why,
        flat::InQuestionQuestionTextVariant::Scope => phone_question::QuestionText::Scope,
        flat::InQuestionQuestionTextVariant::Thread => {
            phone_question::QuestionText::Thread(from.index())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn open_chat(from: flat::OpenChat<'_>) -> Result<phone_core::OpenChat, Malformed> {
    Ok(phone_core::OpenChat {
        fonso: from.fonso().into(),
        aim: in_chat_aim(from.aim())?,
    })
}

pub(crate) fn in_chat_aim(from: flat::InChatAim<'_>) -> Result<phone_chat::Aim, Malformed> {
    Ok(match from.variant() {
        flat::InChatAimVariant::Usual => phone_chat::Aim::Usual,
        flat::InChatAimVariant::At => phone_chat::Aim::At {
            goal: in_chat_goal(from.goal().ok_or(Malformed)?)?,
            sent: match from.sent() {
                Some(it) => Some(it),
                None => None,
            },
        },
        flat::InChatAimVariant::End => phone_chat::Aim::End,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_chat_goal(from: flat::InChatGoal<'_>) -> Result<phone_chat::Goal, Malformed> {
    Ok(match from.variant() {
        flat::InChatGoalVariant::Message => phone_chat::Goal::Message {
            message: from.message().ok_or(Malformed)?.into(),
        },
        flat::InChatGoalVariant::Call => phone_chat::Goal::Call {
            key: from.key().ok_or(Malformed)?.into(),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn open_transcript(
    from: flat::OpenTranscript<'_>,
) -> Result<phone_core::OpenTranscript, Malformed> {
    Ok(phone_core::OpenTranscript {
        computer: from.computer().into(),
        harness: from.harness().into(),
        session: from.session().into(),
        title: from.title().into(),
        fonso: from.fonso().into(),
    })
}

pub(crate) fn open_step(from: flat::OpenStep<'_>) -> Result<phone_core::OpenStep, Malformed> {
    Ok(phone_core::OpenStep {
        chat: from.chat(),
        call: from.call().into(),
    })
}

pub(crate) fn permissions_form(
    from: flat::PermissionsForm<'_>,
) -> Result<phone_core::PermissionsForm, Malformed> {
    Ok(match from.variant() {
        flat::PermissionsFormVariant::Holders => phone_core::PermissionsForm::Holders,
        flat::PermissionsFormVariant::Holder => phone_core::PermissionsForm::Holder(
            in_permissions_holder_key(from.holder().ok_or(Malformed)?)?,
        ),
        flat::PermissionsFormVariant::Search => {
            phone_core::PermissionsForm::Search(from.text().ok_or(Malformed)?.into())
        }
        flat::PermissionsFormVariant::Removal => phone_core::PermissionsForm::Removal {
            computer: from.computer().ok_or(Malformed)?.into(),
            module: from.module().ok_or(Malformed)?.into(),
            id: from.id().ok_or(Malformed)?.into(),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_question_decimal_mark(
    from: flat::InQuestionDecimalMark,
) -> Result<phone_question::DecimalMark, Malformed> {
    Ok(match from {
        flat::InQuestionDecimalMark::Point => phone_question::DecimalMark::Point,
        flat::InQuestionDecimalMark::Comma => phone_question::DecimalMark::Comma,
        _ => return Err(Malformed),
    })
}

pub(crate) fn phone_network(
    from: flat::PhoneNetwork<'_>,
) -> Result<phone_core::PhoneNetwork, Malformed> {
    Ok(phone_core::PhoneNetwork {
        connections: match from.connections() {
            Some(it) => it
                .iter()
                .map(|it| Ok(it))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
        addresses: match from.addresses() {
            Some(it) => it
                .iter()
                .map(|it| Ok(phone_address(it)?))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
        proxy: match from.proxy() {
            Some(it) => Some(phone_proxy(it)?),
            None => None,
        },
    })
}

pub(crate) fn phone_address(
    from: flat::PhoneAddress<'_>,
) -> Result<phone_core::PhoneAddress, Malformed> {
    Ok(phone_core::PhoneAddress {
        address: ip(from.address().bytes())?,
        prefix: u8::try_from(from.prefix()).map_err(|_| Malformed)?,
    })
}

pub(crate) fn phone_proxy(from: flat::PhoneProxy<'_>) -> Result<phone_core::PhoneProxy, Malformed> {
    Ok(phone_core::PhoneProxy {
        host: from.host().into(),
        port: u16::try_from(from.port()).map_err(|_| Malformed)?,
        exceptions: match from.exceptions() {
            Some(it) => it
                .iter()
                .map(|it| Ok(it.into()))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
    })
}

pub(crate) fn command(from: flat::Command<'_>) -> Result<phone_core::Command, Malformed> {
    Ok(phone_core::Command {
        id: from.id(),
        again: from.again(),
        computer: match from.computer() {
            Some(it) => Some(it.into()),
            None => None,
        },
        seen_revision: match from.seen_revision() {
            Some(it) => Some(it),
            None => None,
        },
        kind: kind(from.kind())?,
    })
}

pub(crate) fn kind(from: flat::Kind<'_>) -> Result<phone_core::Kind, Malformed> {
    Ok(match from.variant() {
        flat::KindVariant::Show => phone_core::Kind::Show(view(from.view().ok_or(Malformed)?)?),
        flat::KindVariant::CheckComputer => phone_core::Kind::CheckComputer,
        flat::KindVariant::Open => {
            phone_core::Kind::Open(open_page(from.page().ok_or(Malformed)?)?)
        }
        flat::KindVariant::OnPage => phone_core::Kind::OnPage(
            from.on_page_page(),
            page_input(from.input().ok_or(Malformed)?)?,
        ),
        flat::KindVariant::OnDetails => phone_core::Kind::OnDetails(
            from.fonso().ok_or(Malformed)?.into(),
            on_details(from.what().ok_or(Malformed)?)?,
        ),
        flat::KindVariant::OnRoom => phone_core::Kind::OnRoom(
            from.room().ok_or(Malformed)?.into(),
            on_room(from.on_room_what().ok_or(Malformed)?)?,
        ),
        flat::KindVariant::Tap => {
            phone_core::Kind::Tap(in_changes_tap(from.tap().ok_or(Malformed)?)?)
        }
        flat::KindVariant::Owe => {
            phone_core::Kind::Owe(in_changes_owed(from.owed().ok_or(Malformed)?)?)
        }
        flat::KindVariant::Account => {
            phone_core::Kind::Account(on_account(from.account_what().ok_or(Malformed)?)?)
        }
        flat::KindVariant::Told => phone_core::Kind::Told(from.command()),
        flat::KindVariant::Post => phone_core::Kind::Post(post(from.post().ok_or(Malformed)?)?),
        flat::KindVariant::Send => {
            phone_core::Kind::Send(to_fonso(from.message().ok_or(Malformed)?)?)
        }
        flat::KindVariant::OnMessage => phone_core::Kind::OnMessage(
            chat_outbox::MessageId::new(from.on_message_message().ok_or(Malformed)?),
            on_message(from.on_message_what())?,
        ),
        flat::KindVariant::Dock => {
            phone_core::Kind::Dock(dock_command(from.dock_command().ok_or(Malformed)?)?)
        }
        flat::KindVariant::BellOrder => phone_core::Kind::BellOrder(bell_order(from.order())?),
        flat::KindVariant::Clear => phone_core::Kind::Clear(match from.rows() {
            Some(it) => it
                .iter()
                .map(|it| Ok(storage_row(it)?))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        }),
        flat::KindVariant::OnRecord => phone_core::Kind::OnRecord(
            from.on_record_page(),
            on_record(from.on_record_what().ok_or(Malformed)?)?,
        ),
        flat::KindVariant::AlertsOf => phone_core::Kind::AlertsOf(from.is_on()),
        flat::KindVariant::Draft => phone_core::Kind::Draft {
            field: field(from.field().ok_or(Malformed)?)?,
            text: from.text().ok_or(Malformed)?.into(),
            edition: from.edition(),
            cursor: match from.cursor() {
                Some(it) => Some(it),
                None => None,
            },
            answers: match from.answers() {
                Some(it) => Some(it),
                None => None,
            },
            urgent: from.urgent(),
        },
        flat::KindVariant::AddFile => phone_core::Kind::AddFile {
            field: file_field(from.add_file_field().ok_or(Malformed)?)?,
            file: in_files_file(from.file().ok_or(Malformed)?)?,
        },
        flat::KindVariant::RemoveFile => phone_core::Kind::RemoveFile {
            field: file_field(from.remove_file_field().ok_or(Malformed)?)?,
            file: chat_outbox::FileId::new(from.remove_file_file().ok_or(Malformed)?),
        },
        flat::KindVariant::Stage => phone_core::Kind::Stage {
            staged: from.staged(),
            file: in_files_file(from.file().ok_or(Malformed)?)?,
        },
        flat::KindVariant::Unstage => phone_core::Kind::Unstage {
            staged: from.staged(),
        },
        flat::KindVariant::ReadStaged => phone_core::Kind::ReadStaged {
            staged: from.staged(),
        },
        flat::KindVariant::Share => {
            phone_core::Kind::Share((to_share(from.share().ok_or(Malformed)?)?).into())
        }
        flat::KindVariant::ReadDraft => {
            phone_core::Kind::ReadDraft(field(from.field().ok_or(Malformed)?)?)
        }
        flat::KindVariant::Voice => {
            phone_core::Kind::Voice(on_voice(from.voice_what().ok_or(Malformed)?)?)
        }
        flat::KindVariant::Call => phone_core::Kind::Call(
            call_number(from.call().ok_or(Malformed)?)?,
            on_call(from.call_what().ok_or(Malformed)?)?,
        ),
        flat::KindVariant::ForgetLost => phone_core::Kind::ForgetLost,
        flat::KindVariant::Joining => {
            phone_core::Kind::Joining(on_joining(from.joining_what().ok_or(Malformed)?)?)
        }
        flat::KindVariant::Leave => {
            phone_core::Kind::Leave(on_leaving(from.step().ok_or(Malformed)?)?)
        }
        flat::KindVariant::RemovePhone => phone_core::Kind::RemovePhone(from.review()),
        flat::KindVariant::Unpair => {
            phone_core::Kind::Unpair(on_leaving(from.step().ok_or(Malformed)?)?)
        }
        flat::KindVariant::Removing => {
            phone_core::Kind::Removing(on_removal(from.on_removal().ok_or(Malformed)?)?)
        }
        flat::KindVariant::Adding => {
            phone_core::Kind::Adding(on_adding(from.on_adding().ok_or(Malformed)?)?)
        }
        flat::KindVariant::Feature => phone_core::Kind::Feature(
            (on_feature(from.feature_what().ok_or(Malformed)?)?).into_core(),
        ),
        flat::KindVariant::KeysAgain => phone_core::Kind::KeysAgain,
        flat::KindVariant::SendWhatWaits => phone_core::Kind::SendWhatWaits,
        flat::KindVariant::Answer => {
            phone_core::Kind::Answer(from.question(), answer(from.answer().ok_or(Malformed)?)?)
        }
        flat::KindVariant::Malformed => phone_core::Kind::Malformed,
        flat::KindVariant::Layout => {
            phone_core::Kind::Layout(layout(from.layout().ok_or(Malformed)?)?)
        }
        flat::KindVariant::PhoneSpeech => {
            phone_core::Kind::PhoneSpeech(phone_speech(from.phone_speech().ok_or(Malformed)?)?)
        }
        flat::KindVariant::ReportContent => phone_core::Kind::ReportContent(content_report(
            from.content_report().ok_or(Malformed)?,
        )?),
        _ => return Err(Malformed),
    })
}

pub(crate) fn page_input(from: flat::PageInput<'_>) -> Result<phone_core::PageInput, Malformed> {
    Ok(match from.variant() {
        flat::PageInputVariant::Question => {
            phone_core::PageInput::Question(on_question(from.what().ok_or(Malformed)?)?)
        }
        flat::PageInputVariant::Approval => {
            phone_core::PageInput::Approval(on_approval(from.approval_what().ok_or(Malformed)?)?)
        }
        flat::PageInputVariant::Notes => {
            phone_core::PageInput::Notes(on_notes(from.notes_what().ok_or(Malformed)?)?)
        }
        flat::PageInputVariant::Document => {
            phone_core::PageInput::Document(on_document(from.document_what().ok_or(Malformed)?)?)
        }
        flat::PageInputVariant::Card => {
            phone_core::PageInput::Card(on_card(from.card_what().ok_or(Malformed)?)?)
        }
        flat::PageInputVariant::Chat => {
            phone_core::PageInput::Chat(on_chat(from.chat_what().ok_or(Malformed)?)?)
        }
        flat::PageInputVariant::Commands => {
            phone_core::PageInput::Commands(on_commands(from.commands_what().ok_or(Malformed)?)?)
        }
        flat::PageInputVariant::Step => {
            phone_core::PageInput::Step(on_step(from.step_what().ok_or(Malformed)?)?)
        }
        flat::PageInputVariant::Search => {
            phone_core::PageInput::Search(on_search(from.search_what().ok_or(Malformed)?)?)
        }
        flat::PageInputVariant::Permissions => phone_core::PageInput::Permissions(on_permissions(
            from.permissions_what().ok_or(Malformed)?,
        )?),
        _ => return Err(Malformed),
    })
}

pub(crate) fn on_question(from: flat::OnQuestion<'_>) -> Result<phone_core::OnQuestion, Malformed> {
    Ok(match from.variant() {
        flat::OnQuestionVariant::Typed => phone_core::OnQuestion::Typed {
            field: in_question_field(from.field().ok_or(Malformed)?)?,
            number: from.number(),
            text: from.text().ok_or(Malformed)?.into(),
        },
        flat::OnQuestionVariant::Chose => phone_core::OnQuestion::Chose {
            question: match from.question() {
                Some(it) => Some(it.into()),
                None => None,
            },
            option: from.option().ok_or(Malformed)?.into(),
        },
        flat::OnQuestionVariant::Ticked => phone_core::OnQuestion::Ticked {
            question: from.ticked_question().ok_or(Malformed)?.into(),
            option: from.option().ok_or(Malformed)?.into(),
            on: from.on(),
        },
        flat::OnQuestionVariant::OwnWords => phone_core::OnQuestion::OwnWords {
            question: match from.question() {
                Some(it) => Some(it.into()),
                None => None,
            },
            on: from.on(),
        },
        flat::OnQuestionVariant::Stepped => phone_core::OnQuestion::Stepped {
            question: from.stepped_question().ok_or(Malformed)?.into(),
            up: from.up(),
        },
        flat::OnQuestionVariant::Send => phone_core::OnQuestion::Send { page: from.page() },
        flat::OnQuestionVariant::SendWords => {
            phone_core::OnQuestion::SendWords { page: from.page() }
        }
        flat::OnQuestionVariant::Approve => phone_core::OnQuestion::Approve { page: from.page() },
        flat::OnQuestionVariant::Decline => phone_core::OnQuestion::Decline { page: from.page() },
        flat::OnQuestionVariant::AskBack => phone_core::OnQuestion::AskBack { page: from.page() },
        flat::OnQuestionVariant::Keep => phone_core::OnQuestion::Keep,
        flat::OnQuestionVariant::TakeBack => phone_core::OnQuestion::TakeBack,
        flat::OnQuestionVariant::Again => phone_core::OnQuestion::Again {
            page: from.page(),
            action: in_question_again_action(from.action())?,
            confirm: from.confirm(),
        },
        flat::OnQuestionVariant::CancelAgain => {
            phone_core::OnQuestion::CancelAgain { page: from.page() }
        }
        flat::OnQuestionVariant::Dismiss => phone_core::OnQuestion::Dismiss { page: from.page() },
        flat::OnQuestionVariant::Recall => phone_core::OnQuestion::Recall,
        flat::OnQuestionVariant::DeleteWords => {
            phone_core::OnQuestion::DeleteWords { page: from.page() }
        }
        flat::OnQuestionVariant::WithoutNotes => phone_core::OnQuestion::WithoutNotes,
        flat::OnQuestionVariant::TryNow => phone_core::OnQuestion::TryNow,
        _ => return Err(Malformed),
    })
}

pub(crate) fn on_approval(from: flat::OnApproval<'_>) -> Result<phone_core::OnApproval, Malformed> {
    Ok(match from.variant() {
        flat::OnApprovalVariant::Tap => {
            phone_core::OnApproval::Tap(in_approval_tap(from.tap().ok_or(Malformed)?)?)
        }
        flat::OnApprovalVariant::FieldChanged => phone_core::OnApproval::FieldChanged {
            version: phone_approval::Version(from.version()),
            bytes: usize::try_from(from.bytes()).map_err(|_| Malformed)?,
        },
        flat::OnApprovalVariant::Send => phone_core::OnApproval::Send(
            in_approval_tap(from.tap().ok_or(Malformed)?)?,
            crate::shown::typed(crate::TypedSecret(phone_core::Zeroizing::new(
                from.typed().ok_or(Malformed)?.bytes().to_vec(),
            ))),
        ),
        flat::OnApprovalVariant::Pick => phone_core::OnApproval::Pick {
            version: phone_approval::Version(from.version()),
            section: from.section().ok_or(Malformed)?.into(),
            thing: from.thing().ok_or(Malformed)?.into(),
            on: from.on(),
        },
        flat::OnApprovalVariant::Allow => {
            phone_core::OnApproval::Allow(in_approval_allow(from.allow().ok_or(Malformed)?)?)
        }
        flat::OnApprovalVariant::Switch => phone_core::OnApproval::Switch {
            version: phone_approval::Version(from.version()),
            thing: from.thing().ok_or(Malformed)?.into(),
            on: from.on(),
        },
        flat::OnApprovalVariant::Length => phone_core::OnApproval::Length {
            version: phone_approval::Version(from.version()),
            length: from.length().ok_or(Malformed)?.into(),
        },
        flat::OnApprovalVariant::Worktrees => phone_core::OnApproval::Worktrees {
            version: phone_approval::Version(from.version()),
            on: from.on(),
        },
        flat::OnApprovalVariant::TextWasRead => {
            phone_core::OnApproval::TextWasRead(phone_approval::TextId(from.text()))
        }
        flat::OnApprovalVariant::RowsWereRead => {
            phone_core::OnApproval::RowsWereRead(phone_approval::RowsId(from.rows()))
        }
        flat::OnApprovalVariant::LookAgain => phone_core::OnApproval::LookAgain,
        flat::OnApprovalVariant::ChooseFolder => phone_core::OnApproval::ChooseFolder {
            version: phone_approval::Version(from.version()),
            option: from.option().ok_or(Malformed)?.into(),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_approval_tap(
    from: flat::InApprovalTap<'_>,
) -> Result<phone_approval::Tap, Malformed> {
    Ok(phone_approval::Tap {
        version: phone_approval::Version(from.version()),
        choices: phone_approval::ChoicesVersion(from.choices()),
        option: from.option().into(),
    })
}

pub(crate) fn in_approval_allow(
    from: flat::InApprovalAllow<'_>,
) -> Result<phone_approval::Allow, Malformed> {
    Ok(phone_approval::Allow {
        version: phone_approval::Version(from.version()),
        length: from.length().into(),
        things: match from.things() {
            Some(it) => it
                .iter()
                .map(|it| Ok(it.into()))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
    })
}

pub(crate) fn on_notes(from: flat::OnNotes<'_>) -> Result<phone_core::OnNotes, Malformed> {
    Ok(match from.variant() {
        flat::OnNotesVariant::Begin => phone_core::OnNotes::Begin {
            id: from.id().ok_or(Malformed)?.into(),
            kind: in_notes_writes(from.kind())?,
            on: selected(from.on().ok_or(Malformed)?)?,
            version: from.version().ok_or(Malformed)?.into(),
        },
        flat::OnNotesVariant::Kind => phone_core::OnNotes::Kind {
            note: from.note().ok_or(Malformed)?.into(),
            kind: in_notes_writes(from.kind())?,
        },
        flat::OnNotesVariant::Answer => phone_core::OnNotes::Answer {
            id: from.id().ok_or(Malformed)?.into(),
            note: from.note().ok_or(Malformed)?.into(),
        },
        flat::OnNotesVariant::Mark => phone_core::OnNotes::Mark {
            note: from.note().ok_or(Malformed)?.into(),
            mark: in_notes_marks(from.mark())?,
        },
        flat::OnNotesVariant::Typed => phone_core::OnNotes::Typed {
            field: in_notes_field(from.field().ok_or(Malformed)?)?,
            edition: from.edition(),
            text: from.text().ok_or(Malformed)?.into(),
        },
        flat::OnNotesVariant::Discard => {
            phone_core::OnNotes::Discard(in_notes_draft(from.draft().ok_or(Malformed)?)?)
        }
        flat::OnNotesVariant::SheetClosed => phone_core::OnNotes::SheetClosed,
        flat::OnNotesVariant::Saw => phone_core::OnNotes::Saw(from.note().ok_or(Malformed)?.into()),
        flat::OnNotesVariant::Send => phone_core::OnNotes::Send,
        flat::OnNotesVariant::TakeBack => {
            phone_core::OnNotes::TakeBack(from.set().ok_or(Malformed)?.into())
        }
        flat::OnNotesVariant::Delete => {
            phone_core::OnNotes::Delete(from.set().ok_or(Malformed)?.into())
        }
        flat::OnNotesVariant::TryNow => phone_core::OnNotes::TryNow,
        flat::OnNotesVariant::OpenVersion => phone_core::OnNotes::OpenVersion {
            number: from.number(),
            shows: version_shows(from.shows())?,
            line: match from.line() {
                Some(it) => Some(it),
                None => None,
            },
        },
        flat::OnNotesVariant::CloseVersion => phone_core::OnNotes::CloseVersion,
        flat::OnNotesVariant::VersionRows => phone_core::OnNotes::VersionRows {
            first: usize::try_from(from.first()).map_err(|_| Malformed)?,
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_notes_writes(from: flat::InNotesWrites) -> Result<phone_notes::Writes, Malformed> {
    Ok(match from {
        flat::InNotesWrites::Comment => phone_notes::Writes::Comment,
        flat::InNotesWrites::Question => phone_notes::Writes::Question,
        flat::InNotesWrites::Change => phone_notes::Writes::Change,
        _ => return Err(Malformed),
    })
}

pub(crate) fn selected(from: flat::Selected<'_>) -> Result<phone_core::Selected, Malformed> {
    Ok(match from.variant() {
        flat::SelectedVariant::Between => phone_core::Selected::Between(
            in_documents_spot(from.one().ok_or(Malformed)?)?,
            in_documents_spot(from.other().ok_or(Malformed)?)?,
        ),
        flat::SelectedVariant::Whole => phone_core::Selected::Whole,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_documents_spot(
    from: flat::InDocumentsSpot<'_>,
) -> Result<phone_documents::Spot, Malformed> {
    Ok(phone_documents::Spot {
        piece: in_documents_piece(from.piece())?,
        letter: from.letter(),
    })
}

pub(crate) fn in_notes_marks(from: flat::InNotesMarks) -> Result<phone_notes::Marks, Malformed> {
    Ok(match from {
        flat::InNotesMarks::Open => phone_notes::Marks::Open,
        flat::InNotesMarks::Done => phone_notes::Marks::Done,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_notes_draft(
    from: flat::InNotesDraft<'_>,
) -> Result<phone_notes::Draft, Malformed> {
    Ok(match from.variant() {
        flat::InNotesDraftVariant::Note => {
            phone_notes::Draft::Note(from.note().ok_or(Malformed)?.into())
        }
        flat::InNotesDraftVariant::Answer => {
            phone_notes::Draft::Answer(from.draft().ok_or(Malformed)?.into())
        }
        flat::InNotesDraftVariant::Mark => {
            phone_notes::Draft::Mark(from.note().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn on_document(from: flat::OnDocument<'_>) -> Result<phone_core::OnDocument, Malformed> {
    Ok(match from.variant() {
        flat::OnDocumentVariant::Rows => phone_core::OnDocument::Rows {
            text: from.text(),
            from: rows_from(from.from().ok_or(Malformed)?)?,
        },
        flat::OnDocumentVariant::MoreAbove => phone_core::OnDocument::MoreAbove {
            number: from.number(),
        },
        flat::OnDocumentVariant::MoreBelow => phone_core::OnDocument::MoreBelow {
            number: from.number(),
        },
        flat::OnDocumentVariant::LoadAll => phone_core::OnDocument::LoadAll,
        flat::OnDocumentVariant::TryAgain => phone_core::OnDocument::TryAgain,
        flat::OnDocumentVariant::ShowNewer => phone_core::OnDocument::ShowNewer,
        flat::OnDocumentVariant::ShowWeb => phone_core::OnDocument::ShowWeb,
        flat::OnDocumentVariant::RunFully => phone_core::OnDocument::RunFully,
        flat::OnDocumentVariant::Copy => phone_core::OnDocument::Copy,
        flat::OnDocumentVariant::CopyText => phone_core::OnDocument::CopyText,
        _ => return Err(Malformed),
    })
}

pub(crate) fn rows_from(from: flat::RowsFrom<'_>) -> Result<phone_core::RowsFrom, Malformed> {
    Ok(match from.variant() {
        flat::RowsFromVariant::At => phone_core::RowsFrom::At(from.row()),
        flat::RowsFromVariant::Before => phone_core::RowsFrom::Before(from.row()),
        _ => return Err(Malformed),
    })
}

pub(crate) fn on_card(from: flat::OnCard<'_>) -> Result<phone_core::OnCard, Malformed> {
    Ok(match from.variant() {
        flat::OnCardVariant::Tap => {
            phone_core::OnCard::Tap(in_devices_tap(from.tap().ok_or(Malformed)?)?)
        }
        flat::OnCardVariant::CloseField => phone_core::OnCard::CloseField,
        flat::OnCardVariant::Typed => phone_core::OnCard::Typed(
            phone_devices::Version(from.version()),
            phone_devices::Typed::new(from.text().ok_or(Malformed)?),
        ),
        flat::OnCardVariant::Confirm => {
            phone_core::OnCard::Confirm(phone_devices::Version(from.version()))
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_devices_tap(
    from: flat::InDevicesTap<'_>,
) -> Result<phone_devices::Tap, Malformed> {
    Ok(phone_devices::Tap {
        version: phone_devices::Version(from.version()),
        button: in_devices_button(from.button())?,
    })
}

pub(crate) fn in_devices_button(
    from: flat::InDevicesButton,
) -> Result<phone_devices::Button, Malformed> {
    Ok(match from {
        flat::InDevicesButton::No => phone_devices::Button::No,
        flat::InDevicesButton::Yes => phone_devices::Button::Yes,
        _ => return Err(Malformed),
    })
}

pub(crate) fn on_chat(from: flat::OnChat<'_>) -> Result<phone_core::OnChat, Malformed> {
    Ok(match from.variant() {
        flat::OnChatVariant::Sees => {
            phone_core::OnChat::Sees(in_chat_window(from.window().ok_or(Malformed)?)?)
        }
        flat::OnChatVariant::Near => phone_core::OnChat::Near {
            on_screen: match from.on_screen() {
                Some(it) => it
                    .iter()
                    .map(|it| Ok(it.into()))
                    .collect::<Result<_, Malformed>>()?,
                None => Default::default(),
            },
            beside: match from.beside() {
                Some(it) => it
                    .iter()
                    .map(|it| Ok(it.into()))
                    .collect::<Result<_, Malformed>>()?,
                None => Default::default(),
            },
        },
        flat::OnChatVariant::Folds => phone_core::OnChat::Folds {
            line: from.line().ok_or(Malformed)?.into(),
            open: from.open(),
        },
        flat::OnChatVariant::Shows => phone_core::OnChat::Shows(in_chat_level(from.level())?),
        flat::OnChatVariant::LookFor => phone_core::OnChat::LookFor {
            goal: in_chat_goal(from.goal().ok_or(Malformed)?)?,
            sent: match from.sent() {
                Some(it) => Some(it),
                None => None,
            },
        },
        flat::OnChatVariant::ToEnd => phone_core::OnChat::ToEnd,
        flat::OnChatVariant::TakesBack => {
            phone_core::OnChat::TakesBack(from.key().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_chat_window(
    from: flat::InChatWindow<'_>,
) -> Result<phone_chat::Window, Malformed> {
    Ok(phone_chat::Window {
        first: from.first().into(),
        offset: i32::try_from(from.offset()).map_err(|_| Malformed)?,
        last: from.last().into(),
        is_at_end: from.is_at_end(),
        by_hand: from.by_hand(),
    })
}

pub(crate) fn on_commands(from: flat::OnCommands<'_>) -> Result<phone_core::OnCommands, Malformed> {
    Ok(match from.variant() {
        flat::OnCommandsVariant::Field => phone_core::OnCommands::Field {
            text: from.text().ok_or(Malformed)?.into(),
            has_more: from.has_more(),
        },
        flat::OnCommandsVariant::Pick => {
            phone_core::OnCommands::Pick(in_commands_command_key(from.command().ok_or(Malformed)?)?)
        }
        flat::OnCommandsVariant::Drop => phone_core::OnCommands::Drop,
        flat::OnCommandsVariant::Set => phone_core::OnCommands::Set {
            key: from.key().ok_or(Malformed)?.into(),
            given: in_commands_given(from.given().ok_or(Malformed)?)?,
        },
        flat::OnCommandsVariant::Press => phone_core::OnCommands::Press {
            seen: phone_commands::PreviewId(from.seen()),
            held: from.held(),
        },
        flat::OnCommandsVariant::Dismiss => phone_core::OnCommands::Dismiss,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_commands_given(
    from: flat::InCommandsGiven<'_>,
) -> Result<phone_commands::Given, Malformed> {
    Ok(match from.variant() {
        flat::InCommandsGivenVariant::Text => {
            phone_commands::Given::Text(from.text().ok_or(Malformed)?.into())
        }
        flat::InCommandsGivenVariant::Choice => {
            phone_commands::Given::Choice(from.value().ok_or(Malformed)?.into())
        }
        flat::InCommandsGivenVariant::Switch => phone_commands::Given::Switch(from.is_on()),
        _ => return Err(Malformed),
    })
}

pub(crate) fn on_step(from: flat::OnStep<'_>) -> Result<phone_core::OnStep, Malformed> {
    Ok(match from.variant() {
        flat::OnStepVariant::Next => phone_core::OnStep::Next,
        flat::OnStepVariant::Before => phone_core::OnStep::Before,
        flat::OnStepVariant::Again => phone_core::OnStep::Again,
        flat::OnStepVariant::Lines => phone_core::OnStep::Lines {
            text: from.text(),
            from: rows_from(from.from().ok_or(Malformed)?)?,
        },
        flat::OnStepVariant::Follows => phone_core::OnStep::Follows(from.on()),
        flat::OnStepVariant::Copy => phone_core::OnStep::Copy(from.number()),
        flat::OnStepVariant::Share => phone_core::OnStep::Share(from.number()),
        _ => return Err(Malformed),
    })
}

pub(crate) fn on_search(from: flat::OnSearch<'_>) -> Result<phone_core::OnSearch, Malformed> {
    Ok(match from.variant() {
        flat::OnSearchVariant::Types => {
            phone_core::OnSearch::Types(from.text().ok_or(Malformed)?.into())
        }
        flat::OnSearchVariant::More => phone_core::OnSearch::More,
        flat::OnSearchVariant::Again => phone_core::OnSearch::Again,
        flat::OnSearchVariant::GoTo => {
            phone_core::OnSearch::GoTo(from.text().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn on_permissions(
    from: flat::OnPermissions<'_>,
) -> Result<phone_core::OnPermissions, Malformed> {
    Ok(match from.variant() {
        flat::OnPermissionsVariant::Look => {
            phone_core::OnPermissions::Look(permissions_form(from.form().ok_or(Malformed)?)?)
        }
        flat::OnPermissionsVariant::Press => {
            phone_core::OnPermissions::Press(from.row().ok_or(Malformed)?.into())
        }
        flat::OnPermissionsVariant::PressConfirm => phone_core::OnPermissions::PressConfirm(
            from.row().ok_or(Malformed)?.into(),
            from.computer().ok_or(Malformed)?.into(),
        ),
        flat::OnPermissionsVariant::PressConfirmAll => phone_core::OnPermissions::PressConfirmAll(
            in_permissions_holder_key(from.holder().ok_or(Malformed)?)?,
            from.computer().ok_or(Malformed)?.into(),
        ),
        flat::OnPermissionsVariant::Again => phone_core::OnPermissions::Again,
        flat::OnPermissionsVariant::Confirm => phone_core::OnPermissions::Confirm(
            phone_permissions::QuestionId(from.question()),
            match from.confirm_computer() {
                Some(it) => Some(it.into()),
                None => None,
            },
        ),
        flat::OnPermissionsVariant::Sign => {
            phone_core::OnPermissions::Sign(phone_permissions::QuestionId(from.question()))
        }
        flat::OnPermissionsVariant::Dismiss => phone_core::OnPermissions::Dismiss,
        flat::OnPermissionsVariant::PutAway => phone_core::OnPermissions::PutAway(from.said()),
        flat::OnPermissionsVariant::DismissWentBack => phone_core::OnPermissions::DismissWentBack(
            from.computer().ok_or(Malformed)?.into(),
            from.number(),
        ),
        _ => return Err(Malformed),
    })
}

pub(crate) fn on_details(from: flat::OnDetails<'_>) -> Result<phone_views::OnDetails, Malformed> {
    Ok(match from.variant() {
        flat::OnDetailsVariant::ReadAnew => phone_views::OnDetails::ReadAnew,
        flat::OnDetailsVariant::Older => phone_views::OnDetails::Older(in_details_tab(from.tab())?),
        flat::OnDetailsVariant::Choose => phone_views::OnDetails::Choose(match from.kind() {
            Some(it) => Some(in_details_work_kind(it)?),
            None => None,
        }),
        flat::OnDetailsVariant::Card => phone_views::OnDetails::Card(match from.work() {
            Some(it) => Some(in_details_work_key(it)?),
            None => None,
        }),
        flat::OnDetailsVariant::Work => {
            phone_views::OnDetails::Work(from.id().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_details_tab(from: flat::InDetailsTab) -> Result<phone_details::Tab, Malformed> {
    Ok(match from {
        flat::InDetailsTab::Work => phone_details::Tab::Work,
        flat::InDetailsTab::Asks => phone_details::Tab::Asks,
        flat::InDetailsTab::Timeline => phone_details::Tab::Timeline,
        _ => return Err(Malformed),
    })
}

pub(crate) fn on_room(from: flat::OnRoom<'_>) -> Result<phone_views::OnRoom, Malformed> {
    Ok(match from.variant() {
        flat::OnRoomVariant::Older => phone_views::OnRoom::Older(from.gap()),
        flat::OnRoomVariant::GoTo => phone_views::OnRoom::GoTo(from.post()),
        flat::OnRoomVariant::Moved => phone_views::OnRoom::Moved,
        flat::OnRoomVariant::Read => phone_views::OnRoom::Read(from.seq()),
        flat::OnRoomVariant::Near => phone_views::OnRoom::Near {
            on_screen: match from.on_screen() {
                Some(it) => it
                    .iter()
                    .map(|it| Ok(in_rooms_row_key(it)?))
                    .collect::<Result<_, Malformed>>()?,
                None => Default::default(),
            },
            beside: match from.beside() {
                Some(it) => it
                    .iter()
                    .map(|it| Ok(in_rooms_row_key(it)?))
                    .collect::<Result<_, Malformed>>()?,
                None => Default::default(),
            },
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_changes_tap(
    from: flat::InChangesTap<'_>,
) -> Result<phone_changes::Tap, Malformed> {
    Ok(match from.variant() {
        flat::InChangesTapVariant::Answer => phone_changes::Tap::Answer(
            in_changes_answer_question(from.answer_question().ok_or(Malformed)?)?,
        ),
        flat::InChangesTapVariant::Clarify => {
            phone_changes::Tap::Clarify(in_changes_clarify(from.clarify().ok_or(Malformed)?)?)
        }
        flat::InChangesTapVariant::KeepForLater => phone_changes::Tap::KeepForLater(
            in_changes_keep_for_later(from.keep_for_later().ok_or(Malformed)?)?,
        ),
        flat::InChangesTapVariant::Dismiss => {
            phone_changes::Tap::Dismiss(in_changes_dismiss(from.dismiss().ok_or(Malformed)?)?)
        }
        flat::InChangesTapVariant::Approve => {
            phone_changes::Tap::Approve(in_changes_approve(from.approve().ok_or(Malformed)?)?)
        }
        flat::InChangesTapVariant::Stop => {
            phone_changes::Tap::Stop(in_changes_stop(from.stop().ok_or(Malformed)?)?)
        }
        flat::InChangesTapVariant::SetDnd => {
            phone_changes::Tap::SetDnd(in_changes_set_dnd(from.set_dnd().ok_or(Malformed)?)?)
        }
        flat::InChangesTapVariant::ClearDnd => {
            phone_changes::Tap::ClearDnd(in_changes_clear_dnd(from.clear_dnd().ok_or(Malformed)?)?)
        }
        flat::InChangesTapVariant::CreateRoom => phone_changes::Tap::CreateRoom(
            in_changes_create_room(from.create_room().ok_or(Malformed)?)?,
        ),
        flat::InChangesTapVariant::Invite => {
            phone_changes::Tap::Invite(in_changes_invite(from.invite().ok_or(Malformed)?)?)
        }
        flat::InChangesTapVariant::Remove => {
            phone_changes::Tap::Remove(in_changes_remove(from.remove().ok_or(Malformed)?)?)
        }
        flat::InChangesTapVariant::Leave => {
            phone_changes::Tap::Leave(in_changes_leave(from.leave().ok_or(Malformed)?)?)
        }
        flat::InChangesTapVariant::EndRoom => {
            phone_changes::Tap::EndRoom(in_changes_end_room(from.end_room().ok_or(Malformed)?)?)
        }
        flat::InChangesTapVariant::AgreeToPost => phone_changes::Tap::AgreeToPost(
            in_changes_agree_to_post(from.agree_to_post().ok_or(Malformed)?)?,
        ),
        flat::InChangesTapVariant::RunCommand => phone_changes::Tap::RunCommand(
            in_changes_run_command(from.run_command().ok_or(Malformed)?)?,
        ),
        flat::InChangesTapVariant::Unmute => {
            phone_changes::Tap::Unmute(in_changes_unmute(from.unmute().ok_or(Malformed)?)?)
        }
        flat::InChangesTapVariant::Revoke => {
            phone_changes::Tap::Revoke(in_changes_revoke(from.revoke().ok_or(Malformed)?)?)
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_changes_answer_question(
    from: flat::InChangesAnswerQuestion<'_>,
) -> Result<phone_changes::AnswerQuestion, Malformed> {
    Ok(phone_changes::AnswerQuestion {
        question: from.question().into(),
        revision: from.revision(),
        answer: in_changes_answers(from.answer())?,
        photos: match from.photos() {
            Some(it) => it
                .iter()
                .map(|it| Ok(in_changes_photo(it)?))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
        notes: match from.notes() {
            Some(it) => Some(phone_changes::Notes(it.into())),
            None => None,
        },
    })
}

pub(crate) fn in_changes_answers(
    from: flat::InChangesAnswers<'_>,
) -> Result<phone_changes::Answers, Malformed> {
    Ok(match from.variant() {
        flat::InChangesAnswersVariant::One => {
            phone_changes::Answers::One(from.words().ok_or(Malformed)?.into())
        }
        flat::InChangesAnswersVariant::Proposal => phone_changes::Answers::Proposal {
            yes: from.yes(),
            reply: match from.reply() {
                Some(it) => Some(it.into()),
                None => None,
            },
        },
        flat::InChangesAnswersVariant::Form => phone_changes::Answers::Form {
            round: from.round(),
            answers: match from.answers() {
                Some(it) => it
                    .iter()
                    .map(|it| Ok(pair_of_text_and_in_changes_form_answer(it)?))
                    .collect::<Result<_, Malformed>>()?,
                None => Default::default(),
            },
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_changes_form_answer(
    from: flat::InChangesFormAnswer<'_>,
) -> Result<phone_changes::FormAnswer, Malformed> {
    Ok(match from.variant() {
        flat::InChangesFormAnswerVariant::One => {
            phone_changes::FormAnswer::One(in_changes_choice(from.choice().ok_or(Malformed)?)?)
        }
        flat::InChangesFormAnswerVariant::Several => {
            phone_changes::FormAnswer::Several(match from.choices() {
                Some(it) => it
                    .iter()
                    .map(|it| Ok(in_changes_choice(it)?))
                    .collect::<Result<_, Malformed>>()?,
                None => Default::default(),
            })
        }
        flat::InChangesFormAnswerVariant::Text => {
            phone_changes::FormAnswer::Text(from.words().ok_or(Malformed)?.into())
        }
        flat::InChangesFormAnswerVariant::Number => {
            phone_changes::FormAnswer::Number(from.number())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_changes_choice(
    from: flat::InChangesChoice<'_>,
) -> Result<phone_changes::Choice, Malformed> {
    Ok(match from.variant() {
        flat::InChangesChoiceVariant::Option => {
            phone_changes::Choice::Option(from.text().ok_or(Malformed)?.into())
        }
        flat::InChangesChoiceVariant::Own => {
            phone_changes::Choice::Own(from.words().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_changes_photo(
    from: flat::InChangesPhoto<'_>,
) -> Result<phone_changes::Photo, Malformed> {
    Ok(phone_changes::Photo {
        file: from.file().into(),
        name: from.name().into(),
    })
}

pub(crate) fn in_changes_clarify(
    from: flat::InChangesClarify<'_>,
) -> Result<phone_changes::Clarify, Malformed> {
    Ok(phone_changes::Clarify {
        question: from.question().into(),
        text: from.text().into(),
        photos: match from.photos() {
            Some(it) => it
                .iter()
                .map(|it| Ok(in_changes_photo(it)?))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
    })
}

pub(crate) fn in_changes_keep_for_later(
    from: flat::InChangesKeepForLater<'_>,
) -> Result<phone_changes::KeepForLater, Malformed> {
    Ok(phone_changes::KeepForLater {
        question: from.question().into(),
        keep: in_changes_keep(from.keep())?,
    })
}

pub(crate) fn in_changes_keep(
    from: flat::InChangesKeep<'_>,
) -> Result<phone_changes::Keep, Malformed> {
    Ok(match from.variant() {
        flat::InChangesKeepVariant::Yes => phone_changes::Keep::Yes(match from.words() {
            Some(it) => Some(it.into()),
            None => None,
        }),
        flat::InChangesKeepVariant::No => phone_changes::Keep::No,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_changes_dismiss(
    from: flat::InChangesDismiss<'_>,
) -> Result<phone_changes::Dismiss, Malformed> {
    Ok(phone_changes::Dismiss {
        question: from.question().into(),
        revision: from.revision(),
        words: match from.words() {
            Some(it) => Some(it.into()),
            None => None,
        },
    })
}

pub(crate) fn in_changes_approve(
    from: flat::InChangesApprove<'_>,
) -> Result<phone_changes::Approve, Malformed> {
    Ok(phone_changes::Approve {
        params: json(from.params())?,
    })
}

pub(crate) fn in_changes_stop(
    from: flat::InChangesStop<'_>,
) -> Result<phone_changes::Stop, Malformed> {
    Ok(phone_changes::Stop {
        harness: from.harness().into(),
        session: from.session().into(),
        run: from.run().into(),
    })
}

pub(crate) fn in_changes_set_dnd(
    from: flat::InChangesSetDnd<'_>,
) -> Result<phone_changes::SetDnd, Malformed> {
    Ok(phone_changes::SetDnd {
        whom: in_changes_whom(from.whom())?,
        until: match from.until() {
            Some(it) => Some(it),
            None => None,
        },
    })
}

pub(crate) fn in_changes_whom(
    from: flat::InChangesWhom<'_>,
) -> Result<phone_changes::Whom, Malformed> {
    Ok(match from.variant() {
        flat::InChangesWhomVariant::All => phone_changes::Whom::All,
        flat::InChangesWhomVariant::Fonso => {
            phone_changes::Whom::Fonso(from.fonso().ok_or(Malformed)?.into())
        }
        flat::InChangesWhomVariant::Asleep => {
            phone_changes::Whom::Asleep(from.text().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_changes_clear_dnd(
    from: flat::InChangesClearDnd<'_>,
) -> Result<phone_changes::ClearDnd, Malformed> {
    Ok(phone_changes::ClearDnd {
        whom: in_changes_whom(from.whom())?,
    })
}

pub(crate) fn in_changes_create_room(
    from: flat::InChangesCreateRoom<'_>,
) -> Result<phone_changes::CreateRoom, Malformed> {
    Ok(phone_changes::CreateRoom {
        title: from.title().into(),
        members: match from.members() {
            Some(it) => it
                .iter()
                .map(|it| Ok(in_changes_member(it)?))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
        open: from.open(),
    })
}

pub(crate) fn in_changes_member(
    from: flat::InChangesMember<'_>,
) -> Result<phone_changes::Member, Malformed> {
    Ok(match from.variant() {
        flat::InChangesMemberVariant::Id => {
            phone_changes::Member::Id(from.text().ok_or(Malformed)?.into())
        }
        flat::InChangesMemberVariant::Name => {
            phone_changes::Member::Name(from.text().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_changes_invite(
    from: flat::InChangesInvite<'_>,
) -> Result<phone_changes::Invite, Malformed> {
    Ok(phone_changes::Invite {
        room: from.room().into(),
        member: in_changes_member(from.member())?,
    })
}

pub(crate) fn in_changes_remove(
    from: flat::InChangesRemove<'_>,
) -> Result<phone_changes::Remove, Malformed> {
    Ok(phone_changes::Remove {
        room: from.room().into(),
        member: in_changes_member(from.member())?,
    })
}

pub(crate) fn in_changes_leave(
    from: flat::InChangesLeave<'_>,
) -> Result<phone_changes::Leave, Malformed> {
    Ok(phone_changes::Leave {
        room: from.room().into(),
    })
}

pub(crate) fn in_changes_end_room(
    from: flat::InChangesEndRoom<'_>,
) -> Result<phone_changes::EndRoom, Malformed> {
    Ok(phone_changes::EndRoom {
        room: from.room().into(),
    })
}

pub(crate) fn in_changes_agree_to_post(
    from: flat::InChangesAgreeToPost<'_>,
) -> Result<phone_changes::AgreeToPost, Malformed> {
    Ok(phone_changes::AgreeToPost {
        room: from.room().into(),
        post: from.post(),
    })
}

pub(crate) fn in_changes_run_command(
    from: flat::InChangesRunCommand<'_>,
) -> Result<phone_changes::RunCommand, Malformed> {
    Ok(phone_changes::RunCommand {
        module: from.module().into(),
        command: from.command().into(),
        subject: json(from.subject())?,
        args: json(from.args())?,
        preview: from.preview().into(),
    })
}

pub(crate) fn in_changes_unmute(
    from: flat::InChangesUnmute<'_>,
) -> Result<phone_changes::Unmute, Malformed> {
    Ok(phone_changes::Unmute { mute: from.mute() })
}

pub(crate) fn in_changes_revoke(
    from: flat::InChangesRevoke<'_>,
) -> Result<phone_changes::Revoke, Malformed> {
    Ok(phone_changes::Revoke {
        params: json(from.params())?,
    })
}

pub(crate) fn on_account(from: flat::OnAccount<'_>) -> Result<phone_core::OnAccount, Malformed> {
    Ok(match from.variant() {
        flat::OnAccountVariant::AlertTapped => phone_core::OnAccount::AlertTapped,
        flat::OnAccountVariant::AdditionTapped => phone_core::OnAccount::AdditionTapped,
        flat::OnAccountVariant::LookAgain => phone_core::OnAccount::LookAgain,
        flat::OnAccountVariant::SetUp => phone_core::OnAccount::SetUp,
        flat::OnAccountVariant::LeaveSetUp => phone_core::OnAccount::LeaveSetUp,
        flat::OnAccountVariant::CancelDeletion => phone_core::OnAccount::CancelDeletion(
            in_devices_card_id(from.deletion().ok_or(Malformed)?)?,
        ),
        flat::OnAccountVariant::Delete => {
            phone_core::OnAccount::Delete(on_deleting(from.what().ok_or(Malformed)?)?)
        }
        flat::OnAccountVariant::SetupAlertTapped => phone_core::OnAccount::SetupAlertTapped,
        flat::OnAccountVariant::SetupReturned => phone_core::OnAccount::SetupReturned {
            visit: from.visit(),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn on_deleting(from: flat::OnDeleting<'_>) -> Result<phone_core::OnDeleting, Malformed> {
    Ok(match from.variant() {
        flat::OnDeletingVariant::Open => phone_core::OnDeleting::Open,
        flat::OnDeletingVariant::Continue => phone_core::OnDeleting::Continue,
        flat::OnDeletingVariant::SignIn => {
            phone_core::OnDeleting::SignIn(in_join_sign_in_with(from.way().ok_or(Malformed)?)?)
        }
        flat::OnDeletingVariant::EnterCode => phone_core::OnDeleting::EnterCode(
            phone_join::Secret::new(from.code().ok_or(Malformed)?),
        ),
        flat::OnDeletingVariant::SendAgain => phone_core::OnDeleting::SendAgain,
        flat::OnDeletingVariant::Held => {
            phone_core::OnDeleting::Held(phone_deletion::HoldId(from.hold()))
        }
        flat::OnDeletingVariant::LookAgain => phone_core::OnDeleting::LookAgain,
        flat::OnDeletingVariant::Back => phone_core::OnDeleting::Back,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_join_sign_in_with(
    from: flat::InJoinSignInWith<'_>,
) -> Result<phone_join::SignInWith, Malformed> {
    Ok(match from.variant() {
        flat::InJoinSignInWithVariant::Email => phone_join::SignInWith::Email(
            phone_join::Address::new(from.address().ok_or(Malformed)?),
        ),
        flat::InJoinSignInWithVariant::Passkey => phone_join::SignInWith::Passkey,
        flat::InJoinSignInWithVariant::GitHub => {
            phone_join::SignInWith::GitHub(fresh_random_bytes()?)
        }
        flat::InJoinSignInWithVariant::Google => phone_join::SignInWith::Google,
        flat::InJoinSignInWithVariant::Apple => {
            phone_join::SignInWith::Apple(fresh_random_bytes()?)
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn post(from: flat::Post<'_>) -> Result<phone_core::Post, Malformed> {
    Ok(phone_core::Post {
        room: from.room().into(),
        text: from.text().into(),
        edition: from.edition(),
        urgent: from.urgent(),
        answers: match from.answers() {
            Some(it) => Some(it),
            None => None,
        },
    })
}

pub(crate) fn to_fonso(from: flat::ToFonso<'_>) -> Result<phone_core::ToFonso, Malformed> {
    Ok(phone_core::ToFonso {
        fonso: from.fonso().into(),
        text: from.text().into(),
        edition: from.edition(),
        files: match from.files() {
            Some(it) => it
                .iter()
                .map(|it| Ok(chat_outbox::FileId::new(it)))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
    })
}

pub(crate) fn on_message(from: flat::OnMessage) -> Result<phone_core::OnMessage, Malformed> {
    Ok(match from {
        flat::OnMessage::TryNow => phone_core::OnMessage::TryNow,
        flat::OnMessage::SendAgain => phone_core::OnMessage::SendAgain,
        flat::OnMessage::Edit => phone_core::OnMessage::Edit,
        flat::OnMessage::Delete => phone_core::OnMessage::Delete,
        _ => return Err(Malformed),
    })
}

pub(crate) fn dock_command(
    from: flat::DockCommand<'_>,
) -> Result<phone_views::DockCommand, Malformed> {
    Ok(match from.variant() {
        flat::DockCommandVariant::Touched => phone_views::DockCommand::Touched(from.on()),
        flat::DockCommandVariant::Passes => {
            phone_views::DockCommand::Passes(from.fonso().ok_or(Malformed)?.into())
        }
        flat::DockCommandVariant::Chosen => {
            phone_views::DockCommand::Chosen(from.fonso().ok_or(Malformed)?.into())
        }
        flat::DockCommandVariant::Filter => phone_views::DockCommand::Filter {
            value: filter_value(from.value().ok_or(Malformed)?)?,
            is_chosen: from.is_chosen(),
        },
        flat::DockCommandVariant::ClearFilter => phone_views::DockCommand::ClearFilter,
        _ => return Err(Malformed),
    })
}

pub(crate) fn on_record(from: flat::OnRecord<'_>) -> Result<phone_core::OnRecord, Malformed> {
    Ok(match from.variant() {
        flat::OnRecordVariant::Piece => phone_core::OnRecord::Piece(from.number()),
        flat::OnRecordVariant::Share => phone_core::OnRecord::Share,
        _ => return Err(Malformed),
    })
}

pub(crate) fn file_field(from: flat::FileField<'_>) -> Result<phone_core::FileField, Malformed> {
    Ok(match from.variant() {
        flat::FileFieldVariant::Draft => {
            phone_core::FileField::Draft(field(from.field().ok_or(Malformed)?)?)
        }
        flat::FileFieldVariant::Question => phone_core::FileField::Question(
            from.question().ok_or(Malformed)?.into(),
            in_question_photos_of(from.of())?,
        ),
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_question_photos_of(
    from: flat::InQuestionPhotosOf,
) -> Result<phone_question::PhotosOf, Malformed> {
    Ok(match from {
        flat::InQuestionPhotosOf::Answer => phone_question::PhotosOf::Answer,
        flat::InQuestionPhotosOf::Back => phone_question::PhotosOf::Back,
        _ => return Err(Malformed),
    })
}

pub(crate) fn to_share(from: flat::ToShare<'_>) -> Result<phone_core::ToShare, Malformed> {
    Ok(phone_core::ToShare {
        staged: from.staged(),
        note: from.note().into(),
        given: shared(from.given())?,
        to: match from.to() {
            Some(it) => it
                .iter()
                .map(|it| Ok(share_to(it)?))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
    })
}

pub(crate) fn shared(from: flat::Shared<'_>) -> Result<phone_core::Shared, Malformed> {
    Ok(phone_core::Shared {
        title: match from.title() {
            Some(it) => Some(it.into()),
            None => None,
        },
        texts: match from.texts() {
            Some(it) => it
                .iter()
                .map(|it| Ok(it.into()))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
        files: match from.files() {
            Some(it) => it
                .iter()
                .map(|it| Ok(chat_outbox::FileId::new(it)))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
    })
}

pub(crate) fn on_voice(from: flat::OnVoice<'_>) -> Result<phone_core::OnVoice, Malformed> {
    Ok(match from.variant() {
        flat::OnVoiceVariant::Begin => phone_core::OnVoice::Begin {
            recording: phone_voice::RecordingId::new(from.recording().ok_or(Malformed)?),
            field: writing_field(from.field().ok_or(Malformed)?)?,
            cursor: match from.cursor() {
                Some(it) => Some(it),
                None => None,
            },
        },
        flat::OnVoiceVariant::LetGo => phone_core::OnVoice::LetGo(phone_voice::RecordingId::new(
            from.recording().ok_or(Malformed)?,
        )),
        flat::OnVoiceVariant::CutOff => phone_core::OnVoice::CutOff(phone_voice::RecordingId::new(
            from.recording().ok_or(Malformed)?,
        )),
        flat::OnVoiceVariant::NoMicrophone => phone_core::OnVoice::NoMicrophone(
            phone_voice::RecordingId::new(from.recording().ok_or(Malformed)?),
        ),
        flat::OnVoiceVariant::IsOff => phone_core::OnVoice::IsOff(phone_voice::RecordingId::new(
            from.recording().ok_or(Malformed)?,
        )),
        flat::OnVoiceVariant::Discard => phone_core::OnVoice::Discard(
            phone_voice::RecordingId::new(from.recording().ok_or(Malformed)?),
        ),
        flat::OnVoiceVariant::Use => phone_core::OnVoice::Use(phone_voice::RecordingId::new(
            from.recording().ok_or(Malformed)?,
        )),
        _ => return Err(Malformed),
    })
}

pub(crate) fn on_call(from: flat::OnCall<'_>) -> Result<phone_core::OnCall, Malformed> {
    Ok(match from.variant() {
        flat::OnCallVariant::Begin => phone_core::OnCall::Begin {
            fonso: from.fonso().ok_or(Malformed)?.into(),
            language: match from.language() {
                Some(it) => Some(it.into()),
                None => None,
            },
        },
        flat::OnCallVariant::Agree => {
            phone_core::OnCall::Agree(from.text().ok_or(Malformed)?.into())
        }
        flat::OnCallVariant::Decline => {
            phone_core::OnCall::Decline(from.text().ok_or(Malformed)?.into())
        }
        flat::OnCallVariant::NotNow => phone_core::OnCall::NotNow,
        flat::OnCallVariant::HangUp => phone_core::OnCall::HangUp,
        flat::OnCallVariant::Mute => phone_core::OnCall::Mute(from.on()),
        flat::OnCallVariant::Resume => phone_core::OnCall::Resume,
        flat::OnCallVariant::Camera => phone_core::OnCall::Camera(from.on()),
        flat::OnCallVariant::TurnCamera => phone_core::OnCall::TurnCamera,
        flat::OnCallVariant::Close => phone_core::OnCall::Close,
        _ => return Err(Malformed),
    })
}

pub(crate) fn on_joining(from: flat::OnJoining<'_>) -> Result<phone_core::OnJoining, Malformed> {
    Ok(match from.variant() {
        flat::OnJoiningVariant::SignIn => {
            phone_core::OnJoining::SignIn(in_join_sign_in_with(from.way().ok_or(Malformed)?)?)
        }
        flat::OnJoiningVariant::SecondAccount => {
            phone_core::OnJoining::SecondAccount(fresh_random_bytes()?)
        }
        flat::OnJoiningVariant::EnterCode => {
            phone_core::OnJoining::EnterCode(phone_join::Secret::new(from.code().ok_or(Malformed)?))
        }
        flat::OnJoiningVariant::SendAgain => phone_core::OnJoining::SendAgain,
        flat::OnJoiningVariant::TryAgain => phone_core::OnJoining::TryAgain,
        flat::OnJoiningVariant::StopWaiting => phone_core::OnJoining::StopWaiting,
        flat::OnJoiningVariant::Scanned => {
            phone_core::OnJoining::Scanned(phone_join::Secret::new(from.text().ok_or(Malformed)?))
        }
        flat::OnJoiningVariant::PairItToo => phone_core::OnJoining::PairItToo,
        flat::OnJoiningVariant::Accepted => phone_core::OnJoining::Accepted(from.yes()),
        flat::OnJoiningVariant::Confirm => {
            phone_core::OnJoining::Confirm(from.computer().ok_or(Malformed)?.into())
        }
        flat::OnJoiningVariant::Compared => phone_core::OnJoining::Compared {
            code: from.code().ok_or(Malformed)?.into(),
            same: from.same(),
        },
        flat::OnJoiningVariant::Stop => phone_core::OnJoining::Stop,
        flat::OnJoiningVariant::LookAgain => {
            phone_core::OnJoining::LookAgain(from.computer().ok_or(Malformed)?.into())
        }
        flat::OnJoiningVariant::Rename => {
            phone_core::OnJoining::Rename(from.name().ok_or(Malformed)?.into())
        }
        flat::OnJoiningVariant::AcceptOffer => phone_core::OnJoining::AcceptOffer {
            offer: phone_join::OfferId(from.offer()),
            computers: match from.computers() {
                Some(it) => it
                    .iter()
                    .map(|it| Ok(it.into()))
                    .collect::<Result<_, Malformed>>()?,
                None => Default::default(),
            },
        },
        flat::OnJoiningVariant::CloseOffer => {
            phone_core::OnJoining::CloseOffer(phone_join::OfferId(from.offer()))
        }
        flat::OnJoiningVariant::Close => phone_core::OnJoining::Close,
        flat::OnJoiningVariant::Returned => phone_core::OnJoining::Returned(
            phone_join::Secret::new(from.address().ok_or(Malformed)?),
        ),
        _ => return Err(Malformed),
    })
}

pub(crate) fn on_leaving(from: flat::OnLeaving<'_>) -> Result<phone_core::OnLeaving, Malformed> {
    Ok(match from.variant() {
        flat::OnLeavingVariant::Ask => phone_core::OnLeaving::Ask,
        flat::OnLeavingVariant::Yes => phone_core::OnLeaving::Yes,
        flat::OnLeavingVariant::Anyway => phone_core::OnLeaving::Anyway(from.review()),
        flat::OnLeavingVariant::Keep => phone_core::OnLeaving::Keep,
        _ => return Err(Malformed),
    })
}

pub(crate) fn on_removal(from: flat::OnRemoval<'_>) -> Result<phone_core::OnRemoval, Malformed> {
    Ok(match from.variant() {
        flat::OnRemovalVariant::SeesTheLine => phone_core::OnRemoval::SeesTheLine,
        flat::OnRemovalVariant::Open => phone_core::OnRemoval::Open(from.number()),
        flat::OnRemovalVariant::Dismiss => {
            phone_core::OnRemoval::Dismiss(in_devices_sheet(from.sheet().ok_or(Malformed)?)?)
        }
        flat::OnRemovalVariant::Remove => phone_core::OnRemoval::Remove(
            in_devices_displayed_actions(from.displayed_actions().ok_or(Malformed)?)?,
        ),
        flat::OnRemovalVariant::TryAgain => phone_core::OnRemoval::TryAgain(
            in_devices_displayed_actions(from.displayed_actions().ok_or(Malformed)?)?,
        ),
        flat::OnRemovalVariant::Done => phone_core::OnRemoval::Done(in_devices_displayed_actions(
            from.displayed_actions().ok_or(Malformed)?,
        )?),
        flat::OnRemovalVariant::OpenTheList => phone_core::OnRemoval::OpenTheList(
            in_devices_displayed_actions(from.displayed_actions().ok_or(Malformed)?)?,
        ),
        flat::OnRemovalVariant::OtherConnection => phone_core::OnRemoval::OtherConnection(
            in_devices_displayed_actions(from.displayed_actions().ok_or(Malformed)?)?,
            from.number(),
        ),
        flat::OnRemovalVariant::List => phone_core::OnRemoval::List(from.number()),
        _ => return Err(Malformed),
    })
}

pub(crate) fn on_adding(from: flat::OnAdding<'_>) -> Result<phone_core::OnAdding, Malformed> {
    Ok(match from.variant() {
        flat::OnAddingVariant::Open => phone_core::OnAdding::Open {
            camera: from.camera(),
            countries: match from.countries() {
                Some(it) => it
                    .iter()
                    .map(|it| Ok(country(it)?))
                    .collect::<Result<_, Malformed>>()?,
                None => Default::default(),
            },
        },
        flat::OnAddingVariant::OpenPending => {
            phone_core::OnAdding::OpenPending { life: from.life() }
        }
        flat::OnAddingVariant::Shown => phone_core::OnAdding::Shown {
            life: from.life(),
            removal_drawn: from.removal_drawn(),
        },
        flat::OnAddingVariant::Scanned => phone_core::OnAdding::Scanned {
            life: from.life(),
            text: phone_join::Secret::new(from.text().ok_or(Malformed)?),
        },
        flat::OnAddingVariant::Typed => phone_core::OnAdding::Typed {
            life: from.life(),
            text: phone_join::Secret::new(from.text().ok_or(Malformed)?),
        },
        flat::OnAddingVariant::Camera => phone_core::OnAdding::Camera {
            life: from.life(),
            allowed: from.allowed(),
        },
        flat::OnAddingVariant::Press => phone_core::OnAdding::Press {
            life: from.life(),
            button: from.button(),
        },
        flat::OnAddingVariant::Close => phone_core::OnAdding::Close { life: from.life() },
        _ => return Err(Malformed),
    })
}

pub(crate) fn country(from: flat::Country<'_>) -> Result<phone_core::Country, Malformed> {
    Ok(phone_core::Country {
        code: from.code().into(),
        name: from.name().into(),
    })
}

pub(crate) fn on_feature(from: flat::OnFeature<'_>) -> Result<crate::OnFeature, Malformed> {
    Ok(match from.variant() {
        flat::OnFeatureVariant::Open => {
            crate::OnFeature::Open(in_features_open(from.page().ok_or(Malformed)?)?)
        }
        flat::OnFeatureVariant::Waits => {
            crate::OnFeature::Waits(waits_key(from.waits().ok_or(Malformed)?)?)
        }
        flat::OnFeatureVariant::Input => crate::OnFeature::Input(
            from.input_page(),
            in_features_input(from.input().ok_or(Malformed)?)?,
        ),
        flat::OnFeatureVariant::Close => crate::OnFeature::Close(from.close_page()),
        flat::OnFeatureVariant::OnTop => crate::OnFeature::OnTop(match from.on_top_page() {
            Some(it) => Some(it),
            None => None,
        }),
        flat::OnFeatureVariant::Restored => crate::OnFeature::Restored,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_input(
    from: flat::InFeaturesInput<'_>,
) -> Result<phone_all::Input, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesInputVariant::Programs => phone_all::Input::Programs(
            in_features_on_programs(from.on_programs().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesInputVariant::Run => {
            phone_all::Input::Run(in_features_on_run(from.on_run().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::Budgets => {
            phone_all::Input::Budgets(in_features_on_budgets(from.on_budgets().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::SignIns => phone_all::Input::SignIns(
            in_features_on_sign_ins(from.on_sign_ins().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesInputVariant::Secrets => {
            phone_all::Input::Secrets(in_features_on_secrets(from.on_secrets().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::Shells => {
            phone_all::Input::Shells(in_features_on_shells(from.on_shells().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::Verify => {
            phone_all::Input::Verify(in_features_on_verify(from.on_verify().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::Folders => {
            phone_all::Input::Folders(in_features_on_folders(from.on_folders().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::History => {
            phone_all::Input::History(in_features_on_history(from.on_history().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::Profile => {
            phone_all::Input::Profile(in_features_on_profile(from.on_profile().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::Reach => {
            phone_all::Input::Reach(in_features_on_reach(from.on_reach().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::Hiring => {
            phone_all::Input::Hiring(in_features_on_hiring(from.on_hiring().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::Setup => {
            phone_all::Input::Setup(in_features_on_setup(from.on_setup().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::Journey => {
            phone_all::Input::Journey(in_features_on_journey(from.on_journey().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::Automations => phone_all::Input::Automations(
            in_features_on_automations(from.on_automations().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesInputVariant::Project => {
            phone_all::Input::Project(in_features_on_project(from.on_project().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::Makeup => {
            phone_all::Input::Makeup(in_features_on_makeup(from.on_makeup().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::MakeupPreview => phone_all::Input::MakeupPreview(
            in_features_on_makeup_preview(from.on_makeup_preview().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesInputVariant::Context => {
            phone_all::Input::Context(in_features_on_context(from.on_context())?)
        }
        flat::InFeaturesInputVariant::Notices => {
            phone_all::Input::Notices(in_notices_does(from.does().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::Quotas => {
            phone_all::Input::Quotas(in_features_on_quotas(from.on_quotas().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::Panel => {
            phone_all::Input::Panel(in_panel_on_panel(from.on_panel().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::Catalog => {
            phone_all::Input::Catalog(in_features_on_catalog(from.on_catalog().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::Connections => phone_all::Input::Connections(
            in_features_on_connections(from.on_connections().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesInputVariant::Recovery => phone_all::Input::Recovery(
            in_features_on_recovery(from.on_recovery().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesInputVariant::Threads => {
            phone_all::Input::Threads(in_threads_on_thread(from.on_thread().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::Artifacts => phone_all::Input::Artifacts(
            in_features_on_artifacts(from.on_artifacts().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesInputVariant::Members => {
            phone_all::Input::Members(in_members_did(from.did().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::Worker => {
            phone_all::Input::Worker(in_features_on_worker(from.on_worker().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::Restore => {
            phone_all::Input::Restore(in_features_on_restore(from.on_restore().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::ComputerDevices => phone_all::Input::ComputerDevices(
            in_features_on_computer_devices(from.on_computer_devices().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesInputVariant::Mail => {
            phone_all::Input::Mail(in_mail_on_mail(from.on_mail().ok_or(Malformed)?)?)
        }
        flat::InFeaturesInputVariant::AllComputers => phone_all::Input::AllComputers(
            in_features_on_all_computers(from.on_all_computers().ok_or(Malformed)?)?,
        ),
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_programs(
    from: flat::InFeaturesOnPrograms<'_>,
) -> Result<phone_all::OnPrograms, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnProgramsVariant::Refused => phone_all::OnPrograms::Refused(
            in_features_refused_message(from.refused_message().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesOnProgramsVariant::CardGone => phone_all::OnPrograms::CardGone(
            phone_programs::CardId(from.card().ok_or(Malformed)?.into()),
        ),
        flat::InFeaturesOnProgramsVariant::InSight => {
            phone_all::OnPrograms::InSight(match from.list() {
                Some(it) => it
                    .iter()
                    .map(|it| Ok(in_programs_shown(it)?))
                    .collect::<Result<_, Malformed>>()?,
                None => Default::default(),
            })
        }
        flat::InFeaturesOnProgramsVariant::LookAgain => phone_all::OnPrograms::LookAgain,
        flat::InFeaturesOnProgramsVariant::OpenSheet => phone_all::OnPrograms::OpenSheet(
            from.computer().ok_or(Malformed)?.into(),
            in_programs_program(from.program().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesOnProgramsVariant::Press => phone_all::OnPrograms::Press(
            phone_programs::PageId(from.page()),
            in_programs_button(from.button())?,
        ),
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_run(
    from: flat::InFeaturesOnRun<'_>,
) -> Result<phone_all::OnRun, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnRunVariant::Finger => phone_all::OnRun::Finger(from.on()),
        flat::InFeaturesOnRunVariant::TextSize => {
            phone_all::OnRun::TextSize(u16::try_from(from.percent()).map_err(|_| Malformed)?)
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_budgets(
    from: flat::InFeaturesOnBudgets<'_>,
) -> Result<phone_all::OnBudgets, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnBudgetsVariant::Read => phone_all::OnBudgets::Read,
        flat::InFeaturesOnBudgetsVariant::Unfold => {
            phone_all::OnBudgets::Unfold(in_budgets_short_list(from.short_list())?, from.on())
        }
        flat::InFeaturesOnBudgetsVariant::CheckFonso => {
            phone_all::OnBudgets::CheckFonso(match from.fonso() {
                Some(it) => Some(it.into()),
                None => None,
            })
        }
        flat::InFeaturesOnBudgetsVariant::CheckProject => {
            phone_all::OnBudgets::CheckProject(match from.project() {
                Some(it) => Some(it.into()),
                None => None,
            })
        }
        flat::InFeaturesOnBudgetsVariant::OpenApproval => phone_all::OnBudgets::OpenApproval(
            from.computer().ok_or(Malformed)?.into(),
            from.approval().ok_or(Malformed)?.into(),
        ),
        flat::InFeaturesOnBudgetsVariant::OpenSignIn => phone_all::OnBudgets::OpenSignIn {
            computer: from.computer().ok_or(Malformed)?.into(),
            id: from.id().ok_or(Malformed)?.into(),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_sign_ins(
    from: flat::InFeaturesOnSignIns<'_>,
) -> Result<phone_all::OnSignIns, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnSignInsVariant::Read => phone_all::OnSignIns::Read,
        flat::InFeaturesOnSignInsVariant::RetryVault => {
            phone_all::OnSignIns::RetryVault(from.computer().ok_or(Malformed)?.into())
        }
        flat::InFeaturesOnSignInsVariant::Search => {
            phone_all::OnSignIns::Search(from.text().ok_or(Malformed)?.into())
        }
        flat::InFeaturesOnSignInsVariant::Goes => phone_all::OnSignIns::Goes(
            in_features_sign_ins_at(from.sign_ins_at().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesOnSignInsVariant::Does => phone_all::OnSignIns::Does(
            in_signins_seen(from.seen().ok_or(Malformed)?)?,
            in_signins_action(from.action().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesOnSignInsVariant::OpenPlans => {
            phone_all::OnSignIns::OpenPlans(in_signins_seen(from.seen().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnSignInsVariant::OpenCost => {
            phone_all::OnSignIns::OpenCost(in_signins_seen(from.seen().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnSignInsVariant::OpenVersions => {
            phone_all::OnSignIns::OpenVersions(in_signins_seen(from.seen().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnSignInsVariant::CloseSheet => phone_all::OnSignIns::CloseSheet,
        flat::InFeaturesOnSignInsVariant::ChoosePlan => phone_all::OnSignIns::ChoosePlan(
            phone_signins::SheetId(from.sheet()),
            match from.plan() {
                Some(it) => Some(it.into()),
                None => None,
            },
        ),
        flat::InFeaturesOnSignInsVariant::ChooseCost => phone_all::OnSignIns::ChooseCost(
            phone_signins::SheetId(from.sheet()),
            in_signins_cost(from.cost())?,
        ),
        flat::InFeaturesOnSignInsVariant::ChooseVersion => phone_all::OnSignIns::ChooseVersion(
            phone_signins::SheetId(from.sheet()),
            from.version().ok_or(Malformed)?.into(),
        ),
        flat::InFeaturesOnSignInsVariant::OpenService => phone_all::OnSignIns::OpenService {
            key: in_connections_connection_key(from.key().ok_or(Malformed)?)?,
            seen: phone_connections::Seen(
                from.open_service_seen()
                    .ok_or(Malformed)?
                    .bytes()
                    .try_into()
                    .map_err(|_| Malformed)?,
            ),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_secrets(
    from: flat::InFeaturesOnSecrets<'_>,
) -> Result<phone_all::OnSecrets, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnSecretsVariant::Read => phone_all::OnSecrets::Read,
        flat::InFeaturesOnSecretsVariant::RetryVault => {
            phone_all::OnSecrets::RetryVault(from.computer().ok_or(Malformed)?.into())
        }
        flat::InFeaturesOnSecretsVariant::Search => {
            phone_all::OnSecrets::Search(from.text().ok_or(Malformed)?.into())
        }
        flat::InFeaturesOnSecretsVariant::PutAway => phone_all::OnSecrets::PutAway(from.number()),
        flat::InFeaturesOnSecretsVariant::Revoke => {
            phone_all::OnSecrets::Revoke(in_secrets_row_key(from.row().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnSecretsVariant::RevokeReported => phone_all::OnSecrets::RevokeReported(
            in_secrets_report_key(from.report().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesOnSecretsVariant::Delete => {
            phone_all::OnSecrets::Delete(in_secrets_card_key(from.card().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnSecretsVariant::DeleteElsewhere => phone_all::OnSecrets::DeleteElsewhere(
            in_secrets_elsewhere_key(from.key().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesOnSecretsVariant::Keep => {
            phone_all::OnSecrets::Keep(in_secrets_card_key(from.card().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnSecretsVariant::KeepOn => phone_all::OnSecrets::KeepOn(
            in_secrets_card_key(from.card().ok_or(Malformed)?)?,
            from.computer().ok_or(Malformed)?.into(),
        ),
        flat::InFeaturesOnSecretsVariant::Pick => phone_all::OnSecrets::Pick(
            phone_secrets::SheetId(from.sheet()),
            from.computer().ok_or(Malformed)?.into(),
        ),
        flat::InFeaturesOnSecretsVariant::KeepPicked => phone_all::OnSecrets::KeepPicked(
            phone_secrets::SheetId(from.sheet()),
            from.computer().ok_or(Malformed)?.into(),
        ),
        flat::InFeaturesOnSecretsVariant::Share => {
            phone_all::OnSecrets::Share(in_secrets_card_key(from.card().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnSecretsVariant::Edit => {
            phone_all::OnSecrets::Edit(in_secrets_card_key(from.card().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnSecretsVariant::OnEdit => phone_all::OnSecrets::OnEdit(
            in_secrets_seen_edit(from.seen_edit().ok_or(Malformed)?)?,
            in_secrets_on_edit(from.on_edit().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesOnSecretsVariant::Add => phone_all::OnSecrets::Add,
        flat::InFeaturesOnSecretsVariant::Confirm => {
            phone_all::OnSecrets::Confirm(phone_secrets::SheetId(from.sheet()))
        }
        flat::InFeaturesOnSecretsVariant::Dismiss => {
            phone_all::OnSecrets::Dismiss(phone_secrets::SheetId(from.sheet()))
        }
        flat::InFeaturesOnSecretsVariant::Edits => phone_all::OnSecrets::Edits(
            phone_secrets::SheetId(from.sheet()),
            in_secrets_edit(from.edit().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesOnSecretsVariant::Types => phone_all::OnSecrets::Types(
            phone_secrets::SheetId(from.sheet()),
            in_secrets_field(from.field().ok_or(Malformed)?)?,
            crate::shown::typed(crate::TypedSecret(phone_core::Zeroizing::new(
                from.typed().ok_or(Malformed)?.bytes().to_vec(),
            ))),
        ),
        flat::InFeaturesOnSecretsVariant::Save => {
            phone_all::OnSecrets::Save(phone_secrets::SheetId(from.sheet()))
        }
        flat::InFeaturesOnSecretsVariant::TryAgain => phone_all::OnSecrets::TryAgain(
            phone_secrets::SavingId(from.saving().ok_or(Malformed)?.into()),
        ),
        flat::InFeaturesOnSecretsVariant::StartOver => phone_all::OnSecrets::StartOver(
            phone_secrets::SavingId(from.saving().ok_or(Malformed)?.into()),
        ),
        flat::InFeaturesOnSecretsVariant::AskAgain => {
            phone_all::OnSecrets::AskAgain(phone_secrets::SheetId(from.sheet()))
        }
        flat::InFeaturesOnSecretsVariant::GetKey => {
            phone_all::OnSecrets::GetKey(phone_secrets::SheetId(from.sheet()))
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_secrets_on_edit(
    from: flat::InSecretsOnEdit<'_>,
) -> Result<phone_secrets::OnEdit, Malformed> {
    Ok(match from.variant() {
        flat::InSecretsOnEditVariant::Website => phone_secrets::OnEdit::Website(
            phone_secrets::FieldId(from.field()),
            from.text().ok_or(Malformed)?.into(),
        ),
        flat::InSecretsOnEditVariant::Left => {
            phone_secrets::OnEdit::Left(phone_secrets::FieldId(from.field()))
        }
        flat::InSecretsOnEditVariant::Add => phone_secrets::OnEdit::Add,
        flat::InSecretsOnEditVariant::Remove => {
            phone_secrets::OnEdit::Remove(phone_secrets::FieldId(from.field()))
        }
        flat::InSecretsOnEditVariant::CancelWebsites => phone_secrets::OnEdit::CancelWebsites,
        flat::InSecretsOnEditVariant::Replace => phone_secrets::OnEdit::Replace,
        flat::InSecretsOnEditVariant::CancelReplace => phone_secrets::OnEdit::CancelReplace,
        flat::InSecretsOnEditVariant::SaveWebsites => phone_secrets::OnEdit::SaveWebsites,
        flat::InSecretsOnEditVariant::ReplaceKey => phone_secrets::OnEdit::ReplaceKey,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_secrets_edit(
    from: flat::InSecretsEdit<'_>,
) -> Result<phone_secrets::Edit, Malformed> {
    Ok(match from.variant() {
        flat::InSecretsEditVariant::Kind => {
            phone_secrets::Edit::Kind(in_secrets_secret_kind(from.secret_kind())?)
        }
        flat::InSecretsEditVariant::Name => {
            phone_secrets::Edit::Name(from.text().ok_or(Malformed)?.into())
        }
        flat::InSecretsEditVariant::Address => phone_secrets::Edit::Address(
            usize::try_from(from.number()).map_err(|_| Malformed)?,
            from.text().ok_or(Malformed)?.into(),
        ),
        flat::InSecretsEditVariant::Path => phone_secrets::Edit::Path(
            usize::try_from(from.number()).map_err(|_| Malformed)?,
            from.text().ok_or(Malformed)?.into(),
        ),
        flat::InSecretsEditVariant::LeftAddress => {
            phone_secrets::Edit::LeftAddress(usize::try_from(from.number()).map_err(|_| Malformed)?)
        }
        flat::InSecretsEditVariant::AddAddress => phone_secrets::Edit::AddAddress,
        flat::InSecretsEditVariant::RemoveAddress => phone_secrets::Edit::RemoveAddress(
            usize::try_from(from.number()).map_err(|_| Malformed)?,
        ),
        flat::InSecretsEditVariant::Place => {
            phone_secrets::Edit::Place(in_secrets_place_kind(from.place_kind())?)
        }
        flat::InSecretsEditVariant::PlaceName => {
            phone_secrets::Edit::PlaceName(from.text().ok_or(Malformed)?.into())
        }
        flat::InSecretsEditVariant::Site => phone_secrets::Edit::Site(
            usize::try_from(from.number()).map_err(|_| Malformed)?,
            from.text().ok_or(Malformed)?.into(),
        ),
        flat::InSecretsEditVariant::LeftSite => {
            phone_secrets::Edit::LeftSite(usize::try_from(from.number()).map_err(|_| Malformed)?)
        }
        flat::InSecretsEditVariant::AddSite => phone_secrets::Edit::AddSite,
        flat::InSecretsEditVariant::RemoveSite => {
            phone_secrets::Edit::RemoveSite(usize::try_from(from.number()).map_err(|_| Malformed)?)
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_shells(
    from: flat::InFeaturesOnShells<'_>,
) -> Result<phone_all::shells::OnShells, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnShellsVariant::InFront => phone_all::shells::OnShells::InFront(from.on()),
        flat::InFeaturesOnShellsVariant::Choose => {
            phone_all::shells::OnShells::Choose(in_shells_choice(from.choice())?)
        }
        flat::InFeaturesOnShellsVariant::Open => {
            phone_all::shells::OnShells::Open(from.command().ok_or(Malformed)?.into())
        }
        flat::InFeaturesOnShellsVariant::Close => phone_all::shells::OnShells::Close,
        flat::InFeaturesOnShellsVariant::Stop => phone_all::shells::OnShells::Stop,
        flat::InFeaturesOnShellsVariant::LookAt => {
            phone_all::shells::OnShells::LookAt(in_features_part(from.part().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnShellsVariant::Copy => phone_all::shells::OnShells::Copy,
        flat::InFeaturesOnShellsVariant::Share => phone_all::shells::OnShells::Share,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_verify(
    from: flat::InFeaturesOnVerify<'_>,
) -> Result<phone_all::verify::OnVerify, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnVerifyVariant::Touch => phone_all::verify::OnVerify::Touch(
            phone_verify::SheetId(from.sheet()),
            in_verify_touch(from.touch())?,
        ),
        flat::InFeaturesOnVerifyVariant::WasRead => {
            phone_all::verify::OnVerify::WasRead(phone_verify::SheetId(from.sheet()))
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_verify_touch(from: flat::InVerifyTouch) -> Result<phone_verify::Touch, Malformed> {
    Ok(match from {
        flat::InVerifyTouch::Approve => phone_verify::Touch::Approve,
        flat::InVerifyTouch::Decline => phone_verify::Touch::Decline,
        flat::InVerifyTouch::Close => phone_verify::Touch::Close,
        flat::InVerifyTouch::Back => phone_verify::Touch::Back,
        flat::InVerifyTouch::Beside => phone_verify::Touch::Beside,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_folders(
    from: flat::InFeaturesOnFolders<'_>,
) -> Result<phone_all::OnFolders, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnFoldersVariant::Look => phone_all::OnFolders::Look,
        flat::InFeaturesOnFoldersVariant::Press => {
            phone_all::OnFolders::Press(phone_folders::RowKey::from(from.row().ok_or(Malformed)?))
        }
        flat::InFeaturesOnFoldersVariant::Approve => {
            phone_all::OnFolders::Approve(phone_folders::SheetId(from.sheet()))
        }
        flat::InFeaturesOnFoldersVariant::Dismiss => phone_all::OnFolders::Dismiss,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_history(
    from: flat::InFeaturesOnHistory<'_>,
) -> Result<phone_all::OnHistory, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnHistoryVariant::Refresh => phone_all::OnHistory::Refresh,
        flat::InFeaturesOnHistoryVariant::More => phone_all::OnHistory::More,
        flat::InFeaturesOnHistoryVariant::ChooseBy => {
            phone_all::OnHistory::ChooseBy(in_history_whose(from.whose())?)
        }
        flat::InFeaturesOnHistoryVariant::ChooseFonso => {
            phone_all::OnHistory::ChooseFonso(match from.fonso() {
                Some(it) => Some(it.into()),
                None => None,
            })
        }
        flat::InFeaturesOnHistoryVariant::ShowAll => phone_all::OnHistory::ShowAll,
        flat::InFeaturesOnHistoryVariant::Open => {
            phone_all::OnHistory::Open(from.row().ok_or(Malformed)?.into())
        }
        flat::InFeaturesOnHistoryVariant::Close => phone_all::OnHistory::Close,
        flat::InFeaturesOnHistoryVariant::PressDelete => {
            phone_all::OnHistory::PressDelete(from.computer().ok_or(Malformed)?.into())
        }
        flat::InFeaturesOnHistoryVariant::Delete => {
            phone_all::OnHistory::Delete(phone_history::QuestionId(from.question()))
        }
        flat::InFeaturesOnHistoryVariant::Dismiss => phone_all::OnHistory::Dismiss,
        flat::InFeaturesOnHistoryVariant::PutAway => {
            phone_all::OnHistory::PutAway(from.computer().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_profile(
    from: flat::InFeaturesOnProfile<'_>,
) -> Result<phone_all::OnProfile, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnProfileVariant::ShowsKnown => phone_all::OnProfile::ShowsKnown(from.on()),
        flat::InFeaturesOnProfileVariant::Save => {
            phone_all::OnProfile::Save(in_profile_change(from.change().ok_or(Malformed)?)?)
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_profile_change(
    from: flat::InProfileChange<'_>,
) -> Result<phone_profile::Change, Malformed> {
    Ok(match from.variant() {
        flat::InProfileChangeVariant::Name => {
            phone_profile::Change::Name(from.text().ok_or(Malformed)?.into())
        }
        flat::InProfileChangeVariant::Called => {
            phone_profile::Change::Called(from.text().ok_or(Malformed)?.into())
        }
        flat::InProfileChangeVariant::Pronouns => {
            phone_profile::Change::Pronouns(from.text().ok_or(Malformed)?.into())
        }
        flat::InProfileChangeVariant::Technical => {
            phone_profile::Change::Technical(in_profile_technical(from.technical())?)
        }
        flat::InProfileChangeVariant::ReplyLength => {
            phone_profile::Change::ReplyLength(in_profile_reply_length(from.reply_length())?)
        }
        flat::InProfileChangeVariant::TimeZone => {
            phone_profile::Change::TimeZone(match from.time_zone_text() {
                Some(it) => Some(it.into()),
                None => None,
            })
        }
        flat::InProfileChangeVariant::Knows => phone_profile::Change::Knows(
            in_profile_scope(from.scope().ok_or(Malformed)?)?,
            from.text().ok_or(Malformed)?.into(),
        ),
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_reach(
    from: flat::InFeaturesOnReach<'_>,
) -> Result<phone_all::OnReach, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnReachVariant::GoTo => {
            phone_all::OnReach::GoTo(in_features_reach_at(from.reach_at().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnReachVariant::Look => phone_all::OnReach::Look,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_hiring(
    from: flat::InFeaturesOnHiring<'_>,
) -> Result<phone_all::OnHiring, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnHiringVariant::Look => phone_all::OnHiring::Look(match from.picker() {
            Some(it) => Some(in_features_picker(it)?),
            None => None,
        }),
        flat::InFeaturesOnHiringVariant::Search => phone_all::OnHiring::Search {
            text: from.text().ok_or(Malformed)?.into(),
        },
        flat::InFeaturesOnHiringVariant::Project => phone_all::OnHiring::Project {
            id: from.id().ok_or(Malformed)?.into(),
        },
        flat::InFeaturesOnHiringVariant::Workspace => phone_all::OnHiring::Workspace {
            id: match from.workspace_id() {
                Some(it) => Some(it.into()),
                None => None,
            },
        },
        flat::InFeaturesOnHiringVariant::WorkspaceHead => phone_all::OnHiring::WorkspaceHead {
            id: from.id().ok_or(Malformed)?.into(),
        },
        flat::InFeaturesOnHiringVariant::Make => {
            phone_all::OnHiring::Make(in_features_place_to_make(from.value().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnHiringVariant::Computer => phone_all::OnHiring::Computer {
            key: from.key().ok_or(Malformed)?.into(),
        },
        flat::InFeaturesOnHiringVariant::Typed => phone_all::OnHiring::Typed {
            field: in_hiring_field(from.field())?,
            number: from.number(),
            text: phone_hiring::Words::from(from.text().ok_or(Malformed)?),
        },
        flat::InFeaturesOnHiringVariant::Persona => phone_all::OnHiring::Persona {
            id: from.id().ok_or(Malformed)?.into(),
        },
        flat::InFeaturesOnHiringVariant::ProposedPersona => phone_all::OnHiring::ProposedPersona,
        flat::InFeaturesOnHiringVariant::ReportsTo => {
            phone_all::OnHiring::ReportsTo(match from.fonso() {
                Some(it) => Some(it.into()),
                None => None,
            })
        }
        flat::InFeaturesOnHiringVariant::Runner => phone_all::OnHiring::Runner {
            id: from.id().ok_or(Malformed)?.into(),
        },
        flat::InFeaturesOnHiringVariant::Model => phone_all::OnHiring::Model {
            provider: from.provider().ok_or(Malformed)?.into(),
            model: from.model().ok_or(Malformed)?.into(),
        },
        flat::InFeaturesOnHiringVariant::Another => phone_all::OnHiring::Another,
        flat::InFeaturesOnHiringVariant::Looks => phone_all::OnHiring::Looks { open: from.open() },
        flat::InFeaturesOnHiringVariant::Kind => phone_all::OnHiring::Kind {
            kind: from.kind().ok_or(Malformed)?.into(),
        },
        flat::InFeaturesOnHiringVariant::Hire => phone_all::OnHiring::Hire { page: from.page() },
        flat::InFeaturesOnHiringVariant::TryAgain => phone_all::OnHiring::TryAgain,
        flat::InFeaturesOnHiringVariant::Back => phone_all::OnHiring::Back,
        flat::InFeaturesOnHiringVariant::Seen => phone_all::OnHiring::Seen,
        flat::InFeaturesOnHiringVariant::TryAgainOf => phone_all::OnHiring::TryAgainOf {
            key: from.key().ok_or(Malformed)?.into(),
        },
        flat::InFeaturesOnHiringVariant::SeenOf => phone_all::OnHiring::SeenOf {
            key: from.key().ok_or(Malformed)?.into(),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_hiring_field(from: flat::InHiringField) -> Result<phone_hiring::Field, Malformed> {
    Ok(match from {
        flat::InHiringField::Purpose => phone_hiring::Field::Purpose,
        flat::InHiringField::Name => phone_hiring::Field::Name,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_setup(
    from: flat::InFeaturesOnSetup<'_>,
) -> Result<phone_all::OnSetup, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnSetupVariant::Turn => {
            phone_all::OnSetup::Turn(in_setup_place(from.place())?)
        }
        flat::InFeaturesOnSetupVariant::Zone => {
            phone_all::OnSetup::Zone(in_setup_zone(from.zone().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnSetupVariant::ReadAnew => phone_all::OnSetup::ReadAnew,
        flat::InFeaturesOnSetupVariant::OpenPlan => phone_all::OnSetup::OpenPlan,
        flat::InFeaturesOnSetupVariant::ClosePlan => phone_all::OnSetup::ClosePlan,
        flat::InFeaturesOnSetupVariant::Apply => phone_all::OnSetup::Apply {
            generation: from.generation(),
            button: in_setup_apply_button(from.button())?,
        },
        flat::InFeaturesOnSetupVariant::OpenMove => phone_all::OnSetup::OpenMove,
        flat::InFeaturesOnSetupVariant::CloseMove => phone_all::OnSetup::CloseMove,
        flat::InFeaturesOnSetupVariant::ChooseHarness => phone_all::OnSetup::ChooseHarness {
            harness: from.harness().ok_or(Malformed)?.into(),
        },
        flat::InFeaturesOnSetupVariant::ChooseModel => {
            phone_all::OnSetup::ChooseModel(in_setup_model(from.model().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnSetupVariant::BackInMove => phone_all::OnSetup::BackInMove,
        flat::InFeaturesOnSetupVariant::NoticeShown => {
            phone_all::OnSetup::NoticeShown(phone_setup::QuestionId(from.question()))
        }
        flat::InFeaturesOnSetupVariant::Confirm => {
            phone_all::OnSetup::Confirm(phone_setup::QuestionId(from.question()))
        }
        flat::InFeaturesOnSetupVariant::TryAgain => phone_all::OnSetup::TryAgain {
            switch: from.switch_it().ok_or(Malformed)?.into(),
        },
        flat::InFeaturesOnSetupVariant::StopMove => phone_all::OnSetup::StopMove {
            switch: from.switch_it().ok_or(Malformed)?.into(),
        },
        flat::InFeaturesOnSetupVariant::Quieten => phone_all::OnSetup::Quieten(
            in_setup_quiet_kind(from.quiet_kind())?,
            in_setup_until(from.until())?,
        ),
        flat::InFeaturesOnSetupVariant::EndQuiet => {
            phone_all::OnSetup::EndQuiet(in_setup_quiet_kind(from.quiet_kind())?)
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_journey(
    from: flat::InFeaturesOnJourney<'_>,
) -> Result<phone_all::OnJourney, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnJourneyVariant::InFront => phone_all::OnJourney::InFront(from.on()),
        flat::InFeaturesOnJourneyVariant::OpenSheet => phone_all::OnJourney::OpenSheet,
        flat::InFeaturesOnJourneyVariant::CloseSheet => phone_all::OnJourney::CloseSheet,
        flat::InFeaturesOnJourneyVariant::ReadAgain => phone_all::OnJourney::ReadAgain,
        flat::InFeaturesOnJourneyVariant::Pick => {
            phone_all::OnJourney::Pick(from.member().ok_or(Malformed)?.into())
        }
        flat::InFeaturesOnJourneyVariant::Start => {
            phone_all::OnJourney::Start(phone_journey::Stamp(from.stamp()))
        }
        flat::InFeaturesOnJourneyVariant::Stop => {
            phone_all::OnJourney::Stop(from.cut().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_automations(
    from: flat::InFeaturesOnAutomations<'_>,
) -> Result<phone_all::OnAutomations, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnAutomationsVariant::Review => phone_all::OnAutomations::Review {
            computer: from.computer().ok_or(Malformed)?.into(),
            seen: from.seen(),
            action: in_features_review_action(from.action())?,
        },
        flat::InFeaturesOnAutomationsVariant::Look => {
            phone_all::OnAutomations::Look(in_automations_view(from.view().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnAutomationsVariant::MoreRemoved => {
            phone_all::OnAutomations::MoreRemoved(from.computer().ok_or(Malformed)?.into())
        }
        flat::InFeaturesOnAutomationsVariant::OpenSheet => phone_all::OnAutomations::OpenSheet(
            in_automations_automation_key(from.automation().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesOnAutomationsVariant::CloseSheet => phone_all::OnAutomations::CloseSheet,
        flat::InFeaturesOnAutomationsVariant::ReadAgain => phone_all::OnAutomations::ReadAgain,
        flat::InFeaturesOnAutomationsVariant::Press => phone_all::OnAutomations::Press(
            in_automations_automation_key(from.automation().ok_or(Malformed)?)?,
            in_automations_action(from.press_action())?,
        ),
        flat::InFeaturesOnAutomationsVariant::Confirm => {
            phone_all::OnAutomations::Confirm(phone_automations::QuestionId(from.question()))
        }
        flat::InFeaturesOnAutomationsVariant::Dismiss => phone_all::OnAutomations::Dismiss,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_project(
    from: flat::InFeaturesOnProject<'_>,
) -> Result<phone_all::OnProject, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnProjectVariant::Choose => {
            phone_all::OnProject::Choose(in_project_subject(from.subject().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnProjectVariant::Confirm => {
            phone_all::OnProject::Confirm(phone_project::QuestionId(from.question()))
        }
        flat::InFeaturesOnProjectVariant::Dismiss => phone_all::OnProject::Dismiss,
        flat::InFeaturesOnProjectVariant::CheckStatus => phone_all::OnProject::CheckStatus,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_makeup(
    from: flat::InFeaturesOnMakeup<'_>,
) -> Result<phone_all::OnMakeup, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnMakeupVariant::Opens => {
            phone_all::OnMakeup::Opens(in_makeup_tab(from.tab())?)
        }
        flat::InFeaturesOnMakeupVariant::Leaves => phone_all::OnMakeup::Leaves,
        flat::InFeaturesOnMakeupVariant::Shows => {
            phone_all::OnMakeup::Shows(in_makeup_tab(from.tab())?)
        }
        flat::InFeaturesOnMakeupVariant::OpensTool => {
            phone_all::OnMakeup::OpensTool(match from.tag() {
                Some(it) => Some(it.into()),
                None => None,
            })
        }
        flat::InFeaturesOnMakeupVariant::Changes => {
            phone_all::OnMakeup::Changes(in_makeup_tap(from.tap().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnMakeupVariant::OpensAbility => phone_all::OnMakeup::OpensAbility {
            id: from.id().ok_or(Malformed)?.into(),
            is_open: from.is_open(),
        },
        flat::InFeaturesOnMakeupVariant::Searches => phone_all::OnMakeup::Searches {
            ability: from.ability().ok_or(Malformed)?.into(),
            section: from.section().ok_or(Malformed)?.into(),
            text: from.text().ok_or(Malformed)?.into(),
        },
        flat::InFeaturesOnMakeupVariant::Save => phone_all::OnMakeup::Save,
        flat::InFeaturesOnMakeupVariant::Signs => {
            phone_all::OnMakeup::Signs(phone_permissions::QuestionId(from.question()))
        }
        flat::InFeaturesOnMakeupVariant::ClosesSheet => {
            phone_all::OnMakeup::ClosesSheet(phone_permissions::QuestionId(from.question()))
        }
        flat::InFeaturesOnMakeupVariant::Discard => phone_all::OnMakeup::Discard,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_makeup_tap(from: flat::InMakeupTap<'_>) -> Result<phone_makeup::Tap, Malformed> {
    Ok(match from.variant() {
        flat::InMakeupTapVariant::Tool => phone_makeup::Tap::Tool {
            tag: from.tag().ok_or(Malformed)?.into(),
            on: from.on(),
        },
        flat::InMakeupTapVariant::Way => phone_makeup::Tap::Way {
            tag: from.tag().ok_or(Malformed)?.into(),
            way: in_makeup_way(from.way())?,
        },
        flat::InMakeupTapVariant::ServedBy => phone_makeup::Tap::ServedBy {
            tag: from.tag().ok_or(Malformed)?.into(),
            service: from.service().ok_or(Malformed)?.into(),
        },
        flat::InMakeupTapVariant::Single => phone_makeup::Tap::Single {
            tag: from.tag().ok_or(Malformed)?.into(),
            name: from.name().ok_or(Malformed)?.into(),
            on: from.on(),
        },
        flat::InMakeupTapVariant::Flow => phone_makeup::Tap::Flow {
            package: from.package_it().ok_or(Malformed)?.into(),
            on: from.on(),
        },
        flat::InMakeupTapVariant::Skill => phone_makeup::Tap::Skill {
            id: from.id().ok_or(Malformed)?.into(),
            wish: in_makeup_skill_wish(from.wish().ok_or(Malformed)?)?,
            list: from.list().ok_or(Malformed)?.into(),
        },
        flat::InMakeupTapVariant::Plugin => phone_makeup::Tap::Plugin {
            package: from.package_it().ok_or(Malformed)?.into(),
            on: from.on(),
        },
        flat::InMakeupTapVariant::Ability => phone_makeup::Tap::Ability {
            id: from.id().ok_or(Malformed)?.into(),
            on: from.on(),
        },
        flat::InMakeupTapVariant::AbilityChanges => phone_makeup::Tap::AbilityChanges {
            id: from.id().ok_or(Malformed)?.into(),
            on: from.on(),
        },
        flat::InMakeupTapVariant::Pick => phone_makeup::Tap::Pick {
            ability: from.ability().ok_or(Malformed)?.into(),
            section: from.section().ok_or(Malformed)?.into(),
            id: from.id().ok_or(Malformed)?.into(),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_makeup_skill_wish(
    from: flat::InMakeupSkillWish<'_>,
) -> Result<phone_makeup::SkillWish, Malformed> {
    Ok(match from.variant() {
        flat::InMakeupSkillWishVariant::Default => phone_makeup::SkillWish::Default,
        flat::InMakeupSkillWishVariant::To => {
            phone_makeup::SkillWish::To(in_makeup_use(from.use_it())?)
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_makeup_preview(
    from: flat::InFeaturesOnMakeupPreview<'_>,
) -> Result<phone_all::OnMakeupPreview, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnMakeupPreviewVariant::Shows => {
            phone_all::OnMakeupPreview::Shows(in_makeup_preview_tab(from.tab())?)
        }
        flat::InFeaturesOnMakeupPreviewVariant::TryAgain => phone_all::OnMakeupPreview::TryAgain,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_context(
    from: flat::InFeaturesOnContext,
) -> Result<phone_all::OnContext, Malformed> {
    Ok(match from {
        flat::InFeaturesOnContext::NearTheEnd => phone_all::OnContext::NearTheEnd,
        flat::InFeaturesOnContext::Pulled => phone_all::OnContext::Pulled,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_notices_does(
    from: flat::InNoticesDoes<'_>,
) -> Result<phone_notices::Does, Malformed> {
    Ok(match from.variant() {
        flat::InNoticesDoesVariant::Open => {
            phone_notices::Does::Open(in_notices_notice_key(from.notice().ok_or(Malformed)?)?)
        }
        flat::InNoticesDoesVariant::Back => phone_notices::Does::Back,
        flat::InNoticesDoesVariant::ReadAll => phone_notices::Does::ReadAll(match from.up_to() {
            Some(it) => it
                .iter()
                .map(|it| Ok(in_notices_read_up_to(it)?))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        }),
        flat::InNoticesDoesVariant::Dismiss => {
            phone_notices::Does::Dismiss(in_notices_notice_key(from.notice().ok_or(Malformed)?)?)
        }
        flat::InNoticesDoesVariant::Mute => phone_notices::Does::Mute {
            notice: in_notices_notice_key(from.notice().ok_or(Malformed)?)?,
            scope: in_changes_mute_scope(from.scope())?,
            time: in_changes_mute_time(from.time())?,
        },
        flat::InNoticesDoesVariant::Unmute => {
            phone_notices::Does::Unmute(in_notices_mute_key(from.mute().ok_or(Malformed)?)?)
        }
        flat::InNoticesDoesVariant::More => phone_notices::Does::More,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_quotas(
    from: flat::InFeaturesOnQuotas<'_>,
) -> Result<phone_all::OnQuotas, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnQuotasVariant::Open => {
            phone_all::OnQuotas::Open(in_quotas_account_key(from.account().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnQuotasVariant::Close => phone_all::OnQuotas::Close,
        flat::InFeaturesOnQuotasVariant::Refresh => phone_all::OnQuotas::Refresh,
        flat::InFeaturesOnQuotasVariant::Touched => phone_all::OnQuotas::Touched(from.on()),
        flat::InFeaturesOnQuotasVariant::Held => phone_all::OnQuotas::Held {
            account: in_quotas_account_key(from.account().ok_or(Malformed)?)?,
            kind: match from.kind() {
                Some(it) => Some(in_quotas_reset_kind(it)?),
                None => None,
            },
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_panel_on_panel(
    from: flat::InPanelOnPanel<'_>,
) -> Result<phone_panel::OnPanel, Malformed> {
    Ok(match from.variant() {
        flat::InPanelOnPanelVariant::OpensList => phone_panel::OnPanel::OpensList,
        flat::InPanelOnPanelVariant::ClosesList => phone_panel::OnPanel::ClosesList,
        flat::InPanelOnPanelVariant::Searches => {
            phone_panel::OnPanel::Searches(from.text().ok_or(Malformed)?.into())
        }
        flat::InPanelOnPanelVariant::TapsRow => phone_panel::OnPanel::TapsRow {
            provider: from.provider().ok_or(Malformed)?.into(),
            model: from.model().ok_or(Malformed)?.into(),
        },
        flat::InPanelOnPanelVariant::TapsEffort => phone_panel::OnPanel::TapsEffort {
            provider: from.provider().ok_or(Malformed)?.into(),
            model: from.model().ok_or(Malformed)?.into(),
            effort: from.effort().ok_or(Malformed)?.into(),
        },
        flat::InPanelOnPanelVariant::TapsSpeed => phone_panel::OnPanel::TapsSpeed {
            provider: from.provider().ok_or(Malformed)?.into(),
            model: from.model().ok_or(Malformed)?.into(),
            speed: in_panel_speed(from.speed().ok_or(Malformed)?)?,
        },
        flat::InPanelOnPanelVariant::TriesAgain => phone_panel::OnPanel::TriesAgain,
        flat::InPanelOnPanelVariant::OpensChange => {
            phone_panel::OnPanel::OpensChange(phone_panel::DecisionId(from.seen()))
        }
        flat::InPanelOnPanelVariant::KeepsModel => {
            phone_panel::OnPanel::KeepsModel(phone_panel::DecisionId(from.seen()))
        }
        flat::InPanelOnPanelVariant::PressesChange => phone_panel::OnPanel::PressesChange {
            seen: phone_panel::DecisionId(from.seen()),
            button: from.button().ok_or(Malformed)?.into(),
        },
        flat::InPanelOnPanelVariant::ClosesChange => phone_panel::OnPanel::ClosesChange,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_catalog(
    from: flat::InFeaturesOnCatalog<'_>,
) -> Result<phone_all::OnCatalog, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnCatalogVariant::Looks => {
            phone_all::OnCatalog::Looks(in_catalog_view(from.view().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnCatalogVariant::InSight => phone_all::OnCatalog::InSight {
            packages: match from.packages() {
                Some(it) => it
                    .iter()
                    .map(|it| Ok(in_catalog_package_id(it)?))
                    .collect::<Result<_, Malformed>>()?,
                None => Default::default(),
            },
        },
        flat::InFeaturesOnCatalogVariant::TryAgain => phone_all::OnCatalog::TryAgain,
        flat::InFeaturesOnCatalogVariant::OpenPackage => phone_all::OnCatalog::OpenPackage(
            in_catalog_package_id(from.package_it().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesOnCatalogVariant::ClosePackage => phone_all::OnCatalog::ClosePackage,
        flat::InFeaturesOnCatalogVariant::TapSwitch => phone_all::OnCatalog::TapSwitch {
            seen: phone_catalog::SwitchId(from.seen()),
            on: from.on(),
        },
        flat::InFeaturesOnCatalogVariant::Review => {
            phone_all::OnCatalog::Review(in_install_asked(from.asked().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnCatalogVariant::CloseSheet => phone_all::OnCatalog::CloseSheet,
        flat::InFeaturesOnCatalogVariant::Yes => {
            phone_all::OnCatalog::Yes(in_features_drawn(from.drawn().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnCatalogVariant::Choose => phone_all::OnCatalog::Choose {
            version: phone_install::Version(from.version()),
            list: from.list().ok_or(Malformed)?.into(),
            choice: from.choice().ok_or(Malformed)?.into(),
            on: from.on(),
        },
        flat::InFeaturesOnCatalogVariant::TickAccess => phone_all::OnCatalog::TickAccess {
            version: phone_install::Version(from.version()),
            package: from.tick_access_package_it().ok_or(Malformed)?.into(),
            on: from.on(),
        },
        flat::InFeaturesOnCatalogVariant::RowsWereRead => {
            phone_all::OnCatalog::RowsWereRead(phone_approval::RowsId(from.rows()))
        }
        flat::InFeaturesOnCatalogVariant::ReadTicksAgain => phone_all::OnCatalog::ReadTicksAgain,
        flat::InFeaturesOnCatalogVariant::CheckAgain => phone_all::OnCatalog::CheckAgain,
        flat::InFeaturesOnCatalogVariant::OpenSource => phone_all::OnCatalog::OpenSource {
            version: phone_install::Version(from.version()),
            package: from.open_source_package_it().ok_or(Malformed)?.into(),
        },
        flat::InFeaturesOnCatalogVariant::OpenFiles => phone_all::OnCatalog::OpenFiles {
            version: phone_install::Version(from.version()),
            package: from.open_files_package_it().ok_or(Malformed)?.into(),
        },
        flat::InFeaturesOnCatalogVariant::ReadAgain => phone_all::OnCatalog::ReadAgain,
        flat::InFeaturesOnCatalogVariant::CloseText => phone_all::OnCatalog::CloseText,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_drawn(
    from: flat::InFeaturesDrawn<'_>,
) -> Result<phone_all::Drawn, Malformed> {
    Ok(phone_all::Drawn {
        version: phone_install::Version(from.version()),
        choices: phone_install::ChoicesVersion(from.choices()),
        review: from.review().into(),
        digest: from.digest().into(),
    })
}

pub(crate) fn in_features_on_connections(
    from: flat::InFeaturesOnConnections<'_>,
) -> Result<phone_all::OnConnections, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnConnectionsVariant::Goes => phone_all::OnConnections::Goes(
            in_features_connections_at(from.connections_at().ok_or(Malformed)?)?,
        ),
        flat::InFeaturesOnConnectionsVariant::Pull => phone_all::OnConnections::Pull,
        flat::InFeaturesOnConnectionsVariant::Set => phone_all::OnConnections::Set {
            action: from.action().ok_or(Malformed)?.into(),
            stamp: phone_connections::Stamp(from.stamp()),
            effect: in_connections_effect(from.effect())?,
        },
        flat::InFeaturesOnConnectionsVariant::RemoveRule => phone_all::OnConnections::RemoveRule {
            rule: from.rule().ok_or(Malformed)?.into(),
            stamp: phone_connections::Stamp(from.stamp()),
        },
        flat::InFeaturesOnConnectionsVariant::AskForAccess => {
            phone_all::OnConnections::AskForAccess(from.on())
        }
        flat::InFeaturesOnConnectionsVariant::OpenCard => phone_all::OnConnections::OpenCard {
            card: from.card().ok_or(Malformed)?.into(),
        },
        flat::InFeaturesOnConnectionsVariant::StartRule => phone_all::OnConnections::StartRule,
        flat::InFeaturesOnConnectionsVariant::Draft => {
            phone_all::OnConnections::Draft(in_connections_edit(from.edit().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnConnectionsVariant::AddRule => {
            phone_all::OnConnections::AddRule(phone_connections::Stamp(from.stamp()))
        }
        flat::InFeaturesOnConnectionsVariant::EndRule => phone_all::OnConnections::EndRule,
        flat::InFeaturesOnConnectionsVariant::Signs => {
            phone_all::OnConnections::Signs(phone_permissions::QuestionId(from.question()))
        }
        flat::InFeaturesOnConnectionsVariant::ClosesSheet => {
            phone_all::OnConnections::ClosesSheet(phone_permissions::QuestionId(from.question()))
        }
        flat::InFeaturesOnConnectionsVariant::Choose => phone_all::OnConnections::Choose(
            in_connections_tool_key(from.tool().ok_or(Malformed)?)?,
            from.on(),
        ),
        flat::InFeaturesOnConnectionsVariant::Approve => {
            phone_all::OnConnections::Approve(phone_connections::Stamp(from.stamp()))
        }
        flat::InFeaturesOnConnectionsVariant::SwitchTool => phone_all::OnConnections::SwitchTool(
            in_connections_tool_key(from.tool().ok_or(Malformed)?)?,
            from.on(),
        ),
        flat::InFeaturesOnConnectionsVariant::MoreUses => {
            phone_all::OnConnections::MoreUses(match from.use_it() {
                Some(it) => Some(phone_connections::UseId(it)),
                None => None,
            })
        }
        flat::InFeaturesOnConnectionsVariant::HistoryAnew => phone_all::OnConnections::HistoryAnew,
        flat::InFeaturesOnConnectionsVariant::OpenUse => {
            phone_all::OnConnections::OpenUse(phone_connections::UseId(from.open_use_use_it()))
        }
        flat::InFeaturesOnConnectionsVariant::CloseUse => phone_all::OnConnections::CloseUse,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_connections_edit(
    from: flat::InConnectionsEdit<'_>,
) -> Result<phone_connections::Edit, Malformed> {
    Ok(match from.variant() {
        flat::InConnectionsEditVariant::Effect => {
            phone_connections::Edit::Effect(in_connections_rule_effect(from.rule_effect())?)
        }
        flat::InConnectionsEditVariant::AnyFonso => phone_connections::Edit::AnyFonso,
        flat::InConnectionsEditVariant::Fonso => phone_connections::Edit::Fonso {
            id: from.id().ok_or(Malformed)?.into(),
        },
        flat::InConnectionsEditVariant::Action => phone_connections::Edit::Action {
            id: from.id().ok_or(Malformed)?.into(),
        },
        flat::InConnectionsEditVariant::Kind => {
            phone_connections::Edit::Kind(in_connections_target_kind(from.target_kind())?)
        }
        flat::InConnectionsEditVariant::Text => {
            phone_connections::Edit::Text(from.text().ok_or(Malformed)?.into())
        }
        flat::InConnectionsEditVariant::WholeDomain => {
            phone_connections::Edit::WholeDomain(from.on())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_recovery(
    from: flat::InFeaturesOnRecovery<'_>,
) -> Result<phone_all::OnRecovery, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnRecoveryVariant::Touch => phone_all::OnRecovery::Touch(
            phone_recovery::PageId(from.page()),
            in_recovery_touch(from.touch())?,
        ),
        flat::InFeaturesOnRecoveryVariant::Choose => phone_all::OnRecovery::Choose,
        flat::InFeaturesOnRecoveryVariant::Back => phone_all::OnRecovery::Back,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_recovery_touch(
    from: flat::InRecoveryTouch,
) -> Result<phone_recovery::Touch, Malformed> {
    Ok(match from {
        flat::InRecoveryTouch::Make => phone_recovery::Touch::Make,
        flat::InRecoveryTouch::Decline => phone_recovery::Touch::Decline,
        flat::InRecoveryTouch::AnotherManager => phone_recovery::Touch::AnotherManager,
        flat::InRecoveryTouch::TryAgain => phone_recovery::Touch::TryAgain,
        flat::InRecoveryTouch::Save => phone_recovery::Touch::Save,
        flat::InRecoveryTouch::Close => phone_recovery::Touch::Close,
        flat::InRecoveryTouch::Leave => phone_recovery::Touch::Leave,
        flat::InRecoveryTouch::Stay => phone_recovery::Touch::Stay,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_threads_on_thread(
    from: flat::InThreadsOnThread<'_>,
) -> Result<phone_threads::OnThread, Malformed> {
    Ok(match from.variant() {
        flat::InThreadsOnThreadVariant::Older => phone_threads::OnThread::Older,
        flat::InThreadsOnThreadVariant::Newer => phone_threads::OnThread::Newer,
        flat::InThreadsOnThreadVariant::AtEnd => phone_threads::OnThread::AtEnd(from.on()),
        flat::InThreadsOnThreadVariant::RetryOlder => phone_threads::OnThread::RetryOlder,
        flat::InThreadsOnThreadVariant::Retry => phone_threads::OnThread::Retry,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_artifacts(
    from: flat::InFeaturesOnArtifacts<'_>,
) -> Result<phone_all::OnArtifacts, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnArtifactsVariant::InFront => phone_all::OnArtifacts::InFront(from.on()),
        flat::InFeaturesOnArtifactsVariant::Older => phone_all::OnArtifacts::Older,
        flat::InFeaturesOnArtifactsVariant::TryAgain => phone_all::OnArtifacts::TryAgain,
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_members_did(
    from: flat::InMembersDid<'_>,
) -> Result<phone_members::Did, Malformed> {
    Ok(match from.variant() {
        flat::InMembersDidVariant::Title => {
            phone_members::Did::Title(from.words().ok_or(Malformed)?.into())
        }
        flat::InMembersDidVariant::Joins => {
            phone_members::Did::Joins(in_members_joins(from.joins())?)
        }
        flat::InMembersDidVariant::Choose => {
            phone_members::Did::Choose(from.fonso().ok_or(Malformed)?.into())
        }
        flat::InMembersDidVariant::On => {
            phone_members::Did::On(from.computer().ok_or(Malformed)?.into())
        }
        flat::InMembersDidVariant::Create => phone_members::Did::Create,
        flat::InMembersDidVariant::Search => {
            phone_members::Did::Search(from.words().ok_or(Malformed)?.into())
        }
        flat::InMembersDidVariant::Look => phone_members::Did::Look(in_members_look(from.look())?),
        flat::InMembersDidVariant::Invite => {
            phone_members::Did::Invite(from.fonso().ok_or(Malformed)?.into())
        }
        flat::InMembersDidVariant::Remove => {
            phone_members::Did::Remove(from.fonso().ok_or(Malformed)?.into())
        }
        flat::InMembersDidVariant::Leave => phone_members::Did::Leave,
        flat::InMembersDidVariant::End => phone_members::Did::End,
        flat::InMembersDidVariant::Repair => phone_members::Did::Repair,
        flat::InMembersDidVariant::Dismiss => {
            phone_members::Did::Dismiss(from.send_id().ok_or(Malformed)?.into())
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_worker(
    from: flat::InFeaturesOnWorker<'_>,
) -> Result<phone_all::worker::OnWorker, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnWorkerVariant::Press => phone_all::worker::OnWorker::Press {
            action: in_worker_action(from.action())?,
            mark: from.mark(),
        },
        flat::InFeaturesOnWorkerVariant::Dismiss => phone_all::worker::OnWorker::Dismiss,
        flat::InFeaturesOnWorkerVariant::Confirm => phone_all::worker::OnWorker::Confirm {
            mark: from.mark(),
            loss: match from.loss() {
                Some(it) => Some(in_worker_loss(it)?),
                None => None,
            },
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_restore(
    from: flat::InFeaturesOnRestore<'_>,
) -> Result<phone_all::OnRestore, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnRestoreVariant::SetDone => phone_all::OnRestore::SetDone {
            run: from.run().ok_or(Malformed)?.into(),
            id: from.id().ok_or(Malformed)?.into(),
            done: from.done(),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_computer_devices(
    from: flat::InFeaturesOnComputerDevices<'_>,
) -> Result<phone_all::OnComputerDevices, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnComputerDevicesVariant::Save => phone_all::OnComputerDevices::Save {
            handle: from.handle(),
            name: from.name().ok_or(Malformed)?.into(),
        },
        flat::InFeaturesOnComputerDevicesVariant::Unpair => phone_all::OnComputerDevices::Unpair {
            handle: from.handle(),
        },
        flat::InFeaturesOnComputerDevicesVariant::Confirm => {
            phone_all::OnComputerDevices::Confirm {
                handle: from.handle(),
            }
        }
        flat::InFeaturesOnComputerDevicesVariant::Cancel => phone_all::OnComputerDevices::Cancel {
            handle: from.handle(),
        },
        flat::InFeaturesOnComputerDevicesVariant::PairThem => {
            phone_all::OnComputerDevices::PairThem {
                handle: from.handle(),
            }
        }
        flat::InFeaturesOnComputerDevicesVariant::Refresh => phone_all::OnComputerDevices::Refresh,
        flat::InFeaturesOnComputerDevicesVariant::Visible => {
            phone_all::OnComputerDevices::Visible {
                visible: from.visible(),
            }
        }
        flat::InFeaturesOnComputerDevicesVariant::AskAgain => {
            phone_all::OnComputerDevices::AskAgain
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_mail_on_mail(
    from: flat::InMailOnMail<'_>,
) -> Result<phone_mail::OnMail, Malformed> {
    Ok(match from.variant() {
        flat::InMailOnMailVariant::Back => phone_mail::OnMail::Back,
        flat::InMailOnMailVariant::Pressed => phone_mail::OnMail::Pressed(from.key()),
        flat::InMailOnMailVariant::Picked => phone_mail::OnMail::Picked(from.key()),
        flat::InMailOnMailVariant::Searched => {
            phone_mail::OnMail::Searched(mail_page::Private::from(from.text().ok_or(Malformed)?))
        }
        flat::InMailOnMailVariant::Touching => phone_mail::OnMail::Touching(from.touches()),
        flat::InMailOnMailVariant::AddRule => {
            phone_mail::OnMail::AddRule(in_mailrules_field(from.field())?)
        }
        flat::InMailOnMailVariant::RemoveRule => {
            phone_mail::OnMail::RemoveRule(in_mailrules_field(from.field())?)
        }
        flat::InMailOnMailVariant::TypedFrom => {
            phone_mail::OnMail::TypedFrom(mail_page::Private::from(from.text().ok_or(Malformed)?))
        }
        flat::InMailOnMailVariant::EndedFrom => phone_mail::OnMail::EndedFrom,
        flat::InMailOnMailVariant::RemoveFrom => phone_mail::OnMail::RemoveFrom(
            mail_page::Private::from(from.address().ok_or(Malformed)?),
        ),
        flat::InMailOnMailVariant::TypedSubject => phone_mail::OnMail::TypedSubject(
            mail_page::Private::from(from.text().ok_or(Malformed)?),
        ),
        flat::InMailOnMailVariant::SawEnd => phone_mail::OnMail::SawEnd(from.key()),
        flat::InMailOnMailVariant::Handled => phone_mail::OnMail::Handled(from.number()),
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_features_on_all_computers(
    from: flat::InFeaturesOnAllComputers<'_>,
) -> Result<phone_all::OnAllComputers, Malformed> {
    Ok(match from.variant() {
        flat::InFeaturesOnAllComputersVariant::Comes => {
            phone_all::OnAllComputers::Comes(in_computers_at(from.at().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnAllComputersVariant::Leaves => {
            phone_all::OnAllComputers::Leaves(in_computers_at(from.at().ok_or(Malformed)?)?)
        }
        flat::InFeaturesOnAllComputersVariant::Refresh => phone_all::OnAllComputers::Refresh,
        flat::InFeaturesOnAllComputersVariant::Unfold => phone_all::OnAllComputers::Unfold {
            part: from.part().ok_or(Malformed)?.into(),
            is_open: from.is_open(),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_computers_at(
    from: flat::InComputersAt<'_>,
) -> Result<phone_computers::At, Malformed> {
    Ok(match from.variant() {
        flat::InComputersAtVariant::List => phone_computers::At::List,
        flat::InComputersAtVariant::Computer => {
            phone_computers::At::Computer(from.computer().ok_or(Malformed)?.into())
        }
        flat::InComputersAtVariant::Parts => {
            phone_computers::At::Parts(from.computer().ok_or(Malformed)?.into())
        }
        flat::InComputersAtVariant::Updates => phone_computers::At::Updates,
        _ => return Err(Malformed),
    })
}

pub(crate) fn answer(from: flat::Answer<'_>) -> Result<phone_core::Answer, Malformed> {
    Ok(match from.variant() {
        flat::AnswerVariant::Key => phone_core::Answer::Key(phone_core::Zeroizing::new(
            from.key().ok_or(Malformed)?.bytes().to_vec(),
        )),
        flat::AnswerVariant::Failed => phone_core::Answer::Failed,
        flat::AnswerVariant::Gone => phone_core::Answer::Gone,
        flat::AnswerVariant::Checked => {
            phone_core::Answer::Checked(in_approval_checked(from.checked().ok_or(Malformed)?)?)
        }
        flat::AnswerVariant::SignIn => {
            phone_core::Answer::SignIn(in_join_android_answer(from.answer().ok_or(Malformed)?)?)
        }
        flat::AnswerVariant::Proof => {
            phone_core::Answer::Proof(proof_answer(from.proof_answer().ok_or(Malformed)?)?)
        }
        flat::AnswerVariant::Deleted => phone_core::Answer::Deleted,
        flat::AnswerVariant::Smaller => phone_core::Answer::Smaller(match from.file() {
            Some(it) => Some(in_files_file(it)?),
            None => None,
        }),
        flat::AnswerVariant::ApprovalKey => phone_core::Answer::ApprovalKey(approval_key_is(
            from.approval_key_key().ok_or(Malformed)?,
        )?),
        flat::AnswerVariant::Signed => {
            phone_core::Answer::Signed(from.signature().ok_or(Malformed)?.bytes().to_vec())
        }
        flat::AnswerVariant::Cancelled => phone_core::Answer::Cancelled,
        flat::AnswerVariant::ForAFeature => {
            phone_core::Answer::ForAFeature(android_end(from.end().ok_or(Malformed)?)?)
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_approval_checked(
    from: flat::InApprovalChecked<'_>,
) -> Result<phone_approval::Checked, Malformed> {
    Ok(match from.variant() {
        flat::InApprovalCheckedVariant::Verified => phone_approval::Checked::Verified,
        flat::InApprovalCheckedVariant::Cancelled => phone_approval::Checked::Cancelled,
        flat::InApprovalCheckedVariant::NotPossible => {
            phone_approval::Checked::NotPossible(in_approval_no_check(from.why())?)
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_join_android_answer(
    from: flat::InJoinAndroidAnswer<'_>,
) -> Result<phone_join::AndroidAnswer, Malformed> {
    Ok(match from.variant() {
        flat::InJoinAndroidAnswerVariant::Passkey => phone_join::AndroidAnswer::Passkey(
            phone_join::Secret::new(from.json().ok_or(Malformed)?),
        ),
        flat::InJoinAndroidAnswerVariant::Google => phone_join::AndroidAnswer::Google(
            phone_join::Secret::new(from.token().ok_or(Malformed)?),
        ),
        flat::InJoinAndroidAnswerVariant::Cancelled => phone_join::AndroidAnswer::Cancelled,
        flat::InJoinAndroidAnswerVariant::NotAvailable => phone_join::AndroidAnswer::NotAvailable,
        _ => return Err(Malformed),
    })
}

pub(crate) fn proof_answer(
    from: flat::ProofAnswer<'_>,
) -> Result<phone_core::ProofAnswer, Malformed> {
    Ok(match from.variant() {
        flat::ProofAnswerVariant::Signature => {
            phone_core::ProofAnswer::Signature(from.signature().ok_or(Malformed)?.bytes().to_vec())
        }
        flat::ProofAnswerVariant::Chain => {
            phone_core::ProofAnswer::Chain(match from.certificates() {
                Some(it) => it
                    .iter()
                    .map(|it| Ok(it.bytes().bytes().to_vec()))
                    .collect::<Result<_, Malformed>>()?,
                None => Default::default(),
            })
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn approval_key_is(
    from: flat::ApprovalKeyIs<'_>,
) -> Result<phone_core::ApprovalKeyIs, Malformed> {
    Ok(match from.variant() {
        flat::ApprovalKeyIsVariant::There => phone_core::ApprovalKeyIs::There {
            key: from.key().ok_or(Malformed)?.bytes().to_vec(),
            chain: match from.chain() {
                Some(it) => it
                    .iter()
                    .map(|it| Ok(it.bytes().bytes().to_vec()))
                    .collect::<Result<_, Malformed>>()?,
                None => Default::default(),
            },
        },
        flat::ApprovalKeyIsVariant::Missing => phone_core::ApprovalKeyIs::Missing,
        flat::ApprovalKeyIsVariant::NoScreenLock => phone_core::ApprovalKeyIs::NoScreenLock,
        flat::ApprovalKeyIsVariant::NoFinger => phone_core::ApprovalKeyIs::NoFinger,
        flat::ApprovalKeyIsVariant::NoSensor => phone_core::ApprovalKeyIs::NoSensor,
        _ => return Err(Malformed),
    })
}

pub(crate) fn android_end(
    from: flat::AndroidEnd<'_>,
) -> Result<phone_feature::AndroidEnd, Malformed> {
    Ok(match from.variant() {
        flat::AndroidEndVariant::Passkey => phone_feature::AndroidEnd::Passkey {
            credential: from.credential().ok_or(Malformed)?.bytes().to_vec(),
            gave: passkey_gave(from.gave().ok_or(Malformed)?)?,
        },
        flat::AndroidEndVariant::NoneThere => phone_feature::AndroidEnd::NoneThere,
        flat::AndroidEndVariant::NotOnThisPhone => phone_feature::AndroidEnd::NotOnThisPhone,
        flat::AndroidEndVariant::Saved => phone_feature::AndroidEnd::Saved,
        flat::AndroidEndVariant::Opened => {
            phone_feature::AndroidEnd::Opened(crate::shown::to_be_wiped(crate::WipedBytes(
                phone_core::Zeroizing::new(from.bytes().ok_or(Malformed)?.bytes().to_vec()),
            )))
        }
        flat::AndroidEndVariant::Cancelled => phone_feature::AndroidEnd::Cancelled,
        flat::AndroidEndVariant::Failed => phone_feature::AndroidEnd::Failed,
        _ => return Err(Malformed),
    })
}

pub(crate) fn passkey_gave(
    from: flat::PasskeyGave<'_>,
) -> Result<phone_feature::PasskeyGave, Malformed> {
    Ok(match from.variant() {
        flat::PasskeyGaveVariant::Value => {
            phone_feature::PasskeyGave::Value(crate::shown::to_be_wiped(crate::WipedBytes(
                phone_core::Zeroizing::new(from.bytes().ok_or(Malformed)?.bytes().to_vec()),
            )))
        }
        flat::PasskeyGaveVariant::Nothing => phone_feature::PasskeyGave::Nothing,
        flat::PasskeyGaveVariant::CannotLock => phone_feature::PasskeyGave::CannotLock,
        _ => return Err(Malformed),
    })
}

pub(crate) fn layout(from: flat::Layout<'_>) -> Result<phone_core::Layout, Malformed> {
    Ok(match from.variant() {
        flat::LayoutVariant::One => phone_core::Layout::One,
        flat::LayoutVariant::Desk => phone_core::Layout::Desk {
            at_chat: from.at_chat(),
        },
        _ => return Err(Malformed),
    })
}

pub(crate) fn phone_speech(
    from: flat::PhoneSpeech<'_>,
) -> Result<phone_core::PhoneSpeech, Malformed> {
    Ok(phone_core::PhoneSpeech {
        check: match from.check() {
            Some(it) => Some(approval_check(it)?),
            None => None,
        },
    })
}

pub(crate) fn approval_check(
    from: flat::ApprovalCheck,
) -> Result<phone_core::ApprovalCheck, Malformed> {
    Ok(match from {
        flat::ApprovalCheck::Fingerprint => phone_core::ApprovalCheck::Fingerprint,
        flat::ApprovalCheck::Face => phone_core::ApprovalCheck::Face,
        flat::ApprovalCheck::ScreenLock => phone_core::ApprovalCheck::ScreenLock,
        _ => return Err(Malformed),
    })
}

pub(crate) fn content_report(
    from: flat::ContentReport<'_>,
) -> Result<phone_core::ContentReport, Malformed> {
    Ok(phone_core::ContentReport {
        id: from.id().into(),
        reason: report_reason(from.reason())?,
        words: from.words().into(),
        note: from.note().into(),
    })
}

pub(crate) fn report_reason(
    from: flat::ReportReason,
) -> Result<phone_core::ReportReason, Malformed> {
    Ok(match from {
        flat::ReportReason::Sexual => phone_core::ReportReason::Sexual,
        flat::ReportReason::Hate => phone_core::ReportReason::Hate,
        flat::ReportReason::Violence => phone_core::ReportReason::Violence,
        flat::ReportReason::Illegal => phone_core::ReportReason::Illegal,
        flat::ReportReason::Deceptive => phone_core::ReportReason::Deceptive,
        flat::ReportReason::Other => phone_core::ReportReason::Other,
        _ => return Err(Malformed),
    })
}

pub(crate) fn signal(from: flat::Signal<'_>) -> Result<phone_core::Signal, Malformed> {
    Ok(match from.variant() {
        flat::SignalVariant::Front => phone_core::Signal::Front(match from.on_screen() {
            Some(it) => it
                .iter()
                .map(|it| Ok(it.into()))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        }),
        flat::SignalVariant::Back => phone_core::Signal::Back,
        flat::SignalVariant::Network => phone_core::Signal::Network(match from.network() {
            Some(it) => Some(phone_network(it)?),
            None => None,
        }),
        flat::SignalVariant::Metered => phone_core::Signal::Metered(from.is_metered()),
        flat::SignalVariant::TimeChanged => phone_core::Signal::TimeChanged,
        flat::SignalVariant::AppLanguage => phone_core::Signal::AppLanguage {
            code: from.code().ok_or(Malformed)?.into(),
        },
        flat::SignalVariant::LocalNetwork => phone_core::Signal::LocalNetwork(from.is_allowed()),
        flat::SignalVariant::Alerts => {
            phone_core::Signal::Alerts(alerts_are(from.how().ok_or(Malformed)?)?)
        }
        flat::SignalVariant::AccountAlert => phone_core::Signal::AccountAlert,
        flat::SignalVariant::AdditionAlert => phone_core::Signal::AdditionAlert,
        flat::SignalVariant::ReviewAlert => {
            phone_core::Signal::ReviewAlert(from.review().ok_or(Malformed)?.into())
        }
        flat::SignalVariant::WorkEnds => phone_core::Signal::WorkEnds,
        flat::SignalVariant::LowMemory => phone_core::Signal::LowMemory,
        flat::SignalVariant::Locked => phone_core::Signal::Locked,
        flat::SignalVariant::Unlocked => phone_core::Signal::Unlocked,
        flat::SignalVariant::Sizes => {
            phone_core::Signal::Sizes(sizes(from.sizes().ok_or(Malformed)?)?)
        }
        flat::SignalVariant::PictureGone => {
            phone_core::Signal::PictureGone(from.file().ok_or(Malformed)?.into())
        }
        flat::SignalVariant::DocumentGone => {
            phone_core::Signal::DocumentGone(from.name().ok_or(Malformed)?.into())
        }
        flat::SignalVariant::Call => {
            phone_core::Signal::Call(call_report(from.report().ok_or(Malformed)?)?)
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn alerts_are(from: flat::AlertsAre<'_>) -> Result<phone_core::AlertsAre, Malformed> {
    Ok(match from.variant() {
        flat::AlertsAreVariant::Address => phone_core::AlertsAre::Address(phone_core::PushAddress(
            from.address().ok_or(Malformed)?.into(),
        )),
        flat::AlertsAreVariant::NotAllowed => phone_core::AlertsAre::NotAllowed,
        flat::AlertsAreVariant::NotAvailable => phone_core::AlertsAre::NotAvailable,
        _ => return Err(Malformed),
    })
}

pub(crate) fn call_report(from: flat::CallReport<'_>) -> Result<phone_core::CallReport, Malformed> {
    Ok(match from.variant() {
        flat::CallReportVariant::Shown => phone_core::CallReport::Shown(from.on()),
        flat::CallReportVariant::Ready => {
            phone_core::CallReport::Ready(call_number(from.call().ok_or(Malformed)?)?)
        }
        flat::CallReportVariant::NotReady => phone_core::CallReport::NotReady(
            call_number(from.call().ok_or(Malformed)?)?,
            in_call_hindrance(from.hindrance())?,
        ),
        flat::CallReportVariant::Offer => phone_core::CallReport::Offer(
            call_number(from.call().ok_or(Malformed)?)?,
            match from.sdp() {
                Some(it) => Some(phone_call::Sdp(it.into())),
                None => None,
            },
        ),
        flat::CallReportVariant::Active => {
            phone_core::CallReport::Active(call_number(from.call().ok_or(Malformed)?)?)
        }
        flat::CallReportVariant::OnHold => {
            phone_core::CallReport::OnHold(call_number(from.call().ok_or(Malformed)?)?)
        }
        flat::CallReportVariant::Lost => {
            phone_core::CallReport::Lost(call_number(from.call().ok_or(Malformed)?)?)
        }
        flat::CallReportVariant::SoundFailed => {
            phone_core::CallReport::SoundFailed(call_number(from.call().ok_or(Malformed)?)?)
        }
        flat::CallReportVariant::Provider => phone_core::CallReport::Provider(
            call_number(from.call().ok_or(Malformed)?)?,
            phone_call::Message(from.message().ok_or(Malformed)?.bytes().to_vec()),
        ),
        flat::CallReportVariant::Closed => {
            phone_core::CallReport::Closed(phone_call::CloseId(from.close()))
        }
        flat::CallReportVariant::Told => {
            phone_core::CallReport::Told(phone_call::SayId(from.say()))
        }
        flat::CallReportVariant::Heard => phone_core::CallReport::Heard(
            call_number(from.call().ok_or(Malformed)?)?,
            in_call_side(from.side())?,
        ),
        flat::CallReportVariant::CameraOn => {
            phone_core::CallReport::CameraOn(phone_call::CameraId(from.camera()))
        }
        flat::CallReportVariant::CameraOff => phone_core::CallReport::CameraOff(
            phone_call::CameraId(from.camera()),
            in_call_camera_trouble(from.why())?,
        ),
        flat::CallReportVariant::Mute => {
            phone_core::CallReport::Mute(call_number(from.call().ok_or(Malformed)?)?, from.on())
        }
        flat::CallReportVariant::HangUp => {
            phone_core::CallReport::HangUp(call_number(from.call().ok_or(Malformed)?)?)
        }
        _ => return Err(Malformed),
    })
}

pub(crate) fn in_call_hindrance(
    from: flat::InCallHindrance,
) -> Result<phone_call::Hindrance, Malformed> {
    Ok(match from {
        flat::InCallHindrance::Microphone => phone_call::Hindrance::Microphone,
        flat::InCallHindrance::System => phone_call::Hindrance::System,
        _ => return Err(Malformed),
    })
}

pub(crate) fn arrived(from: flat::Arrived<'_>) -> Result<crate::Arrived, Malformed> {
    Ok(crate::Arrived {
        what: came(from.what())?,
        on_screen: match from.on_screen() {
            Some(it) => it
                .iter()
                .map(|it| Ok(it.into()))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        },
        language: from.language().into(),
    })
}

pub(crate) fn came(from: flat::Came<'_>) -> Result<crate::Came, Malformed> {
    Ok(match from.variant() {
        flat::CameVariant::Message => crate::Came::Message(match from.fields() {
            Some(it) => it
                .iter()
                .map(|it| Ok(pair_of_text_and_text(it)?))
                .collect::<Result<_, Malformed>>()?,
            None => Default::default(),
        }),
        flat::CameVariant::Dropped => crate::Came::Dropped,
        _ => return Err(Malformed),
    })
}

fn pair_of_computer_key_and_in_programs_program(
    from: flat::PairOfComputerKeyAndInProgramsProgram<'_>,
) -> Result<(phone_merge::ComputerKey, phone_programs::Program), Malformed> {
    Ok((from.first().into(), in_programs_program(from.second())?))
}

fn pair_of_text_and_in_changes_form_answer(
    from: flat::PairOfTextAndInChangesFormAnswer<'_>,
) -> Result<(String, phone_changes::FormAnswer), Malformed> {
    Ok((from.first().into(), in_changes_form_answer(from.second())?))
}

fn pair_of_text_and_text(from: flat::PairOfTextAndText<'_>) -> Result<(String, String), Malformed> {
    Ok((from.first().into(), from.second().into()))
}

fn pair_of_u32_and_u32(from: flat::PairOfU32AndU32<'_>) -> Result<(u32, u32), Malformed> {
    Ok((from.first(), from.second()))
}
