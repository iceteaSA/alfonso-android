// Made by rust/phone-mirror from the types that only come up, for tests. To change it, change the type there and run scripts/mirror.sh.

//! From the types of the core to bytes.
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
use phone_flat::flatbuffers::WIPOffset;

use crate::generated::write::*;
use crate::pieces::{To, blob, ip_bytes, rgb, vector};

pub(crate) fn opening<'a>(to: &mut To<'a>, from: &crate::Opening) -> WIPOffset<flat::Opening<'a>> {
    let crate::Opening {
        config: its_config,
        alerts_folder: its_alerts_folder,
        world: its_world,
    } = from;
    let args = flat::OpeningArgs {
        config: Some(config(to, its_config)),
        alerts_folder: Some(to.create_string(&its_alerts_folder.to_string_lossy())),
        world: match its_world {
            Some(it) => Some(to.create_string(it)),
            None => None,
        },
    };
    flat::Opening::create(to, &args)
}

pub(crate) fn config<'a>(
    to: &mut To<'a>,
    from: &phone_core::Config,
) -> WIPOffset<flat::Config<'a>> {
    let phone_core::Config {
        starts: its_starts,
        computers: its_computers,
        phone: its_phone,
        folder: its_folder,
        cache_folder: its_cache_folder,
        sizes: its_sizes,
        app_version: its_app_version,
        fresh_cache: its_fresh_cache,
        front: its_front,
        files_folder: its_files_folder,
        voice_folder: its_voice_folder,
        view: its_view,
        open: its_open,
        decimal_mark: its_decimal_mark,
        has_microphone: its_has_microphone,
        network: its_network,
        seed: its_seed,
        on_screen: its_on_screen,
    } = from;
    let args = flat::ConfigArgs {
        starts: i64::from(*its_starts),
        computers: computers(its_computers),
        phone: Some(in_join_given_names(to, its_phone)),
        folder: Some(to.create_string(&its_folder.to_string_lossy())),
        cache_folder: Some(to.create_string(&its_cache_folder.to_string_lossy())),
        sizes: Some(sizes(to, its_sizes)),
        app_version: Some(to.create_string(its_app_version)),
        fresh_cache: *its_fresh_cache,
        front: *its_front,
        files_folder: Some(to.create_string(&its_files_folder.to_string_lossy())),
        voice_folder: Some(to.create_string(&its_voice_folder.to_string_lossy())),
        view: Some(view(to, its_view)),
        open: match its_open {
            Some(it) => Some(open_page(to, it)),
            None => None,
        },
        decimal_mark: in_question_decimal_mark(its_decimal_mark),
        has_microphone: *its_has_microphone,
        network: match its_network {
            Some(it) => Some(phone_network(to, it)),
            None => None,
        },
        seed: *its_seed,
        on_screen: if its_on_screen.is_empty() {
            None
        } else {
            Some(vector(to, its_on_screen.iter(), |to, it| {
                to.create_string(it)
            }))
        },
    };
    flat::Config::create(to, &args)
}

pub(crate) fn computers(from: &phone_core::Computers) -> flat::Computers {
    match from {
        phone_core::Computers::Real => flat::Computers::Real,
        phone_core::Computers::Demo => flat::Computers::Demo,
    }
}

pub(crate) fn in_join_given_names<'a>(
    to: &mut To<'a>,
    from: &phone_join::GivenNames,
) -> WIPOffset<flat::InJoinGivenNames<'a>> {
    let phone_join::GivenNames {
        by_person: its_by_person,
        maker: its_maker,
        model: its_model,
    } = from;
    let args = flat::InJoinGivenNamesArgs {
        by_person: match its_by_person {
            Some(it) => Some(to.create_string(it)),
            None => None,
        },
        maker: Some(to.create_string(its_maker)),
        model: Some(to.create_string(its_model)),
    };
    flat::InJoinGivenNames::create(to, &args)
}

pub(crate) fn sizes<'a>(
    to: &mut To<'a>,
    from: &phone_pictures::Sizes,
) -> WIPOffset<flat::Sizes<'a>> {
    let phone_pictures::Sizes {
        dock: its_dock,
        sheet: its_sheet,
        list: its_list,
        call: its_call,
        look: its_look,
    } = from;
    let args = flat::SizesArgs {
        dock: *its_dock,
        sheet: *its_sheet,
        list: *its_list,
        call: *its_call,
        look: *its_look,
    };
    flat::Sizes::create(to, &args)
}

pub(crate) fn open_page<'a>(
    to: &mut To<'a>,
    from: &phone_core::OpenPage,
) -> WIPOffset<flat::OpenPage<'a>> {
    let mut args = flat::OpenPageArgs::default();
    match from {
        phone_core::OpenPage::Question {
            question: its_question,
            sender: its_sender,
        } => {
            args.variant = flat::OpenPageVariant::Question;
            args.question = Some(to.create_string(its_question.as_str()));
            args.sender = match its_sender {
                Some(it) => Some(to.create_string(it.as_str())),
                None => None,
            };
        }
        phone_core::OpenPage::Approval(its_approval) => {
            args.variant = flat::OpenPageVariant::Approval;
            args.approval = Some(approval_key(to, its_approval));
        }
        phone_core::OpenPage::Notes(its_notes) => {
            args.variant = flat::OpenPageVariant::Notes;
            args.notes = Some(open_notes(to, its_notes));
        }
        phone_core::OpenPage::Document(its_document) => {
            args.variant = flat::OpenPageVariant::Document;
            args.document = Some(open_document(to, its_document));
        }
        phone_core::OpenPage::Card(its_card) => {
            args.variant = flat::OpenPageVariant::Card;
            args.card = Some(in_devices_card_id(to, its_card));
        }
        phone_core::OpenPage::Chat(its_chat) => {
            args.variant = flat::OpenPageVariant::Chat;
            args.chat = Some(open_chat(to, its_chat));
        }
        phone_core::OpenPage::Transcript(its_transcript) => {
            args.variant = flat::OpenPageVariant::Transcript;
            args.transcript = Some(open_transcript(to, its_transcript));
        }
        phone_core::OpenPage::Step(its_step) => {
            args.variant = flat::OpenPageVariant::Step;
            args.step = Some(open_step(to, its_step));
        }
        phone_core::OpenPage::Search(its_chat) => {
            args.variant = flat::OpenPageVariant::Search;
            args.search_chat = *its_chat;
        }
        phone_core::OpenPage::Permissions(its_form) => {
            args.variant = flat::OpenPageVariant::Permissions;
            args.form = Some(permissions_form(to, its_form));
        }
        phone_core::OpenPage::SetupRequest(its_handle) => {
            args.variant = flat::OpenPageVariant::SetupRequest;
            args.handle = *its_handle;
        }
    }
    flat::OpenPage::create(to, &args)
}

pub(crate) fn open_notes<'a>(
    to: &mut To<'a>,
    from: &phone_core::OpenNotes,
) -> WIPOffset<flat::OpenNotes<'a>> {
    let mut args = flat::OpenNotesArgs::default();
    match from {
        phone_core::OpenNotes::On(its_document) => {
            args.variant = flat::OpenNotesVariant::On;
            args.document = Some(in_notes_document(to, its_document));
        }
        phone_core::OpenNotes::Review {
            review: its_review,
            sender: its_sender,
        } => {
            args.variant = flat::OpenNotesVariant::Review;
            args.review = Some(to.create_string(its_review.as_str()));
            args.sender = match its_sender {
                Some(it) => Some(to.create_string(it.as_str())),
                None => None,
            };
        }
    }
    flat::OpenNotes::create(to, &args)
}

pub(crate) fn open_document<'a>(
    to: &mut To<'a>,
    from: &phone_core::OpenDocument,
) -> WIPOffset<flat::OpenDocument<'a>> {
    let mut args = flat::OpenDocumentArgs::default();
    match from {
        phone_core::OpenDocument::Named(its_opening) => {
            args.variant = flat::OpenDocumentVariant::Named;
            args.opening = Some(in_documents_opening(to, (&**its_opening)));
        }
        phone_core::OpenDocument::Linked {
            from: its_from,
            link: its_link,
        } => {
            args.variant = flat::OpenDocumentVariant::Linked;
            args.from = Some(link_in(to, its_from));
            args.link = Some(in_documents_opens(to, (&**its_link)));
        }
        phone_core::OpenDocument::OnBoard {
            fonso: its_fonso,
            target: its_target,
        } => {
            args.variant = flat::OpenDocumentVariant::OnBoard;
            args.fonso = Some(to.create_string(its_fonso.as_str()));
            args.target = Some(in_words_target(to, its_target));
        }
        phone_core::OpenDocument::Attached {
            question: its_question,
            attachment: its_attachment,
        } => {
            args.variant = flat::OpenDocumentVariant::Attached;
            args.question = Some(to.create_string(its_question.as_str()));
            args.attachment = Some(in_question_attachment(to, (&**its_attachment)));
        }
        phone_core::OpenDocument::InChat {
            page: its_page,
            file: its_file,
        } => {
            args.variant = flat::OpenDocumentVariant::InChat;
            args.page = *its_page;
            args.file = Some(in_chat_file_opens(to, (&**its_file)));
        }
        phone_core::OpenDocument::InCall {
            page: its_page,
            opens: its_opens,
        } => {
            args.variant = flat::OpenDocumentVariant::InCall;
            args.page = *its_page;
            args.opens = Some(in_display_opens(to, (&**its_opens)));
        }
        phone_core::OpenDocument::Whole {
            page: its_page,
            row: its_row,
            what: its_what,
        } => {
            args.variant = flat::OpenDocumentVariant::Whole;
            args.page = *its_page;
            args.row = Some(to.create_string(its_row));
            args.what = Some(in_chat_all_of(to, its_what));
        }
        phone_core::OpenDocument::QuestionWhole {
            page: its_page,
            version: its_version,
            text: its_text,
            block: its_block,
            within: its_within,
        } => {
            args.variant = flat::OpenDocumentVariant::QuestionWhole;
            args.page = *its_page;
            args.version = *its_version;
            args.text = Some(in_question_question_text(to, its_text));
            args.block = *its_block;
            args.within = if its_within.is_empty() {
                None
            } else {
                Some({
                    let them: Vec<_> = its_within.iter().map(|it| *it).collect();
                    to.create_vector(&them)
                })
            };
        }
        phone_core::OpenDocument::RoomWhole {
            room: its_room,
            seq: its_seq,
            block: its_block,
            within: its_within,
        } => {
            args.variant = flat::OpenDocumentVariant::RoomWhole;
            args.room = Some(to.create_string(its_room.as_str()));
            args.seq = *its_seq;
            args.block = *its_block;
            args.within = if its_within.is_empty() {
                None
            } else {
                Some({
                    let them: Vec<_> = its_within.iter().map(|it| *it).collect();
                    to.create_vector(&them)
                })
            };
        }
        phone_core::OpenDocument::SentWhole {
            command: its_command,
            block: its_block,
            within: its_within,
        } => {
            args.variant = flat::OpenDocumentVariant::SentWhole;
            args.command = Some(to.create_string(its_command.as_str()));
            args.block = *its_block;
            args.within = if its_within.is_empty() {
                None
            } else {
                Some({
                    let them: Vec<_> = its_within.iter().map(|it| *it).collect();
                    to.create_vector(&them)
                })
            };
        }
        phone_core::OpenDocument::ThreadWhole {
            page: its_page,
            message: its_message,
            block: its_block,
            within: its_within,
        } => {
            args.variant = flat::OpenDocumentVariant::ThreadWhole;
            args.page = *its_page;
            args.message = Some(to.create_string(its_message));
            args.block = *its_block;
            args.within = if its_within.is_empty() {
                None
            } else {
                Some({
                    let them: Vec<_> = its_within.iter().map(|it| *it).collect();
                    to.create_vector(&them)
                })
            };
        }
        phone_core::OpenDocument::Noted(its_document) => {
            args.variant = flat::OpenDocumentVariant::Noted;
            args.document = Some(in_notes_document(to, its_document));
        }
    }
    flat::OpenDocument::create(to, &args)
}

pub(crate) fn in_chat_all_of<'a>(
    to: &mut To<'a>,
    from: &phone_chat::AllOf,
) -> WIPOffset<flat::InChatAllOf<'a>> {
    let mut args = flat::InChatAllOfArgs::default();
    match from {
        phone_chat::AllOf::Block {
            block: its_block,
            within: its_within,
        } => {
            args.variant = flat::InChatAllOfVariant::Block;
            args.block = *its_block;
            args.within = if its_within.is_empty() {
                None
            } else {
                Some({
                    let them: Vec<_> = its_within.iter().map(|it| *it).collect();
                    to.create_vector(&them)
                })
            };
        }
        phone_chat::AllOf::Reply => {
            args.variant = flat::InChatAllOfVariant::Reply;
        }
    }
    flat::InChatAllOf::create(to, &args)
}

pub(crate) fn in_question_question_text<'a>(
    to: &mut To<'a>,
    from: &phone_question::QuestionText,
) -> WIPOffset<flat::InQuestionQuestionText<'a>> {
    let mut args = flat::InQuestionQuestionTextArgs::default();
    match from {
        phone_question::QuestionText::Question => {
            args.variant = flat::InQuestionQuestionTextVariant::Question;
        }
        phone_question::QuestionText::Context => {
            args.variant = flat::InQuestionQuestionTextVariant::Context;
        }
        phone_question::QuestionText::Why => {
            args.variant = flat::InQuestionQuestionTextVariant::Why;
        }
        phone_question::QuestionText::Scope => {
            args.variant = flat::InQuestionQuestionTextVariant::Scope;
        }
        phone_question::QuestionText::Thread(its_index) => {
            args.variant = flat::InQuestionQuestionTextVariant::Thread;
            args.index = *its_index;
        }
    }
    flat::InQuestionQuestionText::create(to, &args)
}

pub(crate) fn open_chat<'a>(
    to: &mut To<'a>,
    from: &phone_core::OpenChat,
) -> WIPOffset<flat::OpenChat<'a>> {
    let phone_core::OpenChat {
        fonso: its_fonso,
        aim: its_aim,
    } = from;
    let args = flat::OpenChatArgs {
        fonso: Some(to.create_string(its_fonso.as_str())),
        aim: Some(in_chat_aim(to, its_aim)),
    };
    flat::OpenChat::create(to, &args)
}

pub(crate) fn in_chat_aim<'a>(
    to: &mut To<'a>,
    from: &phone_chat::Aim,
) -> WIPOffset<flat::InChatAim<'a>> {
    let mut args = flat::InChatAimArgs::default();
    match from {
        phone_chat::Aim::Usual => {
            args.variant = flat::InChatAimVariant::Usual;
        }
        phone_chat::Aim::At {
            goal: its_goal,
            sent: its_sent,
        } => {
            args.variant = flat::InChatAimVariant::At;
            args.goal = Some(in_chat_goal(to, its_goal));
            args.sent = its_sent.as_ref().map(|it| *it);
        }
        phone_chat::Aim::End => {
            args.variant = flat::InChatAimVariant::End;
        }
    }
    flat::InChatAim::create(to, &args)
}

pub(crate) fn in_chat_goal<'a>(
    to: &mut To<'a>,
    from: &phone_chat::Goal,
) -> WIPOffset<flat::InChatGoal<'a>> {
    let mut args = flat::InChatGoalArgs::default();
    match from {
        phone_chat::Goal::Message {
            message: its_message,
        } => {
            args.variant = flat::InChatGoalVariant::Message;
            args.message = Some(to.create_string(its_message));
        }
        phone_chat::Goal::Call { key: its_key } => {
            args.variant = flat::InChatGoalVariant::Call;
            args.key = Some(to.create_string(its_key));
        }
    }
    flat::InChatGoal::create(to, &args)
}

pub(crate) fn open_transcript<'a>(
    to: &mut To<'a>,
    from: &phone_core::OpenTranscript,
) -> WIPOffset<flat::OpenTranscript<'a>> {
    let phone_core::OpenTranscript {
        computer: its_computer,
        harness: its_harness,
        session: its_session,
        title: its_title,
        fonso: its_fonso,
    } = from;
    let args = flat::OpenTranscriptArgs {
        computer: Some(to.create_string(its_computer.as_str())),
        harness: Some(to.create_string(its_harness)),
        session: Some(to.create_string(its_session)),
        title: Some(to.create_string(its_title)),
        fonso: Some(to.create_string(its_fonso.as_str())),
    };
    flat::OpenTranscript::create(to, &args)
}

pub(crate) fn open_step<'a>(
    to: &mut To<'a>,
    from: &phone_core::OpenStep,
) -> WIPOffset<flat::OpenStep<'a>> {
    let phone_core::OpenStep {
        chat: its_chat,
        call: its_call,
    } = from;
    let args = flat::OpenStepArgs {
        chat: *its_chat,
        call: Some(to.create_string(its_call)),
    };
    flat::OpenStep::create(to, &args)
}

pub(crate) fn permissions_form<'a>(
    to: &mut To<'a>,
    from: &phone_core::PermissionsForm,
) -> WIPOffset<flat::PermissionsForm<'a>> {
    let mut args = flat::PermissionsFormArgs::default();
    match from {
        phone_core::PermissionsForm::Holders => {
            args.variant = flat::PermissionsFormVariant::Holders;
        }
        phone_core::PermissionsForm::Holder(its_holder) => {
            args.variant = flat::PermissionsFormVariant::Holder;
            args.holder = Some(in_permissions_holder_key(to, its_holder));
        }
        phone_core::PermissionsForm::Search(its_text) => {
            args.variant = flat::PermissionsFormVariant::Search;
            args.text = Some(to.create_string(its_text));
        }
        phone_core::PermissionsForm::Removal {
            computer: its_computer,
            module: its_module,
            id: its_id,
        } => {
            args.variant = flat::PermissionsFormVariant::Removal;
            args.computer = Some(to.create_string(its_computer.as_str()));
            args.module = Some(to.create_string(its_module));
            args.id = Some(to.create_string(its_id));
        }
    }
    flat::PermissionsForm::create(to, &args)
}

pub(crate) fn in_question_decimal_mark(
    from: &phone_question::DecimalMark,
) -> flat::InQuestionDecimalMark {
    match from {
        phone_question::DecimalMark::Point => flat::InQuestionDecimalMark::Point,
        phone_question::DecimalMark::Comma => flat::InQuestionDecimalMark::Comma,
    }
}

pub(crate) fn phone_network<'a>(
    to: &mut To<'a>,
    from: &phone_core::PhoneNetwork,
) -> WIPOffset<flat::PhoneNetwork<'a>> {
    let phone_core::PhoneNetwork {
        connections: its_connections,
        addresses: its_addresses,
        proxy: its_proxy,
    } = from;
    let args = flat::PhoneNetworkArgs {
        connections: if its_connections.is_empty() {
            None
        } else {
            Some({
                let them: Vec<_> = its_connections.iter().map(|it| *it).collect();
                to.create_vector(&them)
            })
        },
        addresses: if its_addresses.is_empty() {
            None
        } else {
            Some(vector(to, its_addresses.iter(), |to, it| {
                phone_address(to, it)
            }))
        },
        proxy: match its_proxy {
            Some(it) => Some(phone_proxy(to, it)),
            None => None,
        },
    };
    flat::PhoneNetwork::create(to, &args)
}

pub(crate) fn phone_address<'a>(
    to: &mut To<'a>,
    from: &phone_core::PhoneAddress,
) -> WIPOffset<flat::PhoneAddress<'a>> {
    let phone_core::PhoneAddress {
        address: its_address,
        prefix: its_prefix,
    } = from;
    let args = flat::PhoneAddressArgs {
        address: Some({
            let bytes = ip_bytes(its_address);
            to.create_vector(&bytes)
        }),
        prefix: u32::from(*its_prefix),
    };
    flat::PhoneAddress::create(to, &args)
}

pub(crate) fn phone_proxy<'a>(
    to: &mut To<'a>,
    from: &phone_core::PhoneProxy,
) -> WIPOffset<flat::PhoneProxy<'a>> {
    let phone_core::PhoneProxy {
        host: its_host,
        port: its_port,
        exceptions: its_exceptions,
    } = from;
    let args = flat::PhoneProxyArgs {
        host: Some(to.create_string(its_host)),
        port: u32::from(*its_port),
        exceptions: if its_exceptions.is_empty() {
            None
        } else {
            Some(vector(to, its_exceptions.iter(), |to, it| {
                to.create_string(it)
            }))
        },
    };
    flat::PhoneProxy::create(to, &args)
}

pub(crate) fn command<'a>(
    to: &mut To<'a>,
    from: &phone_core::Command,
) -> WIPOffset<flat::Command<'a>> {
    let phone_core::Command {
        id: its_id,
        again: its_again,
        computer: its_computer,
        seen_revision: its_seen_revision,
        kind: its_kind,
    } = from;
    let args = flat::CommandArgs {
        id: *its_id,
        again: *its_again,
        computer: match its_computer {
            Some(it) => Some(to.create_string(it.as_str())),
            None => None,
        },
        seen_revision: its_seen_revision.as_ref().map(|it| *it),
        kind: Some(kind(to, its_kind)),
    };
    flat::Command::create(to, &args)
}

pub(crate) fn kind<'a>(to: &mut To<'a>, from: &phone_core::Kind) -> WIPOffset<flat::Kind<'a>> {
    let mut args = flat::KindArgs::default();
    match from {
        phone_core::Kind::Show(its_view) => {
            args.variant = flat::KindVariant::Show;
            args.view = Some(view(to, its_view));
        }
        phone_core::Kind::CheckComputer => {
            args.variant = flat::KindVariant::CheckComputer;
        }
        phone_core::Kind::Open(its_page) => {
            args.variant = flat::KindVariant::Open;
            args.page = Some(open_page(to, its_page));
        }
        phone_core::Kind::OnPage(its_page, its_input) => {
            args.variant = flat::KindVariant::OnPage;
            args.on_page_page = *its_page;
            args.input = Some(page_input(to, its_input));
        }
        phone_core::Kind::OnDetails(its_fonso, its_what) => {
            args.variant = flat::KindVariant::OnDetails;
            args.fonso = Some(to.create_string(its_fonso.as_str()));
            args.what = Some(on_details(to, its_what));
        }
        phone_core::Kind::OnRoom(its_room, its_what) => {
            args.variant = flat::KindVariant::OnRoom;
            args.room = Some(to.create_string(its_room.as_str()));
            args.on_room_what = Some(on_room(to, its_what));
        }
        phone_core::Kind::Tap(its_tap) => {
            args.variant = flat::KindVariant::Tap;
            args.tap = Some(in_changes_tap(to, its_tap));
        }
        phone_core::Kind::Owe(its_owed) => {
            args.variant = flat::KindVariant::Owe;
            args.owed = Some(in_changes_owed(to, its_owed));
        }
        phone_core::Kind::Account(its_what) => {
            args.variant = flat::KindVariant::Account;
            args.account_what = Some(on_account(to, its_what));
        }
        phone_core::Kind::Told(its_command) => {
            args.variant = flat::KindVariant::Told;
            args.command = *its_command;
        }
        phone_core::Kind::Post(its_post) => {
            args.variant = flat::KindVariant::Post;
            args.post = Some(post(to, its_post));
        }
        phone_core::Kind::Send(its_message) => {
            args.variant = flat::KindVariant::Send;
            args.message = Some(to_fonso(to, its_message));
        }
        phone_core::Kind::OnMessage(its_message, its_what) => {
            args.variant = flat::KindVariant::OnMessage;
            args.on_message_message = Some(to.create_string(its_message.as_str()));
            args.on_message_what = on_message(its_what);
        }
        phone_core::Kind::Dock(its_command) => {
            args.variant = flat::KindVariant::Dock;
            args.dock_command = Some(dock_command(to, its_command));
        }
        phone_core::Kind::BellOrder(its_order) => {
            args.variant = flat::KindVariant::BellOrder;
            args.order = bell_order(its_order);
        }
        phone_core::Kind::Clear(its_rows) => {
            args.variant = flat::KindVariant::Clear;
            args.rows = if its_rows.is_empty() {
                None
            } else {
                Some({
                    let them: Vec<_> = its_rows.iter().map(|it| storage_row(it)).collect();
                    to.create_vector(&them)
                })
            };
        }
        phone_core::Kind::OnRecord(its_page, its_what) => {
            args.variant = flat::KindVariant::OnRecord;
            args.on_record_page = *its_page;
            args.on_record_what = Some(on_record(to, its_what));
        }
        phone_core::Kind::AlertsOf(its_is_on) => {
            args.variant = flat::KindVariant::AlertsOf;
            args.is_on = *its_is_on;
        }
        phone_core::Kind::Draft {
            field: its_field,
            text: its_text,
            edition: its_edition,
            cursor: its_cursor,
            answers: its_answers,
            urgent: its_urgent,
        } => {
            args.variant = flat::KindVariant::Draft;
            args.field = Some(field(to, its_field));
            args.text = Some(to.create_string(its_text));
            args.edition = *its_edition;
            args.cursor = its_cursor.as_ref().map(|it| *it);
            args.answers = its_answers.as_ref().map(|it| *it);
            args.urgent = *its_urgent;
        }
        phone_core::Kind::AddFile {
            field: its_field,
            file: its_file,
        } => {
            args.variant = flat::KindVariant::AddFile;
            args.add_file_field = Some(file_field(to, its_field));
            args.file = Some(in_files_file(to, its_file));
        }
        phone_core::Kind::RemoveFile {
            field: its_field,
            file: its_file,
        } => {
            args.variant = flat::KindVariant::RemoveFile;
            args.remove_file_field = Some(file_field(to, its_field));
            args.remove_file_file = Some(to.create_string(its_file.as_str()));
        }
        phone_core::Kind::Stage {
            staged: its_staged,
            file: its_file,
        } => {
            args.variant = flat::KindVariant::Stage;
            args.staged = *its_staged;
            args.file = Some(in_files_file(to, its_file));
        }
        phone_core::Kind::Unstage { staged: its_staged } => {
            args.variant = flat::KindVariant::Unstage;
            args.staged = *its_staged;
        }
        phone_core::Kind::ReadStaged { staged: its_staged } => {
            args.variant = flat::KindVariant::ReadStaged;
            args.staged = *its_staged;
        }
        phone_core::Kind::Share(its_share) => {
            args.variant = flat::KindVariant::Share;
            args.share = Some(to_share(to, (&**its_share)));
        }
        phone_core::Kind::ReadDraft(its_field) => {
            args.variant = flat::KindVariant::ReadDraft;
            args.field = Some(field(to, its_field));
        }
        phone_core::Kind::Voice(its_what) => {
            args.variant = flat::KindVariant::Voice;
            args.voice_what = Some(on_voice(to, its_what));
        }
        phone_core::Kind::Call(its_call, its_what) => {
            args.variant = flat::KindVariant::Call;
            args.call = Some(call_number(to, its_call));
            args.call_what = Some(on_call(to, its_what));
        }
        phone_core::Kind::ForgetLost => {
            args.variant = flat::KindVariant::ForgetLost;
        }
        phone_core::Kind::Joining(its_what) => {
            args.variant = flat::KindVariant::Joining;
            args.joining_what = Some(on_joining(to, its_what));
        }
        phone_core::Kind::Leave(its_step) => {
            args.variant = flat::KindVariant::Leave;
            args.step = Some(on_leaving(to, its_step));
        }
        phone_core::Kind::RemovePhone(its_review) => {
            args.variant = flat::KindVariant::RemovePhone;
            args.review = *its_review;
        }
        phone_core::Kind::Unpair(its_step) => {
            args.variant = flat::KindVariant::Unpair;
            args.step = Some(on_leaving(to, its_step));
        }
        phone_core::Kind::Removing(its_on_removal) => {
            args.variant = flat::KindVariant::Removing;
            args.on_removal = Some(on_removal(to, its_on_removal));
        }
        phone_core::Kind::Adding(its_on_adding) => {
            args.variant = flat::KindVariant::Adding;
            args.on_adding = Some(on_adding(to, its_on_adding));
        }
        phone_core::Kind::Feature(its_what) => {
            args.variant = flat::KindVariant::Feature;
            args.feature_what = {
                let crossing = crate::OnFeature::of(its_what);
                Some(on_feature(to, (&crossing)))
            };
        }
        phone_core::Kind::KeysAgain => {
            args.variant = flat::KindVariant::KeysAgain;
        }
        phone_core::Kind::SendWhatWaits => {
            args.variant = flat::KindVariant::SendWhatWaits;
        }
        phone_core::Kind::Answer(its_question, its_answer) => {
            args.variant = flat::KindVariant::Answer;
            args.question = *its_question;
            args.answer = Some(answer(to, its_answer));
        }
        phone_core::Kind::Malformed => {
            args.variant = flat::KindVariant::Malformed;
        }
        phone_core::Kind::Layout(its_layout) => {
            args.variant = flat::KindVariant::Layout;
            args.layout = Some(layout(to, its_layout));
        }
        phone_core::Kind::PhoneSpeech(its_phone_speech) => {
            args.variant = flat::KindVariant::PhoneSpeech;
            args.phone_speech = Some(phone_speech(to, its_phone_speech));
        }
        phone_core::Kind::ReportContent(its_content_report) => {
            args.variant = flat::KindVariant::ReportContent;
            args.content_report = Some(content_report(to, its_content_report));
        }
    }
    flat::Kind::create(to, &args)
}

pub(crate) fn page_input<'a>(
    to: &mut To<'a>,
    from: &phone_core::PageInput,
) -> WIPOffset<flat::PageInput<'a>> {
    let mut args = flat::PageInputArgs::default();
    match from {
        phone_core::PageInput::Question(its_what) => {
            args.variant = flat::PageInputVariant::Question;
            args.what = Some(on_question(to, its_what));
        }
        phone_core::PageInput::Approval(its_what) => {
            args.variant = flat::PageInputVariant::Approval;
            args.approval_what = Some(on_approval(to, its_what));
        }
        phone_core::PageInput::Notes(its_what) => {
            args.variant = flat::PageInputVariant::Notes;
            args.notes_what = Some(on_notes(to, its_what));
        }
        phone_core::PageInput::Document(its_what) => {
            args.variant = flat::PageInputVariant::Document;
            args.document_what = Some(on_document(to, its_what));
        }
        phone_core::PageInput::Card(its_what) => {
            args.variant = flat::PageInputVariant::Card;
            args.card_what = Some(on_card(to, its_what));
        }
        phone_core::PageInput::Chat(its_what) => {
            args.variant = flat::PageInputVariant::Chat;
            args.chat_what = Some(on_chat(to, its_what));
        }
        phone_core::PageInput::Commands(its_what) => {
            args.variant = flat::PageInputVariant::Commands;
            args.commands_what = Some(on_commands(to, its_what));
        }
        phone_core::PageInput::Step(its_what) => {
            args.variant = flat::PageInputVariant::Step;
            args.step_what = Some(on_step(to, its_what));
        }
        phone_core::PageInput::Search(its_what) => {
            args.variant = flat::PageInputVariant::Search;
            args.search_what = Some(on_search(to, its_what));
        }
        phone_core::PageInput::Permissions(its_what) => {
            args.variant = flat::PageInputVariant::Permissions;
            args.permissions_what = Some(on_permissions(to, its_what));
        }
    }
    flat::PageInput::create(to, &args)
}

pub(crate) fn on_question<'a>(
    to: &mut To<'a>,
    from: &phone_core::OnQuestion,
) -> WIPOffset<flat::OnQuestion<'a>> {
    let mut args = flat::OnQuestionArgs::default();
    match from {
        phone_core::OnQuestion::Typed {
            field: its_field,
            number: its_number,
            text: its_text,
        } => {
            args.variant = flat::OnQuestionVariant::Typed;
            args.field = Some(in_question_field(to, its_field));
            args.number = *its_number;
            args.text = Some(to.create_string(its_text));
        }
        phone_core::OnQuestion::Chose {
            question: its_question,
            option: its_option,
        } => {
            args.variant = flat::OnQuestionVariant::Chose;
            args.question = match its_question {
                Some(it) => Some(to.create_string(it)),
                None => None,
            };
            args.option = Some(to.create_string(its_option));
        }
        phone_core::OnQuestion::Ticked {
            question: its_question,
            option: its_option,
            on: its_on,
        } => {
            args.variant = flat::OnQuestionVariant::Ticked;
            args.ticked_question = Some(to.create_string(its_question));
            args.option = Some(to.create_string(its_option));
            args.on = *its_on;
        }
        phone_core::OnQuestion::OwnWords {
            question: its_question,
            on: its_on,
        } => {
            args.variant = flat::OnQuestionVariant::OwnWords;
            args.question = match its_question {
                Some(it) => Some(to.create_string(it)),
                None => None,
            };
            args.on = *its_on;
        }
        phone_core::OnQuestion::Stepped {
            question: its_question,
            up: its_up,
        } => {
            args.variant = flat::OnQuestionVariant::Stepped;
            args.stepped_question = Some(to.create_string(its_question));
            args.up = *its_up;
        }
        phone_core::OnQuestion::Send { page: its_page } => {
            args.variant = flat::OnQuestionVariant::Send;
            args.page = *its_page;
        }
        phone_core::OnQuestion::SendWords { page: its_page } => {
            args.variant = flat::OnQuestionVariant::SendWords;
            args.page = *its_page;
        }
        phone_core::OnQuestion::Approve { page: its_page } => {
            args.variant = flat::OnQuestionVariant::Approve;
            args.page = *its_page;
        }
        phone_core::OnQuestion::Decline { page: its_page } => {
            args.variant = flat::OnQuestionVariant::Decline;
            args.page = *its_page;
        }
        phone_core::OnQuestion::AskBack { page: its_page } => {
            args.variant = flat::OnQuestionVariant::AskBack;
            args.page = *its_page;
        }
        phone_core::OnQuestion::Keep => {
            args.variant = flat::OnQuestionVariant::Keep;
        }
        phone_core::OnQuestion::TakeBack => {
            args.variant = flat::OnQuestionVariant::TakeBack;
        }
        phone_core::OnQuestion::Again {
            page: its_page,
            action: its_action,
            confirm: its_confirm,
        } => {
            args.variant = flat::OnQuestionVariant::Again;
            args.page = *its_page;
            args.action = in_question_again_action(its_action);
            args.confirm = *its_confirm;
        }
        phone_core::OnQuestion::CancelAgain { page: its_page } => {
            args.variant = flat::OnQuestionVariant::CancelAgain;
            args.page = *its_page;
        }
        phone_core::OnQuestion::Dismiss { page: its_page } => {
            args.variant = flat::OnQuestionVariant::Dismiss;
            args.page = *its_page;
        }
        phone_core::OnQuestion::Recall => {
            args.variant = flat::OnQuestionVariant::Recall;
        }
        phone_core::OnQuestion::DeleteWords { page: its_page } => {
            args.variant = flat::OnQuestionVariant::DeleteWords;
            args.page = *its_page;
        }
        phone_core::OnQuestion::WithoutNotes => {
            args.variant = flat::OnQuestionVariant::WithoutNotes;
        }
        phone_core::OnQuestion::TryNow => {
            args.variant = flat::OnQuestionVariant::TryNow;
        }
    }
    flat::OnQuestion::create(to, &args)
}

pub(crate) fn on_approval<'a>(
    to: &mut To<'a>,
    from: &phone_core::OnApproval,
) -> WIPOffset<flat::OnApproval<'a>> {
    let mut args = flat::OnApprovalArgs::default();
    match from {
        phone_core::OnApproval::Tap(its_tap) => {
            args.variant = flat::OnApprovalVariant::Tap;
            args.tap = Some(in_approval_tap(to, its_tap));
        }
        phone_core::OnApproval::FieldChanged {
            version: its_version,
            bytes: its_bytes,
        } => {
            args.variant = flat::OnApprovalVariant::FieldChanged;
            args.version = *(&its_version.0);
            args.bytes = (*its_bytes as u64);
        }
        phone_core::OnApproval::Send(its_tap, its_typed) => {
            args.variant = flat::OnApprovalVariant::Send;
            args.tap = Some(in_approval_tap(to, its_tap));
            args.typed = {
                let crossing = crate::examples::typed_secret(its_typed);
                Some(to.create_vector(&(&(&crossing).0)[..]))
            };
        }
        phone_core::OnApproval::Pick {
            version: its_version,
            section: its_section,
            thing: its_thing,
            on: its_on,
        } => {
            args.variant = flat::OnApprovalVariant::Pick;
            args.version = *(&its_version.0);
            args.section = Some(to.create_string(its_section));
            args.thing = Some(to.create_string(its_thing));
            args.on = *its_on;
        }
        phone_core::OnApproval::Allow(its_allow) => {
            args.variant = flat::OnApprovalVariant::Allow;
            args.allow = Some(in_approval_allow(to, its_allow));
        }
        phone_core::OnApproval::Switch {
            version: its_version,
            thing: its_thing,
            on: its_on,
        } => {
            args.variant = flat::OnApprovalVariant::Switch;
            args.version = *(&its_version.0);
            args.thing = Some(to.create_string(its_thing));
            args.on = *its_on;
        }
        phone_core::OnApproval::Length {
            version: its_version,
            length: its_length,
        } => {
            args.variant = flat::OnApprovalVariant::Length;
            args.version = *(&its_version.0);
            args.length = Some(to.create_string(its_length));
        }
        phone_core::OnApproval::Worktrees {
            version: its_version,
            on: its_on,
        } => {
            args.variant = flat::OnApprovalVariant::Worktrees;
            args.version = *(&its_version.0);
            args.on = *its_on;
        }
        phone_core::OnApproval::TextWasRead(its_text) => {
            args.variant = flat::OnApprovalVariant::TextWasRead;
            args.text = *(&its_text.0);
        }
        phone_core::OnApproval::RowsWereRead(its_rows) => {
            args.variant = flat::OnApprovalVariant::RowsWereRead;
            args.rows = *(&its_rows.0);
        }
        phone_core::OnApproval::LookAgain => {
            args.variant = flat::OnApprovalVariant::LookAgain;
        }
        phone_core::OnApproval::ChooseFolder {
            version: its_version,
            option: its_option,
        } => {
            args.variant = flat::OnApprovalVariant::ChooseFolder;
            args.version = *(&its_version.0);
            args.option = Some(to.create_string(its_option));
        }
    }
    flat::OnApproval::create(to, &args)
}

pub(crate) fn in_approval_tap<'a>(
    to: &mut To<'a>,
    from: &phone_approval::Tap,
) -> WIPOffset<flat::InApprovalTap<'a>> {
    let phone_approval::Tap {
        version: its_version,
        choices: its_choices,
        option: its_option,
    } = from;
    let args = flat::InApprovalTapArgs {
        version: *(&its_version.0),
        choices: *(&its_choices.0),
        option: Some(to.create_string(its_option)),
    };
    flat::InApprovalTap::create(to, &args)
}

pub(crate) fn in_approval_allow<'a>(
    to: &mut To<'a>,
    from: &phone_approval::Allow,
) -> WIPOffset<flat::InApprovalAllow<'a>> {
    let phone_approval::Allow {
        version: its_version,
        length: its_length,
        things: its_things,
    } = from;
    let args = flat::InApprovalAllowArgs {
        version: *(&its_version.0),
        length: Some(to.create_string(its_length)),
        things: if its_things.is_empty() {
            None
        } else {
            Some(vector(to, its_things.iter(), |to, it| to.create_string(it)))
        },
    };
    flat::InApprovalAllow::create(to, &args)
}

pub(crate) fn on_notes<'a>(
    to: &mut To<'a>,
    from: &phone_core::OnNotes,
) -> WIPOffset<flat::OnNotes<'a>> {
    let mut args = flat::OnNotesArgs::default();
    match from {
        phone_core::OnNotes::Begin {
            id: its_id,
            kind: its_kind,
            on: its_on,
            version: its_version,
        } => {
            args.variant = flat::OnNotesVariant::Begin;
            args.id = Some(to.create_string(its_id.as_str()));
            args.kind = in_notes_writes(its_kind);
            args.on = Some(selected(to, its_on));
            args.version = Some(to.create_string(its_version));
        }
        phone_core::OnNotes::Kind {
            note: its_note,
            kind: its_kind,
        } => {
            args.variant = flat::OnNotesVariant::Kind;
            args.note = Some(to.create_string(its_note.as_str()));
            args.kind = in_notes_writes(its_kind);
        }
        phone_core::OnNotes::Answer {
            id: its_id,
            note: its_note,
        } => {
            args.variant = flat::OnNotesVariant::Answer;
            args.id = Some(to.create_string(its_id.as_str()));
            args.note = Some(to.create_string(its_note.as_str()));
        }
        phone_core::OnNotes::Mark {
            note: its_note,
            mark: its_mark,
        } => {
            args.variant = flat::OnNotesVariant::Mark;
            args.note = Some(to.create_string(its_note.as_str()));
            args.mark = in_notes_marks(its_mark);
        }
        phone_core::OnNotes::Typed {
            field: its_field,
            edition: its_edition,
            text: its_text,
        } => {
            args.variant = flat::OnNotesVariant::Typed;
            args.field = Some(in_notes_field(to, its_field));
            args.edition = *its_edition;
            args.text = Some(to.create_string(its_text));
        }
        phone_core::OnNotes::Discard(its_draft) => {
            args.variant = flat::OnNotesVariant::Discard;
            args.draft = Some(in_notes_draft(to, its_draft));
        }
        phone_core::OnNotes::SheetClosed => {
            args.variant = flat::OnNotesVariant::SheetClosed;
        }
        phone_core::OnNotes::Saw(its_note) => {
            args.variant = flat::OnNotesVariant::Saw;
            args.note = Some(to.create_string(its_note.as_str()));
        }
        phone_core::OnNotes::Send => {
            args.variant = flat::OnNotesVariant::Send;
        }
        phone_core::OnNotes::TakeBack(its_set) => {
            args.variant = flat::OnNotesVariant::TakeBack;
            args.set = Some(to.create_string(its_set.as_str()));
        }
        phone_core::OnNotes::Delete(its_set) => {
            args.variant = flat::OnNotesVariant::Delete;
            args.set = Some(to.create_string(its_set.as_str()));
        }
        phone_core::OnNotes::TryNow => {
            args.variant = flat::OnNotesVariant::TryNow;
        }
        phone_core::OnNotes::OpenVersion {
            number: its_number,
            shows: its_shows,
            line: its_line,
        } => {
            args.variant = flat::OnNotesVariant::OpenVersion;
            args.number = *its_number;
            args.shows = version_shows(its_shows);
            args.line = its_line.as_ref().map(|it| *it);
        }
        phone_core::OnNotes::CloseVersion => {
            args.variant = flat::OnNotesVariant::CloseVersion;
        }
        phone_core::OnNotes::VersionRows { first: its_first } => {
            args.variant = flat::OnNotesVariant::VersionRows;
            args.first = (*its_first as u64);
        }
    }
    flat::OnNotes::create(to, &args)
}

pub(crate) fn in_notes_writes(from: &phone_notes::Writes) -> flat::InNotesWrites {
    match from {
        phone_notes::Writes::Comment => flat::InNotesWrites::Comment,
        phone_notes::Writes::Question => flat::InNotesWrites::Question,
        phone_notes::Writes::Change => flat::InNotesWrites::Change,
    }
}

pub(crate) fn selected<'a>(
    to: &mut To<'a>,
    from: &phone_core::Selected,
) -> WIPOffset<flat::Selected<'a>> {
    let mut args = flat::SelectedArgs::default();
    match from {
        phone_core::Selected::Between(its_one, its_other) => {
            args.variant = flat::SelectedVariant::Between;
            args.one = Some(in_documents_spot(to, its_one));
            args.other = Some(in_documents_spot(to, its_other));
        }
        phone_core::Selected::Whole => {
            args.variant = flat::SelectedVariant::Whole;
        }
    }
    flat::Selected::create(to, &args)
}

pub(crate) fn in_documents_spot<'a>(
    to: &mut To<'a>,
    from: &phone_documents::Spot,
) -> WIPOffset<flat::InDocumentsSpot<'a>> {
    let phone_documents::Spot {
        piece: its_piece,
        letter: its_letter,
    } = from;
    let args = flat::InDocumentsSpotArgs {
        piece: Some(in_documents_piece(to, its_piece)),
        letter: *its_letter,
    };
    flat::InDocumentsSpot::create(to, &args)
}

pub(crate) fn in_notes_marks(from: &phone_notes::Marks) -> flat::InNotesMarks {
    match from {
        phone_notes::Marks::Open => flat::InNotesMarks::Open,
        phone_notes::Marks::Done => flat::InNotesMarks::Done,
    }
}

pub(crate) fn in_notes_draft<'a>(
    to: &mut To<'a>,
    from: &phone_notes::Draft,
) -> WIPOffset<flat::InNotesDraft<'a>> {
    let mut args = flat::InNotesDraftArgs::default();
    match from {
        phone_notes::Draft::Note(its_note) => {
            args.variant = flat::InNotesDraftVariant::Note;
            args.note = Some(to.create_string(its_note.as_str()));
        }
        phone_notes::Draft::Answer(its_draft) => {
            args.variant = flat::InNotesDraftVariant::Answer;
            args.draft = Some(to.create_string(its_draft.as_str()));
        }
        phone_notes::Draft::Mark(its_note) => {
            args.variant = flat::InNotesDraftVariant::Mark;
            args.note = Some(to.create_string(its_note.as_str()));
        }
    }
    flat::InNotesDraft::create(to, &args)
}

pub(crate) fn on_document<'a>(
    to: &mut To<'a>,
    from: &phone_core::OnDocument,
) -> WIPOffset<flat::OnDocument<'a>> {
    let mut args = flat::OnDocumentArgs::default();
    match from {
        phone_core::OnDocument::Rows {
            text: its_text,
            from: its_from,
        } => {
            args.variant = flat::OnDocumentVariant::Rows;
            args.text = *its_text;
            args.from = Some(rows_from(to, its_from));
        }
        phone_core::OnDocument::MoreAbove { number: its_number } => {
            args.variant = flat::OnDocumentVariant::MoreAbove;
            args.number = *its_number;
        }
        phone_core::OnDocument::MoreBelow { number: its_number } => {
            args.variant = flat::OnDocumentVariant::MoreBelow;
            args.number = *its_number;
        }
        phone_core::OnDocument::LoadAll => {
            args.variant = flat::OnDocumentVariant::LoadAll;
        }
        phone_core::OnDocument::TryAgain => {
            args.variant = flat::OnDocumentVariant::TryAgain;
        }
        phone_core::OnDocument::ShowNewer => {
            args.variant = flat::OnDocumentVariant::ShowNewer;
        }
        phone_core::OnDocument::ShowWeb => {
            args.variant = flat::OnDocumentVariant::ShowWeb;
        }
        phone_core::OnDocument::RunFully => {
            args.variant = flat::OnDocumentVariant::RunFully;
        }
        phone_core::OnDocument::Copy => {
            args.variant = flat::OnDocumentVariant::Copy;
        }
        phone_core::OnDocument::CopyText => {
            args.variant = flat::OnDocumentVariant::CopyText;
        }
    }
    flat::OnDocument::create(to, &args)
}

pub(crate) fn rows_from<'a>(
    to: &mut To<'a>,
    from: &phone_core::RowsFrom,
) -> WIPOffset<flat::RowsFrom<'a>> {
    let mut args = flat::RowsFromArgs::default();
    match from {
        phone_core::RowsFrom::At(its_row) => {
            args.variant = flat::RowsFromVariant::At;
            args.row = *its_row;
        }
        phone_core::RowsFrom::Before(its_row) => {
            args.variant = flat::RowsFromVariant::Before;
            args.row = *its_row;
        }
    }
    flat::RowsFrom::create(to, &args)
}

pub(crate) fn on_card<'a>(
    to: &mut To<'a>,
    from: &phone_core::OnCard,
) -> WIPOffset<flat::OnCard<'a>> {
    let mut args = flat::OnCardArgs::default();
    match from {
        phone_core::OnCard::Tap(its_tap) => {
            args.variant = flat::OnCardVariant::Tap;
            args.tap = Some(in_devices_tap(to, its_tap));
        }
        phone_core::OnCard::CloseField => {
            args.variant = flat::OnCardVariant::CloseField;
        }
        phone_core::OnCard::Typed(its_version, its_text) => {
            args.variant = flat::OnCardVariant::Typed;
            args.version = *(&its_version.0);
            args.text = Some(to.create_string(crate::examples::typed(its_text)));
        }
        phone_core::OnCard::Confirm(its_version) => {
            args.variant = flat::OnCardVariant::Confirm;
            args.version = *(&its_version.0);
        }
    }
    flat::OnCard::create(to, &args)
}

pub(crate) fn in_devices_tap<'a>(
    to: &mut To<'a>,
    from: &phone_devices::Tap,
) -> WIPOffset<flat::InDevicesTap<'a>> {
    let phone_devices::Tap {
        version: its_version,
        button: its_button,
    } = from;
    let args = flat::InDevicesTapArgs {
        version: *(&its_version.0),
        button: in_devices_button(its_button),
    };
    flat::InDevicesTap::create(to, &args)
}

pub(crate) fn in_devices_button(from: &phone_devices::Button) -> flat::InDevicesButton {
    match from {
        phone_devices::Button::No => flat::InDevicesButton::No,
        phone_devices::Button::Yes => flat::InDevicesButton::Yes,
    }
}

pub(crate) fn on_chat<'a>(
    to: &mut To<'a>,
    from: &phone_core::OnChat,
) -> WIPOffset<flat::OnChat<'a>> {
    let mut args = flat::OnChatArgs::default();
    match from {
        phone_core::OnChat::Sees(its_window) => {
            args.variant = flat::OnChatVariant::Sees;
            args.window = Some(in_chat_window(to, its_window));
        }
        phone_core::OnChat::Near {
            on_screen: its_on_screen,
            beside: its_beside,
        } => {
            args.variant = flat::OnChatVariant::Near;
            args.on_screen = if its_on_screen.is_empty() {
                None
            } else {
                Some(vector(to, its_on_screen.iter(), |to, it| {
                    to.create_string(it)
                }))
            };
            args.beside = if its_beside.is_empty() {
                None
            } else {
                Some(vector(to, its_beside.iter(), |to, it| to.create_string(it)))
            };
        }
        phone_core::OnChat::Folds {
            line: its_line,
            open: its_open,
        } => {
            args.variant = flat::OnChatVariant::Folds;
            args.line = Some(to.create_string(its_line));
            args.open = *its_open;
        }
        phone_core::OnChat::Shows(its_level) => {
            args.variant = flat::OnChatVariant::Shows;
            args.level = in_chat_level(its_level);
        }
        phone_core::OnChat::LookFor {
            goal: its_goal,
            sent: its_sent,
        } => {
            args.variant = flat::OnChatVariant::LookFor;
            args.goal = Some(in_chat_goal(to, its_goal));
            args.sent = its_sent.as_ref().map(|it| *it);
        }
        phone_core::OnChat::ToEnd => {
            args.variant = flat::OnChatVariant::ToEnd;
        }
        phone_core::OnChat::TakesBack(its_key) => {
            args.variant = flat::OnChatVariant::TakesBack;
            args.key = Some(to.create_string(its_key));
        }
    }
    flat::OnChat::create(to, &args)
}

pub(crate) fn in_chat_window<'a>(
    to: &mut To<'a>,
    from: &phone_chat::Window,
) -> WIPOffset<flat::InChatWindow<'a>> {
    let phone_chat::Window {
        first: its_first,
        offset: its_offset,
        last: its_last,
        is_at_end: its_is_at_end,
        by_hand: its_by_hand,
    } = from;
    let args = flat::InChatWindowArgs {
        first: Some(to.create_string(its_first)),
        offset: i64::from(*its_offset),
        last: Some(to.create_string(its_last)),
        is_at_end: *its_is_at_end,
        by_hand: *its_by_hand,
    };
    flat::InChatWindow::create(to, &args)
}

pub(crate) fn on_commands<'a>(
    to: &mut To<'a>,
    from: &phone_core::OnCommands,
) -> WIPOffset<flat::OnCommands<'a>> {
    let mut args = flat::OnCommandsArgs::default();
    match from {
        phone_core::OnCommands::Field {
            text: its_text,
            has_more: its_has_more,
        } => {
            args.variant = flat::OnCommandsVariant::Field;
            args.text = Some(to.create_string(its_text));
            args.has_more = *its_has_more;
        }
        phone_core::OnCommands::Pick(its_command) => {
            args.variant = flat::OnCommandsVariant::Pick;
            args.command = Some(in_commands_command_key(to, its_command));
        }
        phone_core::OnCommands::Drop => {
            args.variant = flat::OnCommandsVariant::Drop;
        }
        phone_core::OnCommands::Set {
            key: its_key,
            given: its_given,
        } => {
            args.variant = flat::OnCommandsVariant::Set;
            args.key = Some(to.create_string(its_key));
            args.given = Some(in_commands_given(to, its_given));
        }
        phone_core::OnCommands::Press {
            seen: its_seen,
            held: its_held,
        } => {
            args.variant = flat::OnCommandsVariant::Press;
            args.seen = *(&its_seen.0);
            args.held = *its_held;
        }
        phone_core::OnCommands::Dismiss => {
            args.variant = flat::OnCommandsVariant::Dismiss;
        }
    }
    flat::OnCommands::create(to, &args)
}

pub(crate) fn in_commands_given<'a>(
    to: &mut To<'a>,
    from: &phone_commands::Given,
) -> WIPOffset<flat::InCommandsGiven<'a>> {
    let mut args = flat::InCommandsGivenArgs::default();
    match from {
        phone_commands::Given::Text(its_text) => {
            args.variant = flat::InCommandsGivenVariant::Text;
            args.text = Some(to.create_string(its_text));
        }
        phone_commands::Given::Choice(its_value) => {
            args.variant = flat::InCommandsGivenVariant::Choice;
            args.value = Some(to.create_string(its_value));
        }
        phone_commands::Given::Switch(its_is_on) => {
            args.variant = flat::InCommandsGivenVariant::Switch;
            args.is_on = *its_is_on;
        }
    }
    flat::InCommandsGiven::create(to, &args)
}

pub(crate) fn on_step<'a>(
    to: &mut To<'a>,
    from: &phone_core::OnStep,
) -> WIPOffset<flat::OnStep<'a>> {
    let mut args = flat::OnStepArgs::default();
    match from {
        phone_core::OnStep::Next => {
            args.variant = flat::OnStepVariant::Next;
        }
        phone_core::OnStep::Before => {
            args.variant = flat::OnStepVariant::Before;
        }
        phone_core::OnStep::Again => {
            args.variant = flat::OnStepVariant::Again;
        }
        phone_core::OnStep::Lines {
            text: its_text,
            from: its_from,
        } => {
            args.variant = flat::OnStepVariant::Lines;
            args.text = *its_text;
            args.from = Some(rows_from(to, its_from));
        }
        phone_core::OnStep::Follows(its_on) => {
            args.variant = flat::OnStepVariant::Follows;
            args.on = *its_on;
        }
        phone_core::OnStep::Copy(its_number) => {
            args.variant = flat::OnStepVariant::Copy;
            args.number = *its_number;
        }
        phone_core::OnStep::Share(its_number) => {
            args.variant = flat::OnStepVariant::Share;
            args.number = *its_number;
        }
    }
    flat::OnStep::create(to, &args)
}

pub(crate) fn on_search<'a>(
    to: &mut To<'a>,
    from: &phone_core::OnSearch,
) -> WIPOffset<flat::OnSearch<'a>> {
    let mut args = flat::OnSearchArgs::default();
    match from {
        phone_core::OnSearch::Types(its_text) => {
            args.variant = flat::OnSearchVariant::Types;
            args.text = Some(to.create_string(its_text));
        }
        phone_core::OnSearch::More => {
            args.variant = flat::OnSearchVariant::More;
        }
        phone_core::OnSearch::Again => {
            args.variant = flat::OnSearchVariant::Again;
        }
        phone_core::OnSearch::GoTo(its_text) => {
            args.variant = flat::OnSearchVariant::GoTo;
            args.text = Some(to.create_string(its_text));
        }
    }
    flat::OnSearch::create(to, &args)
}

pub(crate) fn on_permissions<'a>(
    to: &mut To<'a>,
    from: &phone_core::OnPermissions,
) -> WIPOffset<flat::OnPermissions<'a>> {
    let mut args = flat::OnPermissionsArgs::default();
    match from {
        phone_core::OnPermissions::Look(its_form) => {
            args.variant = flat::OnPermissionsVariant::Look;
            args.form = Some(permissions_form(to, its_form));
        }
        phone_core::OnPermissions::Press(its_row) => {
            args.variant = flat::OnPermissionsVariant::Press;
            args.row = Some(to.create_string(its_row.as_str()));
        }
        phone_core::OnPermissions::PressConfirm(its_row, its_computer) => {
            args.variant = flat::OnPermissionsVariant::PressConfirm;
            args.row = Some(to.create_string(its_row.as_str()));
            args.computer = Some(to.create_string(its_computer.as_str()));
        }
        phone_core::OnPermissions::PressConfirmAll(its_holder, its_computer) => {
            args.variant = flat::OnPermissionsVariant::PressConfirmAll;
            args.holder = Some(in_permissions_holder_key(to, its_holder));
            args.computer = Some(to.create_string(its_computer.as_str()));
        }
        phone_core::OnPermissions::Again => {
            args.variant = flat::OnPermissionsVariant::Again;
        }
        phone_core::OnPermissions::Confirm(its_question, its_computer) => {
            args.variant = flat::OnPermissionsVariant::Confirm;
            args.question = *(&its_question.0);
            args.confirm_computer = match its_computer {
                Some(it) => Some(to.create_string(it.as_str())),
                None => None,
            };
        }
        phone_core::OnPermissions::Sign(its_question) => {
            args.variant = flat::OnPermissionsVariant::Sign;
            args.question = *(&its_question.0);
        }
        phone_core::OnPermissions::Dismiss => {
            args.variant = flat::OnPermissionsVariant::Dismiss;
        }
        phone_core::OnPermissions::PutAway(its_said) => {
            args.variant = flat::OnPermissionsVariant::PutAway;
            args.said = *its_said;
        }
        phone_core::OnPermissions::DismissWentBack(its_computer, its_number) => {
            args.variant = flat::OnPermissionsVariant::DismissWentBack;
            args.computer = Some(to.create_string(its_computer.as_str()));
            args.number = *its_number;
        }
    }
    flat::OnPermissions::create(to, &args)
}

pub(crate) fn on_details<'a>(
    to: &mut To<'a>,
    from: &phone_views::OnDetails,
) -> WIPOffset<flat::OnDetails<'a>> {
    let mut args = flat::OnDetailsArgs::default();
    match from {
        phone_views::OnDetails::ReadAnew => {
            args.variant = flat::OnDetailsVariant::ReadAnew;
        }
        phone_views::OnDetails::Older(its_tab) => {
            args.variant = flat::OnDetailsVariant::Older;
            args.tab = in_details_tab(its_tab);
        }
        phone_views::OnDetails::Choose(its_kind) => {
            args.variant = flat::OnDetailsVariant::Choose;
            args.kind = match its_kind {
                Some(it) => Some(in_details_work_kind(to, it)),
                None => None,
            };
        }
        phone_views::OnDetails::Card(its_work) => {
            args.variant = flat::OnDetailsVariant::Card;
            args.work = match its_work {
                Some(it) => Some(in_details_work_key(to, it)),
                None => None,
            };
        }
        phone_views::OnDetails::Work(its_id) => {
            args.variant = flat::OnDetailsVariant::Work;
            args.id = Some(to.create_string(its_id));
        }
    }
    flat::OnDetails::create(to, &args)
}

pub(crate) fn in_details_tab(from: &phone_details::Tab) -> flat::InDetailsTab {
    match from {
        phone_details::Tab::Work => flat::InDetailsTab::Work,
        phone_details::Tab::Asks => flat::InDetailsTab::Asks,
        phone_details::Tab::Timeline => flat::InDetailsTab::Timeline,
    }
}

pub(crate) fn on_room<'a>(
    to: &mut To<'a>,
    from: &phone_views::OnRoom,
) -> WIPOffset<flat::OnRoom<'a>> {
    let mut args = flat::OnRoomArgs::default();
    match from {
        phone_views::OnRoom::Older(its_gap) => {
            args.variant = flat::OnRoomVariant::Older;
            args.gap = *its_gap;
        }
        phone_views::OnRoom::GoTo(its_post) => {
            args.variant = flat::OnRoomVariant::GoTo;
            args.post = *its_post;
        }
        phone_views::OnRoom::Moved => {
            args.variant = flat::OnRoomVariant::Moved;
        }
        phone_views::OnRoom::Read(its_seq) => {
            args.variant = flat::OnRoomVariant::Read;
            args.seq = *its_seq;
        }
        phone_views::OnRoom::Near {
            on_screen: its_on_screen,
            beside: its_beside,
        } => {
            args.variant = flat::OnRoomVariant::Near;
            args.on_screen = if its_on_screen.is_empty() {
                None
            } else {
                Some(vector(to, its_on_screen.iter(), |to, it| {
                    in_rooms_row_key(to, it)
                }))
            };
            args.beside = if its_beside.is_empty() {
                None
            } else {
                Some(vector(to, its_beside.iter(), |to, it| {
                    in_rooms_row_key(to, it)
                }))
            };
        }
    }
    flat::OnRoom::create(to, &args)
}

pub(crate) fn in_changes_tap<'a>(
    to: &mut To<'a>,
    from: &phone_changes::Tap,
) -> WIPOffset<flat::InChangesTap<'a>> {
    let mut args = flat::InChangesTapArgs::default();
    match from {
        phone_changes::Tap::Answer(its_answer_question) => {
            args.variant = flat::InChangesTapVariant::Answer;
            args.answer_question = Some(in_changes_answer_question(to, its_answer_question));
        }
        phone_changes::Tap::Clarify(its_clarify) => {
            args.variant = flat::InChangesTapVariant::Clarify;
            args.clarify = Some(in_changes_clarify(to, its_clarify));
        }
        phone_changes::Tap::KeepForLater(its_keep_for_later) => {
            args.variant = flat::InChangesTapVariant::KeepForLater;
            args.keep_for_later = Some(in_changes_keep_for_later(to, its_keep_for_later));
        }
        phone_changes::Tap::Dismiss(its_dismiss) => {
            args.variant = flat::InChangesTapVariant::Dismiss;
            args.dismiss = Some(in_changes_dismiss(to, its_dismiss));
        }
        phone_changes::Tap::Approve(its_approve) => {
            args.variant = flat::InChangesTapVariant::Approve;
            args.approve = Some(in_changes_approve(to, its_approve));
        }
        phone_changes::Tap::Stop(its_stop) => {
            args.variant = flat::InChangesTapVariant::Stop;
            args.stop = Some(in_changes_stop(to, its_stop));
        }
        phone_changes::Tap::SetDnd(its_set_dnd) => {
            args.variant = flat::InChangesTapVariant::SetDnd;
            args.set_dnd = Some(in_changes_set_dnd(to, its_set_dnd));
        }
        phone_changes::Tap::ClearDnd(its_clear_dnd) => {
            args.variant = flat::InChangesTapVariant::ClearDnd;
            args.clear_dnd = Some(in_changes_clear_dnd(to, its_clear_dnd));
        }
        phone_changes::Tap::CreateRoom(its_create_room) => {
            args.variant = flat::InChangesTapVariant::CreateRoom;
            args.create_room = Some(in_changes_create_room(to, its_create_room));
        }
        phone_changes::Tap::Invite(its_invite) => {
            args.variant = flat::InChangesTapVariant::Invite;
            args.invite = Some(in_changes_invite(to, its_invite));
        }
        phone_changes::Tap::Remove(its_remove) => {
            args.variant = flat::InChangesTapVariant::Remove;
            args.remove = Some(in_changes_remove(to, its_remove));
        }
        phone_changes::Tap::Leave(its_leave) => {
            args.variant = flat::InChangesTapVariant::Leave;
            args.leave = Some(in_changes_leave(to, its_leave));
        }
        phone_changes::Tap::EndRoom(its_end_room) => {
            args.variant = flat::InChangesTapVariant::EndRoom;
            args.end_room = Some(in_changes_end_room(to, its_end_room));
        }
        phone_changes::Tap::AgreeToPost(its_agree_to_post) => {
            args.variant = flat::InChangesTapVariant::AgreeToPost;
            args.agree_to_post = Some(in_changes_agree_to_post(to, its_agree_to_post));
        }
        phone_changes::Tap::RunCommand(its_run_command) => {
            args.variant = flat::InChangesTapVariant::RunCommand;
            args.run_command = Some(in_changes_run_command(to, its_run_command));
        }
        phone_changes::Tap::Unmute(its_unmute) => {
            args.variant = flat::InChangesTapVariant::Unmute;
            args.unmute = Some(in_changes_unmute(to, its_unmute));
        }
        phone_changes::Tap::Revoke(its_revoke) => {
            args.variant = flat::InChangesTapVariant::Revoke;
            args.revoke = Some(in_changes_revoke(to, its_revoke));
        }
        _ => unreachable!("Kotlin never gives this one"),
    }
    flat::InChangesTap::create(to, &args)
}

pub(crate) fn in_changes_answer_question<'a>(
    to: &mut To<'a>,
    from: &phone_changes::AnswerQuestion,
) -> WIPOffset<flat::InChangesAnswerQuestion<'a>> {
    let phone_changes::AnswerQuestion {
        question: its_question,
        revision: its_revision,
        answer: its_answer,
        photos: its_photos,
        notes: its_notes,
    } = from;
    let args = flat::InChangesAnswerQuestionArgs {
        question: Some(to.create_string(its_question)),
        revision: *its_revision,
        answer: Some(in_changes_answers(to, its_answer)),
        photos: if its_photos.is_empty() {
            None
        } else {
            Some(vector(to, its_photos.iter(), |to, it| {
                in_changes_photo(to, it)
            }))
        },
        notes: match its_notes {
            Some(it) => Some(to.create_string((&it.0))),
            None => None,
        },
    };
    flat::InChangesAnswerQuestion::create(to, &args)
}

pub(crate) fn in_changes_answers<'a>(
    to: &mut To<'a>,
    from: &phone_changes::Answers,
) -> WIPOffset<flat::InChangesAnswers<'a>> {
    let mut args = flat::InChangesAnswersArgs::default();
    match from {
        phone_changes::Answers::One(its_words) => {
            args.variant = flat::InChangesAnswersVariant::One;
            args.words = Some(to.create_string(its_words.as_str()));
        }
        phone_changes::Answers::Proposal {
            yes: its_yes,
            reply: its_reply,
        } => {
            args.variant = flat::InChangesAnswersVariant::Proposal;
            args.yes = *its_yes;
            args.reply = match its_reply {
                Some(it) => Some(to.create_string(it.as_str())),
                None => None,
            };
        }
        phone_changes::Answers::Form {
            round: its_round,
            answers: its_answers,
        } => {
            args.variant = flat::InChangesAnswersVariant::Form;
            args.round = *its_round;
            args.answers = if its_answers.is_empty() {
                None
            } else {
                Some(vector(to, its_answers.iter(), |to, it| {
                    pair_of_text_and_in_changes_form_answer(to, (&it.0), (&it.1))
                }))
            };
        }
    }
    flat::InChangesAnswers::create(to, &args)
}

pub(crate) fn in_changes_form_answer<'a>(
    to: &mut To<'a>,
    from: &phone_changes::FormAnswer,
) -> WIPOffset<flat::InChangesFormAnswer<'a>> {
    let mut args = flat::InChangesFormAnswerArgs::default();
    match from {
        phone_changes::FormAnswer::One(its_choice) => {
            args.variant = flat::InChangesFormAnswerVariant::One;
            args.choice = Some(in_changes_choice(to, its_choice));
        }
        phone_changes::FormAnswer::Several(its_choices) => {
            args.variant = flat::InChangesFormAnswerVariant::Several;
            args.choices = if its_choices.is_empty() {
                None
            } else {
                Some(vector(to, its_choices.iter(), |to, it| {
                    in_changes_choice(to, it)
                }))
            };
        }
        phone_changes::FormAnswer::Text(its_words) => {
            args.variant = flat::InChangesFormAnswerVariant::Text;
            args.words = Some(to.create_string(its_words.as_str()));
        }
        phone_changes::FormAnswer::Number(its_number) => {
            args.variant = flat::InChangesFormAnswerVariant::Number;
            args.number = *its_number;
        }
    }
    flat::InChangesFormAnswer::create(to, &args)
}

pub(crate) fn in_changes_choice<'a>(
    to: &mut To<'a>,
    from: &phone_changes::Choice,
) -> WIPOffset<flat::InChangesChoice<'a>> {
    let mut args = flat::InChangesChoiceArgs::default();
    match from {
        phone_changes::Choice::Option(its_text) => {
            args.variant = flat::InChangesChoiceVariant::Option;
            args.text = Some(to.create_string(its_text));
        }
        phone_changes::Choice::Own(its_words) => {
            args.variant = flat::InChangesChoiceVariant::Own;
            args.words = Some(to.create_string(its_words.as_str()));
        }
    }
    flat::InChangesChoice::create(to, &args)
}

pub(crate) fn in_changes_photo<'a>(
    to: &mut To<'a>,
    from: &phone_changes::Photo,
) -> WIPOffset<flat::InChangesPhoto<'a>> {
    let phone_changes::Photo {
        file: its_file,
        name: its_name,
    } = from;
    let args = flat::InChangesPhotoArgs {
        file: Some(to.create_string(its_file)),
        name: Some(to.create_string(its_name)),
    };
    flat::InChangesPhoto::create(to, &args)
}

pub(crate) fn in_changes_clarify<'a>(
    to: &mut To<'a>,
    from: &phone_changes::Clarify,
) -> WIPOffset<flat::InChangesClarify<'a>> {
    let phone_changes::Clarify {
        question: its_question,
        text: its_text,
        photos: its_photos,
    } = from;
    let args = flat::InChangesClarifyArgs {
        question: Some(to.create_string(its_question)),
        text: Some(to.create_string(its_text.as_str())),
        photos: if its_photos.is_empty() {
            None
        } else {
            Some(vector(to, its_photos.iter(), |to, it| {
                in_changes_photo(to, it)
            }))
        },
    };
    flat::InChangesClarify::create(to, &args)
}

pub(crate) fn in_changes_keep_for_later<'a>(
    to: &mut To<'a>,
    from: &phone_changes::KeepForLater,
) -> WIPOffset<flat::InChangesKeepForLater<'a>> {
    let phone_changes::KeepForLater {
        question: its_question,
        keep: its_keep,
    } = from;
    let args = flat::InChangesKeepForLaterArgs {
        question: Some(to.create_string(its_question)),
        keep: Some(in_changes_keep(to, its_keep)),
    };
    flat::InChangesKeepForLater::create(to, &args)
}

pub(crate) fn in_changes_keep<'a>(
    to: &mut To<'a>,
    from: &phone_changes::Keep,
) -> WIPOffset<flat::InChangesKeep<'a>> {
    let mut args = flat::InChangesKeepArgs::default();
    match from {
        phone_changes::Keep::Yes(its_words) => {
            args.variant = flat::InChangesKeepVariant::Yes;
            args.words = match its_words {
                Some(it) => Some(to.create_string(it.as_str())),
                None => None,
            };
        }
        phone_changes::Keep::No => {
            args.variant = flat::InChangesKeepVariant::No;
        }
    }
    flat::InChangesKeep::create(to, &args)
}

pub(crate) fn in_changes_dismiss<'a>(
    to: &mut To<'a>,
    from: &phone_changes::Dismiss,
) -> WIPOffset<flat::InChangesDismiss<'a>> {
    let phone_changes::Dismiss {
        question: its_question,
        revision: its_revision,
        words: its_words,
    } = from;
    let args = flat::InChangesDismissArgs {
        question: Some(to.create_string(its_question)),
        revision: *its_revision,
        words: match its_words {
            Some(it) => Some(to.create_string(it.as_str())),
            None => None,
        },
    };
    flat::InChangesDismiss::create(to, &args)
}

pub(crate) fn in_changes_approve<'a>(
    to: &mut To<'a>,
    from: &phone_changes::Approve,
) -> WIPOffset<flat::InChangesApprove<'a>> {
    let phone_changes::Approve { params: its_params } = from;
    let args = flat::InChangesApproveArgs {
        params: Some(to.create_string(its_params.get())),
    };
    flat::InChangesApprove::create(to, &args)
}

pub(crate) fn in_changes_stop<'a>(
    to: &mut To<'a>,
    from: &phone_changes::Stop,
) -> WIPOffset<flat::InChangesStop<'a>> {
    let phone_changes::Stop {
        harness: its_harness,
        session: its_session,
        run: its_run,
    } = from;
    let args = flat::InChangesStopArgs {
        harness: Some(to.create_string(its_harness)),
        session: Some(to.create_string(its_session)),
        run: Some(to.create_string(its_run)),
    };
    flat::InChangesStop::create(to, &args)
}

pub(crate) fn in_changes_set_dnd<'a>(
    to: &mut To<'a>,
    from: &phone_changes::SetDnd,
) -> WIPOffset<flat::InChangesSetDnd<'a>> {
    let phone_changes::SetDnd {
        whom: its_whom,
        until: its_until,
    } = from;
    let args = flat::InChangesSetDndArgs {
        whom: Some(in_changes_whom(to, its_whom)),
        until: its_until.as_ref().map(|it| *it),
    };
    flat::InChangesSetDnd::create(to, &args)
}

pub(crate) fn in_changes_whom<'a>(
    to: &mut To<'a>,
    from: &phone_changes::Whom,
) -> WIPOffset<flat::InChangesWhom<'a>> {
    let mut args = flat::InChangesWhomArgs::default();
    match from {
        phone_changes::Whom::All => {
            args.variant = flat::InChangesWhomVariant::All;
        }
        phone_changes::Whom::Fonso(its_fonso) => {
            args.variant = flat::InChangesWhomVariant::Fonso;
            args.fonso = Some(to.create_string(its_fonso));
        }
        phone_changes::Whom::Asleep(its_text) => {
            args.variant = flat::InChangesWhomVariant::Asleep;
            args.text = Some(to.create_string(its_text));
        }
    }
    flat::InChangesWhom::create(to, &args)
}

pub(crate) fn in_changes_clear_dnd<'a>(
    to: &mut To<'a>,
    from: &phone_changes::ClearDnd,
) -> WIPOffset<flat::InChangesClearDnd<'a>> {
    let phone_changes::ClearDnd { whom: its_whom } = from;
    let args = flat::InChangesClearDndArgs {
        whom: Some(in_changes_whom(to, its_whom)),
    };
    flat::InChangesClearDnd::create(to, &args)
}

pub(crate) fn in_changes_create_room<'a>(
    to: &mut To<'a>,
    from: &phone_changes::CreateRoom,
) -> WIPOffset<flat::InChangesCreateRoom<'a>> {
    let phone_changes::CreateRoom {
        title: its_title,
        members: its_members,
        open: its_open,
    } = from;
    let args = flat::InChangesCreateRoomArgs {
        title: Some(to.create_string(its_title.as_str())),
        members: if its_members.is_empty() {
            None
        } else {
            Some(vector(to, its_members.iter(), |to, it| {
                in_changes_member(to, it)
            }))
        },
        open: *its_open,
    };
    flat::InChangesCreateRoom::create(to, &args)
}

pub(crate) fn in_changes_member<'a>(
    to: &mut To<'a>,
    from: &phone_changes::Member,
) -> WIPOffset<flat::InChangesMember<'a>> {
    let mut args = flat::InChangesMemberArgs::default();
    match from {
        phone_changes::Member::Id(its_text) => {
            args.variant = flat::InChangesMemberVariant::Id;
            args.text = Some(to.create_string(its_text));
        }
        phone_changes::Member::Name(its_text) => {
            args.variant = flat::InChangesMemberVariant::Name;
            args.text = Some(to.create_string(its_text));
        }
    }
    flat::InChangesMember::create(to, &args)
}

pub(crate) fn in_changes_invite<'a>(
    to: &mut To<'a>,
    from: &phone_changes::Invite,
) -> WIPOffset<flat::InChangesInvite<'a>> {
    let phone_changes::Invite {
        room: its_room,
        member: its_member,
    } = from;
    let args = flat::InChangesInviteArgs {
        room: Some(to.create_string(its_room)),
        member: Some(in_changes_member(to, its_member)),
    };
    flat::InChangesInvite::create(to, &args)
}

pub(crate) fn in_changes_remove<'a>(
    to: &mut To<'a>,
    from: &phone_changes::Remove,
) -> WIPOffset<flat::InChangesRemove<'a>> {
    let phone_changes::Remove {
        room: its_room,
        member: its_member,
    } = from;
    let args = flat::InChangesRemoveArgs {
        room: Some(to.create_string(its_room)),
        member: Some(in_changes_member(to, its_member)),
    };
    flat::InChangesRemove::create(to, &args)
}

pub(crate) fn in_changes_leave<'a>(
    to: &mut To<'a>,
    from: &phone_changes::Leave,
) -> WIPOffset<flat::InChangesLeave<'a>> {
    let phone_changes::Leave { room: its_room } = from;
    let args = flat::InChangesLeaveArgs {
        room: Some(to.create_string(its_room)),
    };
    flat::InChangesLeave::create(to, &args)
}

pub(crate) fn in_changes_end_room<'a>(
    to: &mut To<'a>,
    from: &phone_changes::EndRoom,
) -> WIPOffset<flat::InChangesEndRoom<'a>> {
    let phone_changes::EndRoom { room: its_room } = from;
    let args = flat::InChangesEndRoomArgs {
        room: Some(to.create_string(its_room)),
    };
    flat::InChangesEndRoom::create(to, &args)
}

pub(crate) fn in_changes_agree_to_post<'a>(
    to: &mut To<'a>,
    from: &phone_changes::AgreeToPost,
) -> WIPOffset<flat::InChangesAgreeToPost<'a>> {
    let phone_changes::AgreeToPost {
        room: its_room,
        post: its_post,
    } = from;
    let args = flat::InChangesAgreeToPostArgs {
        room: Some(to.create_string(its_room)),
        post: *its_post,
    };
    flat::InChangesAgreeToPost::create(to, &args)
}

pub(crate) fn in_changes_run_command<'a>(
    to: &mut To<'a>,
    from: &phone_changes::RunCommand,
) -> WIPOffset<flat::InChangesRunCommand<'a>> {
    let phone_changes::RunCommand {
        module: its_module,
        command: its_command,
        subject: its_subject,
        args: its_args,
        preview: its_preview,
    } = from;
    let args = flat::InChangesRunCommandArgs {
        module: Some(to.create_string(its_module)),
        command: Some(to.create_string(its_command)),
        subject: Some(to.create_string(its_subject.get())),
        args: Some(to.create_string(its_args.get())),
        preview: Some(to.create_string(its_preview)),
    };
    flat::InChangesRunCommand::create(to, &args)
}

pub(crate) fn in_changes_unmute<'a>(
    to: &mut To<'a>,
    from: &phone_changes::Unmute,
) -> WIPOffset<flat::InChangesUnmute<'a>> {
    let phone_changes::Unmute { mute: its_mute } = from;
    let args = flat::InChangesUnmuteArgs { mute: *its_mute };
    flat::InChangesUnmute::create(to, &args)
}

pub(crate) fn in_changes_revoke<'a>(
    to: &mut To<'a>,
    from: &phone_changes::Revoke,
) -> WIPOffset<flat::InChangesRevoke<'a>> {
    let phone_changes::Revoke { params: its_params } = from;
    let args = flat::InChangesRevokeArgs {
        params: Some(to.create_string(its_params.get())),
    };
    flat::InChangesRevoke::create(to, &args)
}

pub(crate) fn on_account<'a>(
    to: &mut To<'a>,
    from: &phone_core::OnAccount,
) -> WIPOffset<flat::OnAccount<'a>> {
    let mut args = flat::OnAccountArgs::default();
    match from {
        phone_core::OnAccount::AlertTapped => {
            args.variant = flat::OnAccountVariant::AlertTapped;
        }
        phone_core::OnAccount::AdditionTapped => {
            args.variant = flat::OnAccountVariant::AdditionTapped;
        }
        phone_core::OnAccount::LookAgain => {
            args.variant = flat::OnAccountVariant::LookAgain;
        }
        phone_core::OnAccount::SetUp => {
            args.variant = flat::OnAccountVariant::SetUp;
        }
        phone_core::OnAccount::LeaveSetUp => {
            args.variant = flat::OnAccountVariant::LeaveSetUp;
        }
        phone_core::OnAccount::CancelDeletion(its_deletion) => {
            args.variant = flat::OnAccountVariant::CancelDeletion;
            args.deletion = Some(in_devices_card_id(to, its_deletion));
        }
        phone_core::OnAccount::Delete(its_what) => {
            args.variant = flat::OnAccountVariant::Delete;
            args.what = Some(on_deleting(to, its_what));
        }
        phone_core::OnAccount::SetupAlertTapped => {
            args.variant = flat::OnAccountVariant::SetupAlertTapped;
        }
        phone_core::OnAccount::SetupReturned { visit: its_visit } => {
            args.variant = flat::OnAccountVariant::SetupReturned;
            args.visit = *its_visit;
        }
    }
    flat::OnAccount::create(to, &args)
}

pub(crate) fn on_deleting<'a>(
    to: &mut To<'a>,
    from: &phone_core::OnDeleting,
) -> WIPOffset<flat::OnDeleting<'a>> {
    let mut args = flat::OnDeletingArgs::default();
    match from {
        phone_core::OnDeleting::Open => {
            args.variant = flat::OnDeletingVariant::Open;
        }
        phone_core::OnDeleting::Continue => {
            args.variant = flat::OnDeletingVariant::Continue;
        }
        phone_core::OnDeleting::SignIn(its_way) => {
            args.variant = flat::OnDeletingVariant::SignIn;
            args.way = Some(in_join_sign_in_with(to, its_way));
        }
        phone_core::OnDeleting::EnterCode(its_code) => {
            args.variant = flat::OnDeletingVariant::EnterCode;
            args.code = Some(to.create_string(its_code.expose()));
        }
        phone_core::OnDeleting::SendAgain => {
            args.variant = flat::OnDeletingVariant::SendAgain;
        }
        phone_core::OnDeleting::Held(its_hold) => {
            args.variant = flat::OnDeletingVariant::Held;
            args.hold = *(&its_hold.0);
        }
        phone_core::OnDeleting::LookAgain => {
            args.variant = flat::OnDeletingVariant::LookAgain;
        }
        phone_core::OnDeleting::Back => {
            args.variant = flat::OnDeletingVariant::Back;
        }
    }
    flat::OnDeleting::create(to, &args)
}

pub(crate) fn in_join_sign_in_with<'a>(
    to: &mut To<'a>,
    from: &phone_join::SignInWith,
) -> WIPOffset<flat::InJoinSignInWith<'a>> {
    let mut args = flat::InJoinSignInWithArgs::default();
    match from {
        phone_join::SignInWith::Email(its_address) => {
            args.variant = flat::InJoinSignInWithVariant::Email;
            args.address = Some(to.create_string(its_address.as_str()));
        }
        phone_join::SignInWith::Passkey => {
            args.variant = flat::InJoinSignInWithVariant::Passkey;
        }
        phone_join::SignInWith::GitHub(..) => {
            args.variant = flat::InJoinSignInWithVariant::GitHub;
        }
        phone_join::SignInWith::Google => {
            args.variant = flat::InJoinSignInWithVariant::Google;
        }
        phone_join::SignInWith::Apple(..) => {
            args.variant = flat::InJoinSignInWithVariant::Apple;
        }
    }
    flat::InJoinSignInWith::create(to, &args)
}

pub(crate) fn post<'a>(to: &mut To<'a>, from: &phone_core::Post) -> WIPOffset<flat::Post<'a>> {
    let phone_core::Post {
        room: its_room,
        text: its_text,
        edition: its_edition,
        urgent: its_urgent,
        answers: its_answers,
    } = from;
    let args = flat::PostArgs {
        room: Some(to.create_string(its_room.as_str())),
        text: Some(to.create_string(its_text)),
        edition: *its_edition,
        urgent: *its_urgent,
        answers: its_answers.as_ref().map(|it| *it),
    };
    flat::Post::create(to, &args)
}

pub(crate) fn to_fonso<'a>(
    to: &mut To<'a>,
    from: &phone_core::ToFonso,
) -> WIPOffset<flat::ToFonso<'a>> {
    let phone_core::ToFonso {
        fonso: its_fonso,
        text: its_text,
        edition: its_edition,
        files: its_files,
    } = from;
    let args = flat::ToFonsoArgs {
        fonso: Some(to.create_string(its_fonso.as_str())),
        text: Some(to.create_string(its_text)),
        edition: *its_edition,
        files: if its_files.is_empty() {
            None
        } else {
            Some(vector(to, its_files.iter(), |to, it| {
                to.create_string(it.as_str())
            }))
        },
    };
    flat::ToFonso::create(to, &args)
}

pub(crate) fn on_message(from: &phone_core::OnMessage) -> flat::OnMessage {
    match from {
        phone_core::OnMessage::TryNow => flat::OnMessage::TryNow,
        phone_core::OnMessage::SendAgain => flat::OnMessage::SendAgain,
        phone_core::OnMessage::Edit => flat::OnMessage::Edit,
        phone_core::OnMessage::Delete => flat::OnMessage::Delete,
    }
}

pub(crate) fn dock_command<'a>(
    to: &mut To<'a>,
    from: &phone_views::DockCommand,
) -> WIPOffset<flat::DockCommand<'a>> {
    let mut args = flat::DockCommandArgs::default();
    match from {
        phone_views::DockCommand::Touched(its_on) => {
            args.variant = flat::DockCommandVariant::Touched;
            args.on = *its_on;
        }
        phone_views::DockCommand::Passes(its_fonso) => {
            args.variant = flat::DockCommandVariant::Passes;
            args.fonso = Some(to.create_string(its_fonso.as_str()));
        }
        phone_views::DockCommand::Chosen(its_fonso) => {
            args.variant = flat::DockCommandVariant::Chosen;
            args.fonso = Some(to.create_string(its_fonso.as_str()));
        }
        phone_views::DockCommand::Filter {
            value: its_value,
            is_chosen: its_is_chosen,
        } => {
            args.variant = flat::DockCommandVariant::Filter;
            args.value = Some(filter_value(to, its_value));
            args.is_chosen = *its_is_chosen;
        }
        phone_views::DockCommand::ClearFilter => {
            args.variant = flat::DockCommandVariant::ClearFilter;
        }
    }
    flat::DockCommand::create(to, &args)
}

pub(crate) fn on_record<'a>(
    to: &mut To<'a>,
    from: &phone_core::OnRecord,
) -> WIPOffset<flat::OnRecord<'a>> {
    let mut args = flat::OnRecordArgs::default();
    match from {
        phone_core::OnRecord::Piece(its_number) => {
            args.variant = flat::OnRecordVariant::Piece;
            args.number = *its_number;
        }
        phone_core::OnRecord::Share => {
            args.variant = flat::OnRecordVariant::Share;
        }
    }
    flat::OnRecord::create(to, &args)
}

pub(crate) fn file_field<'a>(
    to: &mut To<'a>,
    from: &phone_core::FileField,
) -> WIPOffset<flat::FileField<'a>> {
    let mut args = flat::FileFieldArgs::default();
    match from {
        phone_core::FileField::Draft(its_field) => {
            args.variant = flat::FileFieldVariant::Draft;
            args.field = Some(field(to, its_field));
        }
        phone_core::FileField::Question(its_question, its_of) => {
            args.variant = flat::FileFieldVariant::Question;
            args.question = Some(to.create_string(its_question.as_str()));
            args.of = in_question_photos_of(its_of);
        }
    }
    flat::FileField::create(to, &args)
}

pub(crate) fn in_question_photos_of(from: &phone_question::PhotosOf) -> flat::InQuestionPhotosOf {
    match from {
        phone_question::PhotosOf::Answer => flat::InQuestionPhotosOf::Answer,
        phone_question::PhotosOf::Back => flat::InQuestionPhotosOf::Back,
    }
}

pub(crate) fn to_share<'a>(
    to: &mut To<'a>,
    from: &phone_core::ToShare,
) -> WIPOffset<flat::ToShare<'a>> {
    let phone_core::ToShare {
        staged: its_staged,
        note: its_note,
        given: its_given,
        to: its_to,
    } = from;
    let args = flat::ToShareArgs {
        staged: *its_staged,
        note: Some(to.create_string(its_note)),
        given: Some(shared(to, its_given)),
        to: if its_to.is_empty() {
            None
        } else {
            Some(vector(to, its_to.iter(), |to, it| share_to(to, it)))
        },
    };
    flat::ToShare::create(to, &args)
}

pub(crate) fn shared<'a>(
    to: &mut To<'a>,
    from: &phone_core::Shared,
) -> WIPOffset<flat::Shared<'a>> {
    let phone_core::Shared {
        title: its_title,
        texts: its_texts,
        files: its_files,
    } = from;
    let args = flat::SharedArgs {
        title: match its_title {
            Some(it) => Some(to.create_string(it)),
            None => None,
        },
        texts: if its_texts.is_empty() {
            None
        } else {
            Some(vector(to, its_texts.iter(), |to, it| to.create_string(it)))
        },
        files: if its_files.is_empty() {
            None
        } else {
            Some(vector(to, its_files.iter(), |to, it| {
                to.create_string(it.as_str())
            }))
        },
    };
    flat::Shared::create(to, &args)
}

pub(crate) fn on_voice<'a>(
    to: &mut To<'a>,
    from: &phone_core::OnVoice,
) -> WIPOffset<flat::OnVoice<'a>> {
    let mut args = flat::OnVoiceArgs::default();
    match from {
        phone_core::OnVoice::Begin {
            recording: its_recording,
            field: its_field,
            cursor: its_cursor,
        } => {
            args.variant = flat::OnVoiceVariant::Begin;
            args.recording = Some(to.create_string(its_recording.as_str()));
            args.field = Some(writing_field(to, its_field));
            args.cursor = its_cursor.as_ref().map(|it| *it);
        }
        phone_core::OnVoice::LetGo(its_recording) => {
            args.variant = flat::OnVoiceVariant::LetGo;
            args.recording = Some(to.create_string(its_recording.as_str()));
        }
        phone_core::OnVoice::CutOff(its_recording) => {
            args.variant = flat::OnVoiceVariant::CutOff;
            args.recording = Some(to.create_string(its_recording.as_str()));
        }
        phone_core::OnVoice::NoMicrophone(its_recording) => {
            args.variant = flat::OnVoiceVariant::NoMicrophone;
            args.recording = Some(to.create_string(its_recording.as_str()));
        }
        phone_core::OnVoice::IsOff(its_recording) => {
            args.variant = flat::OnVoiceVariant::IsOff;
            args.recording = Some(to.create_string(its_recording.as_str()));
        }
        phone_core::OnVoice::Discard(its_recording) => {
            args.variant = flat::OnVoiceVariant::Discard;
            args.recording = Some(to.create_string(its_recording.as_str()));
        }
        phone_core::OnVoice::Use(its_recording) => {
            args.variant = flat::OnVoiceVariant::Use;
            args.recording = Some(to.create_string(its_recording.as_str()));
        }
    }
    flat::OnVoice::create(to, &args)
}

pub(crate) fn on_call<'a>(
    to: &mut To<'a>,
    from: &phone_core::OnCall,
) -> WIPOffset<flat::OnCall<'a>> {
    let mut args = flat::OnCallArgs::default();
    match from {
        phone_core::OnCall::Begin {
            fonso: its_fonso,
            language: its_language,
        } => {
            args.variant = flat::OnCallVariant::Begin;
            args.fonso = Some(to.create_string(its_fonso.as_str()));
            args.language = match its_language {
                Some(it) => Some(to.create_string(it)),
                None => None,
            };
        }
        phone_core::OnCall::Agree(its_text) => {
            args.variant = flat::OnCallVariant::Agree;
            args.text = Some(to.create_string(its_text));
        }
        phone_core::OnCall::Decline(its_text) => {
            args.variant = flat::OnCallVariant::Decline;
            args.text = Some(to.create_string(its_text));
        }
        phone_core::OnCall::NotNow => {
            args.variant = flat::OnCallVariant::NotNow;
        }
        phone_core::OnCall::HangUp => {
            args.variant = flat::OnCallVariant::HangUp;
        }
        phone_core::OnCall::Mute(its_on) => {
            args.variant = flat::OnCallVariant::Mute;
            args.on = *its_on;
        }
        phone_core::OnCall::Resume => {
            args.variant = flat::OnCallVariant::Resume;
        }
        phone_core::OnCall::Camera(its_on) => {
            args.variant = flat::OnCallVariant::Camera;
            args.on = *its_on;
        }
        phone_core::OnCall::TurnCamera => {
            args.variant = flat::OnCallVariant::TurnCamera;
        }
        phone_core::OnCall::Close => {
            args.variant = flat::OnCallVariant::Close;
        }
    }
    flat::OnCall::create(to, &args)
}

pub(crate) fn on_joining<'a>(
    to: &mut To<'a>,
    from: &phone_core::OnJoining,
) -> WIPOffset<flat::OnJoining<'a>> {
    let mut args = flat::OnJoiningArgs::default();
    match from {
        phone_core::OnJoining::SignIn(its_way) => {
            args.variant = flat::OnJoiningVariant::SignIn;
            args.way = Some(in_join_sign_in_with(to, its_way));
        }
        phone_core::OnJoining::SecondAccount(..) => {
            args.variant = flat::OnJoiningVariant::SecondAccount;
        }
        phone_core::OnJoining::EnterCode(its_code) => {
            args.variant = flat::OnJoiningVariant::EnterCode;
            args.code = Some(to.create_string(its_code.expose()));
        }
        phone_core::OnJoining::SendAgain => {
            args.variant = flat::OnJoiningVariant::SendAgain;
        }
        phone_core::OnJoining::TryAgain => {
            args.variant = flat::OnJoiningVariant::TryAgain;
        }
        phone_core::OnJoining::StopWaiting => {
            args.variant = flat::OnJoiningVariant::StopWaiting;
        }
        phone_core::OnJoining::Scanned(its_text) => {
            args.variant = flat::OnJoiningVariant::Scanned;
            args.text = Some(to.create_string(its_text.expose()));
        }
        phone_core::OnJoining::PairItToo => {
            args.variant = flat::OnJoiningVariant::PairItToo;
        }
        phone_core::OnJoining::Accepted(its_yes) => {
            args.variant = flat::OnJoiningVariant::Accepted;
            args.yes = *its_yes;
        }
        phone_core::OnJoining::Confirm(its_computer) => {
            args.variant = flat::OnJoiningVariant::Confirm;
            args.computer = Some(to.create_string(its_computer.as_str()));
        }
        phone_core::OnJoining::Compared {
            code: its_code,
            same: its_same,
        } => {
            args.variant = flat::OnJoiningVariant::Compared;
            args.code = Some(to.create_string(its_code));
            args.same = *its_same;
        }
        phone_core::OnJoining::Stop => {
            args.variant = flat::OnJoiningVariant::Stop;
        }
        phone_core::OnJoining::LookAgain(its_computer) => {
            args.variant = flat::OnJoiningVariant::LookAgain;
            args.computer = Some(to.create_string(its_computer.as_str()));
        }
        phone_core::OnJoining::Rename(its_name) => {
            args.variant = flat::OnJoiningVariant::Rename;
            args.name = Some(to.create_string(its_name));
        }
        phone_core::OnJoining::AcceptOffer {
            offer: its_offer,
            computers: its_computers,
        } => {
            args.variant = flat::OnJoiningVariant::AcceptOffer;
            args.offer = *(&its_offer.0);
            args.computers = if its_computers.is_empty() {
                None
            } else {
                Some(vector(to, its_computers.iter(), |to, it| {
                    to.create_string(it.as_str())
                }))
            };
        }
        phone_core::OnJoining::CloseOffer(its_offer) => {
            args.variant = flat::OnJoiningVariant::CloseOffer;
            args.offer = *(&its_offer.0);
        }
        phone_core::OnJoining::Close => {
            args.variant = flat::OnJoiningVariant::Close;
        }
        phone_core::OnJoining::Returned(its_address) => {
            args.variant = flat::OnJoiningVariant::Returned;
            args.address = Some(to.create_string(its_address.expose()));
        }
    }
    flat::OnJoining::create(to, &args)
}

pub(crate) fn on_leaving<'a>(
    to: &mut To<'a>,
    from: &phone_core::OnLeaving,
) -> WIPOffset<flat::OnLeaving<'a>> {
    let mut args = flat::OnLeavingArgs::default();
    match from {
        phone_core::OnLeaving::Ask => {
            args.variant = flat::OnLeavingVariant::Ask;
        }
        phone_core::OnLeaving::Yes => {
            args.variant = flat::OnLeavingVariant::Yes;
        }
        phone_core::OnLeaving::Anyway(its_review) => {
            args.variant = flat::OnLeavingVariant::Anyway;
            args.review = *its_review;
        }
        phone_core::OnLeaving::Keep => {
            args.variant = flat::OnLeavingVariant::Keep;
        }
    }
    flat::OnLeaving::create(to, &args)
}

pub(crate) fn on_removal<'a>(
    to: &mut To<'a>,
    from: &phone_core::OnRemoval,
) -> WIPOffset<flat::OnRemoval<'a>> {
    let mut args = flat::OnRemovalArgs::default();
    match from {
        phone_core::OnRemoval::SeesTheLine => {
            args.variant = flat::OnRemovalVariant::SeesTheLine;
        }
        phone_core::OnRemoval::Open(its_number) => {
            args.variant = flat::OnRemovalVariant::Open;
            args.number = *its_number;
        }
        phone_core::OnRemoval::Dismiss(its_sheet) => {
            args.variant = flat::OnRemovalVariant::Dismiss;
            args.sheet = Some(in_devices_sheet(to, its_sheet));
        }
        phone_core::OnRemoval::Remove(its_displayed_actions) => {
            args.variant = flat::OnRemovalVariant::Remove;
            args.displayed_actions = Some(in_devices_displayed_actions(to, its_displayed_actions));
        }
        phone_core::OnRemoval::TryAgain(its_displayed_actions) => {
            args.variant = flat::OnRemovalVariant::TryAgain;
            args.displayed_actions = Some(in_devices_displayed_actions(to, its_displayed_actions));
        }
        phone_core::OnRemoval::Done(its_displayed_actions) => {
            args.variant = flat::OnRemovalVariant::Done;
            args.displayed_actions = Some(in_devices_displayed_actions(to, its_displayed_actions));
        }
        phone_core::OnRemoval::OpenTheList(its_displayed_actions) => {
            args.variant = flat::OnRemovalVariant::OpenTheList;
            args.displayed_actions = Some(in_devices_displayed_actions(to, its_displayed_actions));
        }
        phone_core::OnRemoval::OtherConnection(its_displayed_actions, its_number) => {
            args.variant = flat::OnRemovalVariant::OtherConnection;
            args.displayed_actions = Some(in_devices_displayed_actions(to, its_displayed_actions));
            args.number = *its_number;
        }
        phone_core::OnRemoval::List(its_number) => {
            args.variant = flat::OnRemovalVariant::List;
            args.number = *its_number;
        }
    }
    flat::OnRemoval::create(to, &args)
}

pub(crate) fn on_adding<'a>(
    to: &mut To<'a>,
    from: &phone_core::OnAdding,
) -> WIPOffset<flat::OnAdding<'a>> {
    let mut args = flat::OnAddingArgs::default();
    match from {
        phone_core::OnAdding::Open {
            camera: its_camera,
            countries: its_countries,
        } => {
            args.variant = flat::OnAddingVariant::Open;
            args.camera = *its_camera;
            args.countries = if its_countries.is_empty() {
                None
            } else {
                Some(vector(to, its_countries.iter(), |to, it| country(to, it)))
            };
        }
        phone_core::OnAdding::OpenPending { life: its_life } => {
            args.variant = flat::OnAddingVariant::OpenPending;
            args.life = *its_life;
        }
        phone_core::OnAdding::Shown {
            life: its_life,
            removal_drawn: its_removal_drawn,
        } => {
            args.variant = flat::OnAddingVariant::Shown;
            args.life = *its_life;
            args.removal_drawn = *its_removal_drawn;
        }
        phone_core::OnAdding::Scanned {
            life: its_life,
            text: its_text,
        } => {
            args.variant = flat::OnAddingVariant::Scanned;
            args.life = *its_life;
            args.text = Some(to.create_string(its_text.expose()));
        }
        phone_core::OnAdding::Typed {
            life: its_life,
            text: its_text,
        } => {
            args.variant = flat::OnAddingVariant::Typed;
            args.life = *its_life;
            args.text = Some(to.create_string(its_text.expose()));
        }
        phone_core::OnAdding::Camera {
            life: its_life,
            allowed: its_allowed,
        } => {
            args.variant = flat::OnAddingVariant::Camera;
            args.life = *its_life;
            args.allowed = *its_allowed;
        }
        phone_core::OnAdding::Press {
            life: its_life,
            button: its_button,
        } => {
            args.variant = flat::OnAddingVariant::Press;
            args.life = *its_life;
            args.button = *its_button;
        }
        phone_core::OnAdding::Close { life: its_life } => {
            args.variant = flat::OnAddingVariant::Close;
            args.life = *its_life;
        }
    }
    flat::OnAdding::create(to, &args)
}

pub(crate) fn country<'a>(
    to: &mut To<'a>,
    from: &phone_core::Country,
) -> WIPOffset<flat::Country<'a>> {
    let phone_core::Country {
        code: its_code,
        name: its_name,
    } = from;
    let args = flat::CountryArgs {
        code: Some(to.create_string(its_code)),
        name: Some(to.create_string(its_name)),
    };
    flat::Country::create(to, &args)
}

pub(crate) fn on_feature<'a>(
    to: &mut To<'a>,
    from: &crate::OnFeature,
) -> WIPOffset<flat::OnFeature<'a>> {
    let mut args = flat::OnFeatureArgs::default();
    match from {
        crate::OnFeature::Open(its_page) => {
            args.variant = flat::OnFeatureVariant::Open;
            args.page = Some(in_features_open(to, its_page));
        }
        crate::OnFeature::Waits(its_waits) => {
            args.variant = flat::OnFeatureVariant::Waits;
            args.waits = Some(waits_key(to, its_waits));
        }
        crate::OnFeature::Input(its_page, its_input) => {
            args.variant = flat::OnFeatureVariant::Input;
            args.input_page = *its_page;
            args.input = Some(in_features_input(to, its_input));
        }
        crate::OnFeature::Close(its_page) => {
            args.variant = flat::OnFeatureVariant::Close;
            args.close_page = *its_page;
        }
        crate::OnFeature::OnTop(its_page) => {
            args.variant = flat::OnFeatureVariant::OnTop;
            args.on_top_page = its_page.as_ref().map(|it| *it);
        }
        crate::OnFeature::Restored => {
            args.variant = flat::OnFeatureVariant::Restored;
        }
    }
    flat::OnFeature::create(to, &args)
}

pub(crate) fn in_features_input<'a>(
    to: &mut To<'a>,
    from: &phone_all::Input,
) -> WIPOffset<flat::InFeaturesInput<'a>> {
    let mut args = flat::InFeaturesInputArgs::default();
    match from {
        phone_all::Input::Programs(its_on_programs) => {
            args.variant = flat::InFeaturesInputVariant::Programs;
            args.on_programs = Some(in_features_on_programs(to, its_on_programs));
        }
        phone_all::Input::Run(its_on_run) => {
            args.variant = flat::InFeaturesInputVariant::Run;
            args.on_run = Some(in_features_on_run(to, its_on_run));
        }
        phone_all::Input::Budgets(its_on_budgets) => {
            args.variant = flat::InFeaturesInputVariant::Budgets;
            args.on_budgets = Some(in_features_on_budgets(to, its_on_budgets));
        }
        phone_all::Input::SignIns(its_on_sign_ins) => {
            args.variant = flat::InFeaturesInputVariant::SignIns;
            args.on_sign_ins = Some(in_features_on_sign_ins(to, its_on_sign_ins));
        }
        phone_all::Input::Secrets(its_on_secrets) => {
            args.variant = flat::InFeaturesInputVariant::Secrets;
            args.on_secrets = Some(in_features_on_secrets(to, its_on_secrets));
        }
        phone_all::Input::Shells(its_on_shells) => {
            args.variant = flat::InFeaturesInputVariant::Shells;
            args.on_shells = Some(in_features_on_shells(to, its_on_shells));
        }
        phone_all::Input::Verify(its_on_verify) => {
            args.variant = flat::InFeaturesInputVariant::Verify;
            args.on_verify = Some(in_features_on_verify(to, its_on_verify));
        }
        phone_all::Input::Folders(its_on_folders) => {
            args.variant = flat::InFeaturesInputVariant::Folders;
            args.on_folders = Some(in_features_on_folders(to, its_on_folders));
        }
        phone_all::Input::History(its_on_history) => {
            args.variant = flat::InFeaturesInputVariant::History;
            args.on_history = Some(in_features_on_history(to, its_on_history));
        }
        phone_all::Input::Profile(its_on_profile) => {
            args.variant = flat::InFeaturesInputVariant::Profile;
            args.on_profile = Some(in_features_on_profile(to, its_on_profile));
        }
        phone_all::Input::Reach(its_on_reach) => {
            args.variant = flat::InFeaturesInputVariant::Reach;
            args.on_reach = Some(in_features_on_reach(to, its_on_reach));
        }
        phone_all::Input::Hiring(its_on_hiring) => {
            args.variant = flat::InFeaturesInputVariant::Hiring;
            args.on_hiring = Some(in_features_on_hiring(to, its_on_hiring));
        }
        phone_all::Input::Setup(its_on_setup) => {
            args.variant = flat::InFeaturesInputVariant::Setup;
            args.on_setup = Some(in_features_on_setup(to, its_on_setup));
        }
        phone_all::Input::Journey(its_on_journey) => {
            args.variant = flat::InFeaturesInputVariant::Journey;
            args.on_journey = Some(in_features_on_journey(to, its_on_journey));
        }
        phone_all::Input::Automations(its_on_automations) => {
            args.variant = flat::InFeaturesInputVariant::Automations;
            args.on_automations = Some(in_features_on_automations(to, its_on_automations));
        }
        phone_all::Input::Project(its_on_project) => {
            args.variant = flat::InFeaturesInputVariant::Project;
            args.on_project = Some(in_features_on_project(to, its_on_project));
        }
        phone_all::Input::Makeup(its_on_makeup) => {
            args.variant = flat::InFeaturesInputVariant::Makeup;
            args.on_makeup = Some(in_features_on_makeup(to, its_on_makeup));
        }
        phone_all::Input::MakeupPreview(its_on_makeup_preview) => {
            args.variant = flat::InFeaturesInputVariant::MakeupPreview;
            args.on_makeup_preview = Some(in_features_on_makeup_preview(to, its_on_makeup_preview));
        }
        phone_all::Input::Context(its_on_context) => {
            args.variant = flat::InFeaturesInputVariant::Context;
            args.on_context = in_features_on_context(its_on_context);
        }
        phone_all::Input::Notices(its_does) => {
            args.variant = flat::InFeaturesInputVariant::Notices;
            args.does = Some(in_notices_does(to, its_does));
        }
        phone_all::Input::Quotas(its_on_quotas) => {
            args.variant = flat::InFeaturesInputVariant::Quotas;
            args.on_quotas = Some(in_features_on_quotas(to, its_on_quotas));
        }
        phone_all::Input::Panel(its_on_panel) => {
            args.variant = flat::InFeaturesInputVariant::Panel;
            args.on_panel = Some(in_panel_on_panel(to, its_on_panel));
        }
        phone_all::Input::Catalog(its_on_catalog) => {
            args.variant = flat::InFeaturesInputVariant::Catalog;
            args.on_catalog = Some(in_features_on_catalog(to, its_on_catalog));
        }
        phone_all::Input::Connections(its_on_connections) => {
            args.variant = flat::InFeaturesInputVariant::Connections;
            args.on_connections = Some(in_features_on_connections(to, its_on_connections));
        }
        phone_all::Input::Recovery(its_on_recovery) => {
            args.variant = flat::InFeaturesInputVariant::Recovery;
            args.on_recovery = Some(in_features_on_recovery(to, its_on_recovery));
        }
        phone_all::Input::Threads(its_on_thread) => {
            args.variant = flat::InFeaturesInputVariant::Threads;
            args.on_thread = Some(in_threads_on_thread(to, its_on_thread));
        }
        phone_all::Input::Artifacts(its_on_artifacts) => {
            args.variant = flat::InFeaturesInputVariant::Artifacts;
            args.on_artifacts = Some(in_features_on_artifacts(to, its_on_artifacts));
        }
        phone_all::Input::Members(its_did) => {
            args.variant = flat::InFeaturesInputVariant::Members;
            args.did = Some(in_members_did(to, its_did));
        }
        phone_all::Input::Worker(its_on_worker) => {
            args.variant = flat::InFeaturesInputVariant::Worker;
            args.on_worker = Some(in_features_on_worker(to, its_on_worker));
        }
        phone_all::Input::Restore(its_on_restore) => {
            args.variant = flat::InFeaturesInputVariant::Restore;
            args.on_restore = Some(in_features_on_restore(to, its_on_restore));
        }
        phone_all::Input::ComputerDevices(its_on_computer_devices) => {
            args.variant = flat::InFeaturesInputVariant::ComputerDevices;
            args.on_computer_devices =
                Some(in_features_on_computer_devices(to, its_on_computer_devices));
        }
        phone_all::Input::Mail(its_on_mail) => {
            args.variant = flat::InFeaturesInputVariant::Mail;
            args.on_mail = Some(in_mail_on_mail(to, its_on_mail));
        }
        phone_all::Input::AllComputers(its_on_all_computers) => {
            args.variant = flat::InFeaturesInputVariant::AllComputers;
            args.on_all_computers = Some(in_features_on_all_computers(to, its_on_all_computers));
        }
        #[allow(unreachable_patterns)]
        _ => unreachable!("a feature that isn't in the app"),
    }
    flat::InFeaturesInput::create(to, &args)
}

pub(crate) fn in_features_on_programs<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnPrograms,
) -> WIPOffset<flat::InFeaturesOnPrograms<'a>> {
    let mut args = flat::InFeaturesOnProgramsArgs::default();
    match from {
        phone_all::OnPrograms::Refused(its_refused_message) => {
            args.variant = flat::InFeaturesOnProgramsVariant::Refused;
            args.refused_message = Some(in_features_refused_message(to, its_refused_message));
        }
        phone_all::OnPrograms::CardGone(its_card) => {
            args.variant = flat::InFeaturesOnProgramsVariant::CardGone;
            args.card = Some(to.create_string((&its_card.0)));
        }
        phone_all::OnPrograms::InSight(its_list) => {
            args.variant = flat::InFeaturesOnProgramsVariant::InSight;
            args.list = if its_list.is_empty() {
                None
            } else {
                Some(vector(to, its_list.iter(), |to, it| {
                    in_programs_shown(to, it)
                }))
            };
        }
        phone_all::OnPrograms::LookAgain => {
            args.variant = flat::InFeaturesOnProgramsVariant::LookAgain;
        }
        phone_all::OnPrograms::OpenSheet(its_computer, its_program) => {
            args.variant = flat::InFeaturesOnProgramsVariant::OpenSheet;
            args.computer = Some(to.create_string(its_computer.as_str()));
            args.program = Some(in_programs_program(to, its_program));
        }
        phone_all::OnPrograms::Press(its_page, its_button) => {
            args.variant = flat::InFeaturesOnProgramsVariant::Press;
            args.page = *(&its_page.0);
            args.button = in_programs_button(its_button);
        }
    }
    flat::InFeaturesOnPrograms::create(to, &args)
}

pub(crate) fn in_features_on_run<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnRun,
) -> WIPOffset<flat::InFeaturesOnRun<'a>> {
    let mut args = flat::InFeaturesOnRunArgs::default();
    match from {
        phone_all::OnRun::Finger(its_on) => {
            args.variant = flat::InFeaturesOnRunVariant::Finger;
            args.on = *its_on;
        }
        phone_all::OnRun::TextSize(its_percent) => {
            args.variant = flat::InFeaturesOnRunVariant::TextSize;
            args.percent = u32::from(*its_percent);
        }
    }
    flat::InFeaturesOnRun::create(to, &args)
}

pub(crate) fn in_features_on_budgets<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnBudgets,
) -> WIPOffset<flat::InFeaturesOnBudgets<'a>> {
    let mut args = flat::InFeaturesOnBudgetsArgs::default();
    match from {
        phone_all::OnBudgets::Read => {
            args.variant = flat::InFeaturesOnBudgetsVariant::Read;
        }
        phone_all::OnBudgets::Unfold(its_short_list, its_on) => {
            args.variant = flat::InFeaturesOnBudgetsVariant::Unfold;
            args.short_list = in_budgets_short_list(its_short_list);
            args.on = *its_on;
        }
        phone_all::OnBudgets::CheckFonso(its_fonso) => {
            args.variant = flat::InFeaturesOnBudgetsVariant::CheckFonso;
            args.fonso = match its_fonso {
                Some(it) => Some(to.create_string(it.as_str())),
                None => None,
            };
        }
        phone_all::OnBudgets::CheckProject(its_project) => {
            args.variant = flat::InFeaturesOnBudgetsVariant::CheckProject;
            args.project = match its_project {
                Some(it) => Some(to.create_string(it)),
                None => None,
            };
        }
        phone_all::OnBudgets::OpenApproval(its_computer, its_approval) => {
            args.variant = flat::InFeaturesOnBudgetsVariant::OpenApproval;
            args.computer = Some(to.create_string(its_computer.as_str()));
            args.approval = Some(to.create_string(its_approval));
        }
        phone_all::OnBudgets::OpenSignIn {
            computer: its_computer,
            id: its_id,
        } => {
            args.variant = flat::InFeaturesOnBudgetsVariant::OpenSignIn;
            args.computer = Some(to.create_string(its_computer.as_str()));
            args.id = Some(to.create_string(its_id));
        }
    }
    flat::InFeaturesOnBudgets::create(to, &args)
}

pub(crate) fn in_features_on_sign_ins<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnSignIns,
) -> WIPOffset<flat::InFeaturesOnSignIns<'a>> {
    let mut args = flat::InFeaturesOnSignInsArgs::default();
    match from {
        phone_all::OnSignIns::Read => {
            args.variant = flat::InFeaturesOnSignInsVariant::Read;
        }
        phone_all::OnSignIns::RetryVault(its_computer) => {
            args.variant = flat::InFeaturesOnSignInsVariant::RetryVault;
            args.computer = Some(to.create_string(its_computer.as_str()));
        }
        phone_all::OnSignIns::Search(its_text) => {
            args.variant = flat::InFeaturesOnSignInsVariant::Search;
            args.text = Some(to.create_string(its_text));
        }
        phone_all::OnSignIns::Goes(its_sign_ins_at) => {
            args.variant = flat::InFeaturesOnSignInsVariant::Goes;
            args.sign_ins_at = Some(in_features_sign_ins_at(to, its_sign_ins_at));
        }
        phone_all::OnSignIns::Does(its_seen, its_action) => {
            args.variant = flat::InFeaturesOnSignInsVariant::Does;
            args.seen = Some(in_signins_seen(to, its_seen));
            args.action = Some(in_signins_action(to, its_action));
        }
        phone_all::OnSignIns::OpenPlans(its_seen) => {
            args.variant = flat::InFeaturesOnSignInsVariant::OpenPlans;
            args.seen = Some(in_signins_seen(to, its_seen));
        }
        phone_all::OnSignIns::OpenCost(its_seen) => {
            args.variant = flat::InFeaturesOnSignInsVariant::OpenCost;
            args.seen = Some(in_signins_seen(to, its_seen));
        }
        phone_all::OnSignIns::OpenVersions(its_seen) => {
            args.variant = flat::InFeaturesOnSignInsVariant::OpenVersions;
            args.seen = Some(in_signins_seen(to, its_seen));
        }
        phone_all::OnSignIns::CloseSheet => {
            args.variant = flat::InFeaturesOnSignInsVariant::CloseSheet;
        }
        phone_all::OnSignIns::ChoosePlan(its_sheet, its_plan) => {
            args.variant = flat::InFeaturesOnSignInsVariant::ChoosePlan;
            args.sheet = *(&its_sheet.0);
            args.plan = match its_plan {
                Some(it) => Some(to.create_string(it)),
                None => None,
            };
        }
        phone_all::OnSignIns::ChooseCost(its_sheet, its_cost) => {
            args.variant = flat::InFeaturesOnSignInsVariant::ChooseCost;
            args.sheet = *(&its_sheet.0);
            args.cost = in_signins_cost(its_cost);
        }
        phone_all::OnSignIns::ChooseVersion(its_sheet, its_version) => {
            args.variant = flat::InFeaturesOnSignInsVariant::ChooseVersion;
            args.sheet = *(&its_sheet.0);
            args.version = Some(to.create_string(its_version));
        }
        phone_all::OnSignIns::OpenService {
            key: its_key,
            seen: its_seen,
        } => {
            args.variant = flat::InFeaturesOnSignInsVariant::OpenService;
            args.key = Some(in_connections_connection_key(to, its_key));
            args.open_service_seen = Some(to.create_vector(&(&its_seen.0)[..]));
        }
    }
    flat::InFeaturesOnSignIns::create(to, &args)
}

pub(crate) fn in_features_on_secrets<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnSecrets,
) -> WIPOffset<flat::InFeaturesOnSecrets<'a>> {
    let mut args = flat::InFeaturesOnSecretsArgs::default();
    match from {
        phone_all::OnSecrets::Read => {
            args.variant = flat::InFeaturesOnSecretsVariant::Read;
        }
        phone_all::OnSecrets::RetryVault(its_computer) => {
            args.variant = flat::InFeaturesOnSecretsVariant::RetryVault;
            args.computer = Some(to.create_string(its_computer.as_str()));
        }
        phone_all::OnSecrets::Search(its_text) => {
            args.variant = flat::InFeaturesOnSecretsVariant::Search;
            args.text = Some(to.create_string(its_text));
        }
        phone_all::OnSecrets::PutAway(its_number) => {
            args.variant = flat::InFeaturesOnSecretsVariant::PutAway;
            args.number = *its_number;
        }
        phone_all::OnSecrets::Revoke(its_row) => {
            args.variant = flat::InFeaturesOnSecretsVariant::Revoke;
            args.row = Some(in_secrets_row_key(to, its_row));
        }
        phone_all::OnSecrets::RevokeReported(its_report) => {
            args.variant = flat::InFeaturesOnSecretsVariant::RevokeReported;
            args.report = Some(in_secrets_report_key(to, its_report));
        }
        phone_all::OnSecrets::Delete(its_card) => {
            args.variant = flat::InFeaturesOnSecretsVariant::Delete;
            args.card = Some(in_secrets_card_key(to, its_card));
        }
        phone_all::OnSecrets::DeleteElsewhere(its_key) => {
            args.variant = flat::InFeaturesOnSecretsVariant::DeleteElsewhere;
            args.key = Some(in_secrets_elsewhere_key(to, its_key));
        }
        phone_all::OnSecrets::Keep(its_card) => {
            args.variant = flat::InFeaturesOnSecretsVariant::Keep;
            args.card = Some(in_secrets_card_key(to, its_card));
        }
        phone_all::OnSecrets::KeepOn(its_card, its_computer) => {
            args.variant = flat::InFeaturesOnSecretsVariant::KeepOn;
            args.card = Some(in_secrets_card_key(to, its_card));
            args.computer = Some(to.create_string(its_computer.as_str()));
        }
        phone_all::OnSecrets::Pick(its_sheet, its_computer) => {
            args.variant = flat::InFeaturesOnSecretsVariant::Pick;
            args.sheet = *(&its_sheet.0);
            args.computer = Some(to.create_string(its_computer.as_str()));
        }
        phone_all::OnSecrets::KeepPicked(its_sheet, its_computer) => {
            args.variant = flat::InFeaturesOnSecretsVariant::KeepPicked;
            args.sheet = *(&its_sheet.0);
            args.computer = Some(to.create_string(its_computer.as_str()));
        }
        phone_all::OnSecrets::Share(its_card) => {
            args.variant = flat::InFeaturesOnSecretsVariant::Share;
            args.card = Some(in_secrets_card_key(to, its_card));
        }
        phone_all::OnSecrets::Edit(its_card) => {
            args.variant = flat::InFeaturesOnSecretsVariant::Edit;
            args.card = Some(in_secrets_card_key(to, its_card));
        }
        phone_all::OnSecrets::OnEdit(its_seen_edit, its_on_edit) => {
            args.variant = flat::InFeaturesOnSecretsVariant::OnEdit;
            args.seen_edit = Some(in_secrets_seen_edit(to, its_seen_edit));
            args.on_edit = Some(in_secrets_on_edit(to, its_on_edit));
        }
        phone_all::OnSecrets::Add => {
            args.variant = flat::InFeaturesOnSecretsVariant::Add;
        }
        phone_all::OnSecrets::Confirm(its_sheet) => {
            args.variant = flat::InFeaturesOnSecretsVariant::Confirm;
            args.sheet = *(&its_sheet.0);
        }
        phone_all::OnSecrets::Dismiss(its_sheet) => {
            args.variant = flat::InFeaturesOnSecretsVariant::Dismiss;
            args.sheet = *(&its_sheet.0);
        }
        phone_all::OnSecrets::Edits(its_sheet, its_edit) => {
            args.variant = flat::InFeaturesOnSecretsVariant::Edits;
            args.sheet = *(&its_sheet.0);
            args.edit = Some(in_secrets_edit(to, its_edit));
        }
        phone_all::OnSecrets::Types(its_sheet, its_field, its_typed) => {
            args.variant = flat::InFeaturesOnSecretsVariant::Types;
            args.sheet = *(&its_sheet.0);
            args.field = Some(in_secrets_field(to, its_field));
            args.typed = {
                let crossing = crate::examples::typed_secret(its_typed);
                Some(to.create_vector(&(&(&crossing).0)[..]))
            };
        }
        phone_all::OnSecrets::Save(its_sheet) => {
            args.variant = flat::InFeaturesOnSecretsVariant::Save;
            args.sheet = *(&its_sheet.0);
        }
        phone_all::OnSecrets::TryAgain(its_saving) => {
            args.variant = flat::InFeaturesOnSecretsVariant::TryAgain;
            args.saving = Some(to.create_string((&its_saving.0)));
        }
        phone_all::OnSecrets::StartOver(its_saving) => {
            args.variant = flat::InFeaturesOnSecretsVariant::StartOver;
            args.saving = Some(to.create_string((&its_saving.0)));
        }
        phone_all::OnSecrets::AskAgain(its_sheet) => {
            args.variant = flat::InFeaturesOnSecretsVariant::AskAgain;
            args.sheet = *(&its_sheet.0);
        }
        phone_all::OnSecrets::GetKey(its_sheet) => {
            args.variant = flat::InFeaturesOnSecretsVariant::GetKey;
            args.sheet = *(&its_sheet.0);
        }
    }
    flat::InFeaturesOnSecrets::create(to, &args)
}

pub(crate) fn in_secrets_on_edit<'a>(
    to: &mut To<'a>,
    from: &phone_secrets::OnEdit,
) -> WIPOffset<flat::InSecretsOnEdit<'a>> {
    let mut args = flat::InSecretsOnEditArgs::default();
    match from {
        phone_secrets::OnEdit::Website(its_field, its_text) => {
            args.variant = flat::InSecretsOnEditVariant::Website;
            args.field = *(&its_field.0);
            args.text = Some(to.create_string(its_text));
        }
        phone_secrets::OnEdit::Left(its_field) => {
            args.variant = flat::InSecretsOnEditVariant::Left;
            args.field = *(&its_field.0);
        }
        phone_secrets::OnEdit::Add => {
            args.variant = flat::InSecretsOnEditVariant::Add;
        }
        phone_secrets::OnEdit::Remove(its_field) => {
            args.variant = flat::InSecretsOnEditVariant::Remove;
            args.field = *(&its_field.0);
        }
        phone_secrets::OnEdit::CancelWebsites => {
            args.variant = flat::InSecretsOnEditVariant::CancelWebsites;
        }
        phone_secrets::OnEdit::Replace => {
            args.variant = flat::InSecretsOnEditVariant::Replace;
        }
        phone_secrets::OnEdit::CancelReplace => {
            args.variant = flat::InSecretsOnEditVariant::CancelReplace;
        }
        phone_secrets::OnEdit::SaveWebsites => {
            args.variant = flat::InSecretsOnEditVariant::SaveWebsites;
        }
        phone_secrets::OnEdit::ReplaceKey => {
            args.variant = flat::InSecretsOnEditVariant::ReplaceKey;
        }
    }
    flat::InSecretsOnEdit::create(to, &args)
}

pub(crate) fn in_secrets_edit<'a>(
    to: &mut To<'a>,
    from: &phone_secrets::Edit,
) -> WIPOffset<flat::InSecretsEdit<'a>> {
    let mut args = flat::InSecretsEditArgs::default();
    match from {
        phone_secrets::Edit::Kind(its_secret_kind) => {
            args.variant = flat::InSecretsEditVariant::Kind;
            args.secret_kind = in_secrets_secret_kind(its_secret_kind);
        }
        phone_secrets::Edit::Name(its_text) => {
            args.variant = flat::InSecretsEditVariant::Name;
            args.text = Some(to.create_string(its_text));
        }
        phone_secrets::Edit::Address(its_number, its_text) => {
            args.variant = flat::InSecretsEditVariant::Address;
            args.number = (*its_number as u64);
            args.text = Some(to.create_string(its_text));
        }
        phone_secrets::Edit::Path(its_number, its_text) => {
            args.variant = flat::InSecretsEditVariant::Path;
            args.number = (*its_number as u64);
            args.text = Some(to.create_string(its_text));
        }
        phone_secrets::Edit::LeftAddress(its_number) => {
            args.variant = flat::InSecretsEditVariant::LeftAddress;
            args.number = (*its_number as u64);
        }
        phone_secrets::Edit::AddAddress => {
            args.variant = flat::InSecretsEditVariant::AddAddress;
        }
        phone_secrets::Edit::RemoveAddress(its_number) => {
            args.variant = flat::InSecretsEditVariant::RemoveAddress;
            args.number = (*its_number as u64);
        }
        phone_secrets::Edit::Place(its_place_kind) => {
            args.variant = flat::InSecretsEditVariant::Place;
            args.place_kind = in_secrets_place_kind(its_place_kind);
        }
        phone_secrets::Edit::PlaceName(its_text) => {
            args.variant = flat::InSecretsEditVariant::PlaceName;
            args.text = Some(to.create_string(its_text));
        }
        phone_secrets::Edit::Site(its_number, its_text) => {
            args.variant = flat::InSecretsEditVariant::Site;
            args.number = (*its_number as u64);
            args.text = Some(to.create_string(its_text));
        }
        phone_secrets::Edit::LeftSite(its_number) => {
            args.variant = flat::InSecretsEditVariant::LeftSite;
            args.number = (*its_number as u64);
        }
        phone_secrets::Edit::AddSite => {
            args.variant = flat::InSecretsEditVariant::AddSite;
        }
        phone_secrets::Edit::RemoveSite(its_number) => {
            args.variant = flat::InSecretsEditVariant::RemoveSite;
            args.number = (*its_number as u64);
        }
        _ => unreachable!("Kotlin never gives this one"),
    }
    flat::InSecretsEdit::create(to, &args)
}

pub(crate) fn in_features_on_shells<'a>(
    to: &mut To<'a>,
    from: &phone_all::shells::OnShells,
) -> WIPOffset<flat::InFeaturesOnShells<'a>> {
    let mut args = flat::InFeaturesOnShellsArgs::default();
    match from {
        phone_all::shells::OnShells::InFront(its_on) => {
            args.variant = flat::InFeaturesOnShellsVariant::InFront;
            args.on = *its_on;
        }
        phone_all::shells::OnShells::Choose(its_choice) => {
            args.variant = flat::InFeaturesOnShellsVariant::Choose;
            args.choice = in_shells_choice(its_choice);
        }
        phone_all::shells::OnShells::Open(its_command) => {
            args.variant = flat::InFeaturesOnShellsVariant::Open;
            args.command = Some(to.create_string(its_command));
        }
        phone_all::shells::OnShells::Close => {
            args.variant = flat::InFeaturesOnShellsVariant::Close;
        }
        phone_all::shells::OnShells::Stop => {
            args.variant = flat::InFeaturesOnShellsVariant::Stop;
        }
        phone_all::shells::OnShells::LookAt(its_part) => {
            args.variant = flat::InFeaturesOnShellsVariant::LookAt;
            args.part = Some(in_features_part(to, its_part));
        }
        phone_all::shells::OnShells::Copy => {
            args.variant = flat::InFeaturesOnShellsVariant::Copy;
        }
        phone_all::shells::OnShells::Share => {
            args.variant = flat::InFeaturesOnShellsVariant::Share;
        }
    }
    flat::InFeaturesOnShells::create(to, &args)
}

pub(crate) fn in_features_on_verify<'a>(
    to: &mut To<'a>,
    from: &phone_all::verify::OnVerify,
) -> WIPOffset<flat::InFeaturesOnVerify<'a>> {
    let mut args = flat::InFeaturesOnVerifyArgs::default();
    match from {
        phone_all::verify::OnVerify::Touch(its_sheet, its_touch) => {
            args.variant = flat::InFeaturesOnVerifyVariant::Touch;
            args.sheet = *(&its_sheet.0);
            args.touch = in_verify_touch(its_touch);
        }
        phone_all::verify::OnVerify::WasRead(its_sheet) => {
            args.variant = flat::InFeaturesOnVerifyVariant::WasRead;
            args.sheet = *(&its_sheet.0);
        }
    }
    flat::InFeaturesOnVerify::create(to, &args)
}

pub(crate) fn in_verify_touch(from: &phone_verify::Touch) -> flat::InVerifyTouch {
    match from {
        phone_verify::Touch::Approve => flat::InVerifyTouch::Approve,
        phone_verify::Touch::Decline => flat::InVerifyTouch::Decline,
        phone_verify::Touch::Close => flat::InVerifyTouch::Close,
        phone_verify::Touch::Back => flat::InVerifyTouch::Back,
        phone_verify::Touch::Beside => flat::InVerifyTouch::Beside,
    }
}

pub(crate) fn in_features_on_folders<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnFolders,
) -> WIPOffset<flat::InFeaturesOnFolders<'a>> {
    let mut args = flat::InFeaturesOnFoldersArgs::default();
    match from {
        phone_all::OnFolders::Look => {
            args.variant = flat::InFeaturesOnFoldersVariant::Look;
        }
        phone_all::OnFolders::Press(its_row) => {
            args.variant = flat::InFeaturesOnFoldersVariant::Press;
            args.row = Some(to.create_string(its_row.as_str()));
        }
        phone_all::OnFolders::Approve(its_sheet) => {
            args.variant = flat::InFeaturesOnFoldersVariant::Approve;
            args.sheet = *(&its_sheet.0);
        }
        phone_all::OnFolders::Dismiss => {
            args.variant = flat::InFeaturesOnFoldersVariant::Dismiss;
        }
    }
    flat::InFeaturesOnFolders::create(to, &args)
}

pub(crate) fn in_features_on_history<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnHistory,
) -> WIPOffset<flat::InFeaturesOnHistory<'a>> {
    let mut args = flat::InFeaturesOnHistoryArgs::default();
    match from {
        phone_all::OnHistory::Refresh => {
            args.variant = flat::InFeaturesOnHistoryVariant::Refresh;
        }
        phone_all::OnHistory::More => {
            args.variant = flat::InFeaturesOnHistoryVariant::More;
        }
        phone_all::OnHistory::ChooseBy(its_whose) => {
            args.variant = flat::InFeaturesOnHistoryVariant::ChooseBy;
            args.whose = in_history_whose(its_whose);
        }
        phone_all::OnHistory::ChooseFonso(its_fonso) => {
            args.variant = flat::InFeaturesOnHistoryVariant::ChooseFonso;
            args.fonso = match its_fonso {
                Some(it) => Some(to.create_string(it.as_str())),
                None => None,
            };
        }
        phone_all::OnHistory::ShowAll => {
            args.variant = flat::InFeaturesOnHistoryVariant::ShowAll;
        }
        phone_all::OnHistory::Open(its_row) => {
            args.variant = flat::InFeaturesOnHistoryVariant::Open;
            args.row = Some(to.create_string(its_row.as_str()));
        }
        phone_all::OnHistory::Close => {
            args.variant = flat::InFeaturesOnHistoryVariant::Close;
        }
        phone_all::OnHistory::PressDelete(its_computer) => {
            args.variant = flat::InFeaturesOnHistoryVariant::PressDelete;
            args.computer = Some(to.create_string(its_computer.as_str()));
        }
        phone_all::OnHistory::Delete(its_question) => {
            args.variant = flat::InFeaturesOnHistoryVariant::Delete;
            args.question = *(&its_question.0);
        }
        phone_all::OnHistory::Dismiss => {
            args.variant = flat::InFeaturesOnHistoryVariant::Dismiss;
        }
        phone_all::OnHistory::PutAway(its_computer) => {
            args.variant = flat::InFeaturesOnHistoryVariant::PutAway;
            args.computer = Some(to.create_string(its_computer.as_str()));
        }
    }
    flat::InFeaturesOnHistory::create(to, &args)
}

pub(crate) fn in_features_on_profile<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnProfile,
) -> WIPOffset<flat::InFeaturesOnProfile<'a>> {
    let mut args = flat::InFeaturesOnProfileArgs::default();
    match from {
        phone_all::OnProfile::ShowsKnown(its_on) => {
            args.variant = flat::InFeaturesOnProfileVariant::ShowsKnown;
            args.on = *its_on;
        }
        phone_all::OnProfile::Save(its_change) => {
            args.variant = flat::InFeaturesOnProfileVariant::Save;
            args.change = Some(in_profile_change(to, its_change));
        }
    }
    flat::InFeaturesOnProfile::create(to, &args)
}

pub(crate) fn in_profile_change<'a>(
    to: &mut To<'a>,
    from: &phone_profile::Change,
) -> WIPOffset<flat::InProfileChange<'a>> {
    let mut args = flat::InProfileChangeArgs::default();
    match from {
        phone_profile::Change::Name(its_text) => {
            args.variant = flat::InProfileChangeVariant::Name;
            args.text = Some(to.create_string(its_text));
        }
        phone_profile::Change::Called(its_text) => {
            args.variant = flat::InProfileChangeVariant::Called;
            args.text = Some(to.create_string(its_text));
        }
        phone_profile::Change::Pronouns(its_text) => {
            args.variant = flat::InProfileChangeVariant::Pronouns;
            args.text = Some(to.create_string(its_text));
        }
        phone_profile::Change::Technical(its_technical) => {
            args.variant = flat::InProfileChangeVariant::Technical;
            args.technical = in_profile_technical(its_technical);
        }
        phone_profile::Change::ReplyLength(its_reply_length) => {
            args.variant = flat::InProfileChangeVariant::ReplyLength;
            args.reply_length = in_profile_reply_length(its_reply_length);
        }
        phone_profile::Change::TimeZone(its_text) => {
            args.variant = flat::InProfileChangeVariant::TimeZone;
            args.time_zone_text = match its_text {
                Some(it) => Some(to.create_string(it)),
                None => None,
            };
        }
        phone_profile::Change::Knows(its_scope, its_text) => {
            args.variant = flat::InProfileChangeVariant::Knows;
            args.scope = Some(in_profile_scope(to, its_scope));
            args.text = Some(to.create_string(its_text));
        }
    }
    flat::InProfileChange::create(to, &args)
}

pub(crate) fn in_features_on_reach<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnReach,
) -> WIPOffset<flat::InFeaturesOnReach<'a>> {
    let mut args = flat::InFeaturesOnReachArgs::default();
    match from {
        phone_all::OnReach::GoTo(its_reach_at) => {
            args.variant = flat::InFeaturesOnReachVariant::GoTo;
            args.reach_at = Some(in_features_reach_at(to, its_reach_at));
        }
        phone_all::OnReach::Look => {
            args.variant = flat::InFeaturesOnReachVariant::Look;
        }
    }
    flat::InFeaturesOnReach::create(to, &args)
}

pub(crate) fn in_features_on_hiring<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnHiring,
) -> WIPOffset<flat::InFeaturesOnHiring<'a>> {
    let mut args = flat::InFeaturesOnHiringArgs::default();
    match from {
        phone_all::OnHiring::Look(its_picker) => {
            args.variant = flat::InFeaturesOnHiringVariant::Look;
            args.picker = its_picker.as_ref().map(|it| in_features_picker(it));
        }
        phone_all::OnHiring::Search { text: its_text } => {
            args.variant = flat::InFeaturesOnHiringVariant::Search;
            args.text = Some(to.create_string(its_text));
        }
        phone_all::OnHiring::Project { id: its_id } => {
            args.variant = flat::InFeaturesOnHiringVariant::Project;
            args.id = Some(to.create_string(its_id));
        }
        phone_all::OnHiring::Workspace { id: its_id } => {
            args.variant = flat::InFeaturesOnHiringVariant::Workspace;
            args.workspace_id = match its_id {
                Some(it) => Some(to.create_string(it)),
                None => None,
            };
        }
        phone_all::OnHiring::WorkspaceHead { id: its_id } => {
            args.variant = flat::InFeaturesOnHiringVariant::WorkspaceHead;
            args.id = Some(to.create_string(its_id));
        }
        phone_all::OnHiring::Make(its_value) => {
            args.variant = flat::InFeaturesOnHiringVariant::Make;
            args.value = Some(in_features_place_to_make(to, its_value));
        }
        phone_all::OnHiring::Computer { key: its_key } => {
            args.variant = flat::InFeaturesOnHiringVariant::Computer;
            args.key = Some(to.create_string(its_key.as_str()));
        }
        phone_all::OnHiring::Typed {
            field: its_field,
            number: its_number,
            text: its_text,
        } => {
            args.variant = flat::InFeaturesOnHiringVariant::Typed;
            args.field = in_hiring_field(its_field);
            args.number = *its_number;
            args.text = Some(to.create_string(its_text.as_str()));
        }
        phone_all::OnHiring::Persona { id: its_id } => {
            args.variant = flat::InFeaturesOnHiringVariant::Persona;
            args.id = Some(to.create_string(its_id));
        }
        phone_all::OnHiring::ProposedPersona => {
            args.variant = flat::InFeaturesOnHiringVariant::ProposedPersona;
        }
        phone_all::OnHiring::ReportsTo(its_fonso) => {
            args.variant = flat::InFeaturesOnHiringVariant::ReportsTo;
            args.fonso = match its_fonso {
                Some(it) => Some(to.create_string(it.as_str())),
                None => None,
            };
        }
        phone_all::OnHiring::Runner { id: its_id } => {
            args.variant = flat::InFeaturesOnHiringVariant::Runner;
            args.id = Some(to.create_string(its_id));
        }
        phone_all::OnHiring::Model {
            provider: its_provider,
            model: its_model,
        } => {
            args.variant = flat::InFeaturesOnHiringVariant::Model;
            args.provider = Some(to.create_string(its_provider));
            args.model = Some(to.create_string(its_model));
        }
        phone_all::OnHiring::Another => {
            args.variant = flat::InFeaturesOnHiringVariant::Another;
        }
        phone_all::OnHiring::Looks { open: its_open } => {
            args.variant = flat::InFeaturesOnHiringVariant::Looks;
            args.open = *its_open;
        }
        phone_all::OnHiring::Kind { kind: its_kind } => {
            args.variant = flat::InFeaturesOnHiringVariant::Kind;
            args.kind = Some(to.create_string(its_kind));
        }
        phone_all::OnHiring::Hire { page: its_page } => {
            args.variant = flat::InFeaturesOnHiringVariant::Hire;
            args.page = *its_page;
        }
        phone_all::OnHiring::TryAgain => {
            args.variant = flat::InFeaturesOnHiringVariant::TryAgain;
        }
        phone_all::OnHiring::Back => {
            args.variant = flat::InFeaturesOnHiringVariant::Back;
        }
        phone_all::OnHiring::Seen => {
            args.variant = flat::InFeaturesOnHiringVariant::Seen;
        }
        phone_all::OnHiring::TryAgainOf { key: its_key } => {
            args.variant = flat::InFeaturesOnHiringVariant::TryAgainOf;
            args.key = Some(to.create_string(its_key));
        }
        phone_all::OnHiring::SeenOf { key: its_key } => {
            args.variant = flat::InFeaturesOnHiringVariant::SeenOf;
            args.key = Some(to.create_string(its_key));
        }
    }
    flat::InFeaturesOnHiring::create(to, &args)
}

pub(crate) fn in_hiring_field(from: &phone_hiring::Field) -> flat::InHiringField {
    match from {
        phone_hiring::Field::Purpose => flat::InHiringField::Purpose,
        phone_hiring::Field::Name => flat::InHiringField::Name,
    }
}

pub(crate) fn in_features_on_setup<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnSetup,
) -> WIPOffset<flat::InFeaturesOnSetup<'a>> {
    let mut args = flat::InFeaturesOnSetupArgs::default();
    match from {
        phone_all::OnSetup::Turn(its_place) => {
            args.variant = flat::InFeaturesOnSetupVariant::Turn;
            args.place = in_setup_place(its_place);
        }
        phone_all::OnSetup::Zone(its_zone) => {
            args.variant = flat::InFeaturesOnSetupVariant::Zone;
            args.zone = Some(in_setup_zone(to, its_zone));
        }
        phone_all::OnSetup::ReadAnew => {
            args.variant = flat::InFeaturesOnSetupVariant::ReadAnew;
        }
        phone_all::OnSetup::OpenPlan => {
            args.variant = flat::InFeaturesOnSetupVariant::OpenPlan;
        }
        phone_all::OnSetup::ClosePlan => {
            args.variant = flat::InFeaturesOnSetupVariant::ClosePlan;
        }
        phone_all::OnSetup::Apply {
            generation: its_generation,
            button: its_button,
        } => {
            args.variant = flat::InFeaturesOnSetupVariant::Apply;
            args.generation = *its_generation;
            args.button = in_setup_apply_button(its_button);
        }
        phone_all::OnSetup::OpenMove => {
            args.variant = flat::InFeaturesOnSetupVariant::OpenMove;
        }
        phone_all::OnSetup::CloseMove => {
            args.variant = flat::InFeaturesOnSetupVariant::CloseMove;
        }
        phone_all::OnSetup::ChooseHarness {
            harness: its_harness,
        } => {
            args.variant = flat::InFeaturesOnSetupVariant::ChooseHarness;
            args.harness = Some(to.create_string(its_harness));
        }
        phone_all::OnSetup::ChooseModel(its_model) => {
            args.variant = flat::InFeaturesOnSetupVariant::ChooseModel;
            args.model = Some(in_setup_model(to, its_model));
        }
        phone_all::OnSetup::BackInMove => {
            args.variant = flat::InFeaturesOnSetupVariant::BackInMove;
        }
        phone_all::OnSetup::NoticeShown(its_question) => {
            args.variant = flat::InFeaturesOnSetupVariant::NoticeShown;
            args.question = *(&its_question.0);
        }
        phone_all::OnSetup::Confirm(its_question) => {
            args.variant = flat::InFeaturesOnSetupVariant::Confirm;
            args.question = *(&its_question.0);
        }
        phone_all::OnSetup::TryAgain { switch: its_switch } => {
            args.variant = flat::InFeaturesOnSetupVariant::TryAgain;
            args.switch_it = Some(to.create_string(its_switch));
        }
        phone_all::OnSetup::StopMove { switch: its_switch } => {
            args.variant = flat::InFeaturesOnSetupVariant::StopMove;
            args.switch_it = Some(to.create_string(its_switch));
        }
        phone_all::OnSetup::Quieten(its_quiet_kind, its_until) => {
            args.variant = flat::InFeaturesOnSetupVariant::Quieten;
            args.quiet_kind = in_setup_quiet_kind(its_quiet_kind);
            args.until = in_setup_until(its_until);
        }
        phone_all::OnSetup::EndQuiet(its_quiet_kind) => {
            args.variant = flat::InFeaturesOnSetupVariant::EndQuiet;
            args.quiet_kind = in_setup_quiet_kind(its_quiet_kind);
        }
    }
    flat::InFeaturesOnSetup::create(to, &args)
}

pub(crate) fn in_features_on_journey<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnJourney,
) -> WIPOffset<flat::InFeaturesOnJourney<'a>> {
    let mut args = flat::InFeaturesOnJourneyArgs::default();
    match from {
        phone_all::OnJourney::InFront(its_on) => {
            args.variant = flat::InFeaturesOnJourneyVariant::InFront;
            args.on = *its_on;
        }
        phone_all::OnJourney::OpenSheet => {
            args.variant = flat::InFeaturesOnJourneyVariant::OpenSheet;
        }
        phone_all::OnJourney::CloseSheet => {
            args.variant = flat::InFeaturesOnJourneyVariant::CloseSheet;
        }
        phone_all::OnJourney::ReadAgain => {
            args.variant = flat::InFeaturesOnJourneyVariant::ReadAgain;
        }
        phone_all::OnJourney::Pick(its_member) => {
            args.variant = flat::InFeaturesOnJourneyVariant::Pick;
            args.member = Some(to.create_string(its_member));
        }
        phone_all::OnJourney::Start(its_stamp) => {
            args.variant = flat::InFeaturesOnJourneyVariant::Start;
            args.stamp = *(&its_stamp.0);
        }
        phone_all::OnJourney::Stop(its_cut) => {
            args.variant = flat::InFeaturesOnJourneyVariant::Stop;
            args.cut = Some(to.create_string(its_cut));
        }
    }
    flat::InFeaturesOnJourney::create(to, &args)
}

pub(crate) fn in_features_on_automations<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnAutomations,
) -> WIPOffset<flat::InFeaturesOnAutomations<'a>> {
    let mut args = flat::InFeaturesOnAutomationsArgs::default();
    match from {
        phone_all::OnAutomations::Review {
            computer: its_computer,
            seen: its_seen,
            action: its_action,
        } => {
            args.variant = flat::InFeaturesOnAutomationsVariant::Review;
            args.computer = Some(to.create_string(its_computer.as_str()));
            args.seen = *its_seen;
            args.action = in_features_review_action(its_action);
        }
        phone_all::OnAutomations::Look(its_view) => {
            args.variant = flat::InFeaturesOnAutomationsVariant::Look;
            args.view = Some(in_automations_view(to, its_view));
        }
        phone_all::OnAutomations::MoreRemoved(its_computer) => {
            args.variant = flat::InFeaturesOnAutomationsVariant::MoreRemoved;
            args.computer = Some(to.create_string(its_computer.as_str()));
        }
        phone_all::OnAutomations::OpenSheet(its_automation) => {
            args.variant = flat::InFeaturesOnAutomationsVariant::OpenSheet;
            args.automation = Some(in_automations_automation_key(to, its_automation));
        }
        phone_all::OnAutomations::CloseSheet => {
            args.variant = flat::InFeaturesOnAutomationsVariant::CloseSheet;
        }
        phone_all::OnAutomations::ReadAgain => {
            args.variant = flat::InFeaturesOnAutomationsVariant::ReadAgain;
        }
        phone_all::OnAutomations::Press(its_automation, its_action) => {
            args.variant = flat::InFeaturesOnAutomationsVariant::Press;
            args.automation = Some(in_automations_automation_key(to, its_automation));
            args.press_action = in_automations_action(its_action);
        }
        phone_all::OnAutomations::Confirm(its_question) => {
            args.variant = flat::InFeaturesOnAutomationsVariant::Confirm;
            args.question = *(&its_question.0);
        }
        phone_all::OnAutomations::Dismiss => {
            args.variant = flat::InFeaturesOnAutomationsVariant::Dismiss;
        }
    }
    flat::InFeaturesOnAutomations::create(to, &args)
}

pub(crate) fn in_features_on_project<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnProject,
) -> WIPOffset<flat::InFeaturesOnProject<'a>> {
    let mut args = flat::InFeaturesOnProjectArgs::default();
    match from {
        phone_all::OnProject::Choose(its_subject) => {
            args.variant = flat::InFeaturesOnProjectVariant::Choose;
            args.subject = Some(in_project_subject(to, its_subject));
        }
        phone_all::OnProject::Confirm(its_question) => {
            args.variant = flat::InFeaturesOnProjectVariant::Confirm;
            args.question = *(&its_question.0);
        }
        phone_all::OnProject::Dismiss => {
            args.variant = flat::InFeaturesOnProjectVariant::Dismiss;
        }
        phone_all::OnProject::CheckStatus => {
            args.variant = flat::InFeaturesOnProjectVariant::CheckStatus;
        }
    }
    flat::InFeaturesOnProject::create(to, &args)
}

pub(crate) fn in_features_on_makeup<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnMakeup,
) -> WIPOffset<flat::InFeaturesOnMakeup<'a>> {
    let mut args = flat::InFeaturesOnMakeupArgs::default();
    match from {
        phone_all::OnMakeup::Opens(its_tab) => {
            args.variant = flat::InFeaturesOnMakeupVariant::Opens;
            args.tab = in_makeup_tab(its_tab);
        }
        phone_all::OnMakeup::Leaves => {
            args.variant = flat::InFeaturesOnMakeupVariant::Leaves;
        }
        phone_all::OnMakeup::Shows(its_tab) => {
            args.variant = flat::InFeaturesOnMakeupVariant::Shows;
            args.tab = in_makeup_tab(its_tab);
        }
        phone_all::OnMakeup::OpensTool(its_tag) => {
            args.variant = flat::InFeaturesOnMakeupVariant::OpensTool;
            args.tag = match its_tag {
                Some(it) => Some(to.create_string(it)),
                None => None,
            };
        }
        phone_all::OnMakeup::Changes(its_tap) => {
            args.variant = flat::InFeaturesOnMakeupVariant::Changes;
            args.tap = Some(in_makeup_tap(to, its_tap));
        }
        phone_all::OnMakeup::OpensAbility {
            id: its_id,
            is_open: its_is_open,
        } => {
            args.variant = flat::InFeaturesOnMakeupVariant::OpensAbility;
            args.id = Some(to.create_string(its_id));
            args.is_open = *its_is_open;
        }
        phone_all::OnMakeup::Searches {
            ability: its_ability,
            section: its_section,
            text: its_text,
        } => {
            args.variant = flat::InFeaturesOnMakeupVariant::Searches;
            args.ability = Some(to.create_string(its_ability));
            args.section = Some(to.create_string(its_section));
            args.text = Some(to.create_string(its_text));
        }
        phone_all::OnMakeup::Save => {
            args.variant = flat::InFeaturesOnMakeupVariant::Save;
        }
        phone_all::OnMakeup::Signs(its_question) => {
            args.variant = flat::InFeaturesOnMakeupVariant::Signs;
            args.question = *(&its_question.0);
        }
        phone_all::OnMakeup::ClosesSheet(its_question) => {
            args.variant = flat::InFeaturesOnMakeupVariant::ClosesSheet;
            args.question = *(&its_question.0);
        }
        phone_all::OnMakeup::Discard => {
            args.variant = flat::InFeaturesOnMakeupVariant::Discard;
        }
    }
    flat::InFeaturesOnMakeup::create(to, &args)
}

pub(crate) fn in_makeup_tap<'a>(
    to: &mut To<'a>,
    from: &phone_makeup::Tap,
) -> WIPOffset<flat::InMakeupTap<'a>> {
    let mut args = flat::InMakeupTapArgs::default();
    match from {
        phone_makeup::Tap::Tool {
            tag: its_tag,
            on: its_on,
        } => {
            args.variant = flat::InMakeupTapVariant::Tool;
            args.tag = Some(to.create_string(its_tag));
            args.on = *its_on;
        }
        phone_makeup::Tap::Way {
            tag: its_tag,
            way: its_way,
        } => {
            args.variant = flat::InMakeupTapVariant::Way;
            args.tag = Some(to.create_string(its_tag));
            args.way = in_makeup_way(its_way);
        }
        phone_makeup::Tap::ServedBy {
            tag: its_tag,
            service: its_service,
        } => {
            args.variant = flat::InMakeupTapVariant::ServedBy;
            args.tag = Some(to.create_string(its_tag));
            args.service = Some(to.create_string(its_service));
        }
        phone_makeup::Tap::Single {
            tag: its_tag,
            name: its_name,
            on: its_on,
        } => {
            args.variant = flat::InMakeupTapVariant::Single;
            args.tag = Some(to.create_string(its_tag));
            args.name = Some(to.create_string(its_name));
            args.on = *its_on;
        }
        phone_makeup::Tap::Flow {
            package: its_package,
            on: its_on,
        } => {
            args.variant = flat::InMakeupTapVariant::Flow;
            args.package_it = Some(to.create_string(its_package));
            args.on = *its_on;
        }
        phone_makeup::Tap::Skill {
            id: its_id,
            wish: its_wish,
            list: its_list,
        } => {
            args.variant = flat::InMakeupTapVariant::Skill;
            args.id = Some(to.create_string(its_id));
            args.wish = Some(in_makeup_skill_wish(to, its_wish));
            args.list = Some(to.create_string(its_list));
        }
        phone_makeup::Tap::Plugin {
            package: its_package,
            on: its_on,
        } => {
            args.variant = flat::InMakeupTapVariant::Plugin;
            args.package_it = Some(to.create_string(its_package));
            args.on = *its_on;
        }
        phone_makeup::Tap::Ability {
            id: its_id,
            on: its_on,
        } => {
            args.variant = flat::InMakeupTapVariant::Ability;
            args.id = Some(to.create_string(its_id));
            args.on = *its_on;
        }
        phone_makeup::Tap::AbilityChanges {
            id: its_id,
            on: its_on,
        } => {
            args.variant = flat::InMakeupTapVariant::AbilityChanges;
            args.id = Some(to.create_string(its_id));
            args.on = *its_on;
        }
        phone_makeup::Tap::Pick {
            ability: its_ability,
            section: its_section,
            id: its_id,
        } => {
            args.variant = flat::InMakeupTapVariant::Pick;
            args.ability = Some(to.create_string(its_ability));
            args.section = Some(to.create_string(its_section));
            args.id = Some(to.create_string(its_id));
        }
    }
    flat::InMakeupTap::create(to, &args)
}

pub(crate) fn in_makeup_skill_wish<'a>(
    to: &mut To<'a>,
    from: &phone_makeup::SkillWish,
) -> WIPOffset<flat::InMakeupSkillWish<'a>> {
    let mut args = flat::InMakeupSkillWishArgs::default();
    match from {
        phone_makeup::SkillWish::Default => {
            args.variant = flat::InMakeupSkillWishVariant::Default;
        }
        phone_makeup::SkillWish::To(its_use) => {
            args.variant = flat::InMakeupSkillWishVariant::To;
            args.use_it = in_makeup_use(its_use);
        }
    }
    flat::InMakeupSkillWish::create(to, &args)
}

pub(crate) fn in_features_on_makeup_preview<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnMakeupPreview,
) -> WIPOffset<flat::InFeaturesOnMakeupPreview<'a>> {
    let mut args = flat::InFeaturesOnMakeupPreviewArgs::default();
    match from {
        phone_all::OnMakeupPreview::Shows(its_tab) => {
            args.variant = flat::InFeaturesOnMakeupPreviewVariant::Shows;
            args.tab = in_makeup_preview_tab(its_tab);
        }
        phone_all::OnMakeupPreview::TryAgain => {
            args.variant = flat::InFeaturesOnMakeupPreviewVariant::TryAgain;
        }
    }
    flat::InFeaturesOnMakeupPreview::create(to, &args)
}

pub(crate) fn in_features_on_context(from: &phone_all::OnContext) -> flat::InFeaturesOnContext {
    match from {
        phone_all::OnContext::NearTheEnd => flat::InFeaturesOnContext::NearTheEnd,
        phone_all::OnContext::Pulled => flat::InFeaturesOnContext::Pulled,
    }
}

pub(crate) fn in_notices_does<'a>(
    to: &mut To<'a>,
    from: &phone_notices::Does,
) -> WIPOffset<flat::InNoticesDoes<'a>> {
    let mut args = flat::InNoticesDoesArgs::default();
    match from {
        phone_notices::Does::Open(its_notice) => {
            args.variant = flat::InNoticesDoesVariant::Open;
            args.notice = Some(in_notices_notice_key(to, its_notice));
        }
        phone_notices::Does::Back => {
            args.variant = flat::InNoticesDoesVariant::Back;
        }
        phone_notices::Does::ReadAll(its_up_to) => {
            args.variant = flat::InNoticesDoesVariant::ReadAll;
            args.up_to = if its_up_to.is_empty() {
                None
            } else {
                Some(vector(to, its_up_to.iter(), |to, it| {
                    in_notices_read_up_to(to, it)
                }))
            };
        }
        phone_notices::Does::Dismiss(its_notice) => {
            args.variant = flat::InNoticesDoesVariant::Dismiss;
            args.notice = Some(in_notices_notice_key(to, its_notice));
        }
        phone_notices::Does::Mute {
            notice: its_notice,
            scope: its_scope,
            time: its_time,
        } => {
            args.variant = flat::InNoticesDoesVariant::Mute;
            args.notice = Some(in_notices_notice_key(to, its_notice));
            args.scope = in_changes_mute_scope(its_scope);
            args.time = in_changes_mute_time(its_time);
        }
        phone_notices::Does::Unmute(its_mute) => {
            args.variant = flat::InNoticesDoesVariant::Unmute;
            args.mute = Some(in_notices_mute_key(to, its_mute));
        }
        phone_notices::Does::More => {
            args.variant = flat::InNoticesDoesVariant::More;
        }
    }
    flat::InNoticesDoes::create(to, &args)
}

pub(crate) fn in_features_on_quotas<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnQuotas,
) -> WIPOffset<flat::InFeaturesOnQuotas<'a>> {
    let mut args = flat::InFeaturesOnQuotasArgs::default();
    match from {
        phone_all::OnQuotas::Open(its_account) => {
            args.variant = flat::InFeaturesOnQuotasVariant::Open;
            args.account = Some(in_quotas_account_key(to, its_account));
        }
        phone_all::OnQuotas::Close => {
            args.variant = flat::InFeaturesOnQuotasVariant::Close;
        }
        phone_all::OnQuotas::Refresh => {
            args.variant = flat::InFeaturesOnQuotasVariant::Refresh;
        }
        phone_all::OnQuotas::Touched(its_on) => {
            args.variant = flat::InFeaturesOnQuotasVariant::Touched;
            args.on = *its_on;
        }
        phone_all::OnQuotas::Held {
            account: its_account,
            kind: its_kind,
        } => {
            args.variant = flat::InFeaturesOnQuotasVariant::Held;
            args.account = Some(in_quotas_account_key(to, its_account));
            args.kind = match its_kind {
                Some(it) => Some(in_quotas_reset_kind(to, it)),
                None => None,
            };
        }
    }
    flat::InFeaturesOnQuotas::create(to, &args)
}

pub(crate) fn in_panel_on_panel<'a>(
    to: &mut To<'a>,
    from: &phone_panel::OnPanel,
) -> WIPOffset<flat::InPanelOnPanel<'a>> {
    let mut args = flat::InPanelOnPanelArgs::default();
    match from {
        phone_panel::OnPanel::OpensList => {
            args.variant = flat::InPanelOnPanelVariant::OpensList;
        }
        phone_panel::OnPanel::ClosesList => {
            args.variant = flat::InPanelOnPanelVariant::ClosesList;
        }
        phone_panel::OnPanel::Searches(its_text) => {
            args.variant = flat::InPanelOnPanelVariant::Searches;
            args.text = Some(to.create_string(its_text));
        }
        phone_panel::OnPanel::TapsRow {
            provider: its_provider,
            model: its_model,
        } => {
            args.variant = flat::InPanelOnPanelVariant::TapsRow;
            args.provider = Some(to.create_string(its_provider));
            args.model = Some(to.create_string(its_model));
        }
        phone_panel::OnPanel::TapsEffort {
            provider: its_provider,
            model: its_model,
            effort: its_effort,
        } => {
            args.variant = flat::InPanelOnPanelVariant::TapsEffort;
            args.provider = Some(to.create_string(its_provider));
            args.model = Some(to.create_string(its_model));
            args.effort = Some(to.create_string(its_effort));
        }
        phone_panel::OnPanel::TapsSpeed {
            provider: its_provider,
            model: its_model,
            speed: its_speed,
        } => {
            args.variant = flat::InPanelOnPanelVariant::TapsSpeed;
            args.provider = Some(to.create_string(its_provider));
            args.model = Some(to.create_string(its_model));
            args.speed = Some(in_panel_speed(to, its_speed));
        }
        phone_panel::OnPanel::TriesAgain => {
            args.variant = flat::InPanelOnPanelVariant::TriesAgain;
        }
        phone_panel::OnPanel::OpensChange(its_seen) => {
            args.variant = flat::InPanelOnPanelVariant::OpensChange;
            args.seen = *(&its_seen.0);
        }
        phone_panel::OnPanel::KeepsModel(its_seen) => {
            args.variant = flat::InPanelOnPanelVariant::KeepsModel;
            args.seen = *(&its_seen.0);
        }
        phone_panel::OnPanel::PressesChange {
            seen: its_seen,
            button: its_button,
        } => {
            args.variant = flat::InPanelOnPanelVariant::PressesChange;
            args.seen = *(&its_seen.0);
            args.button = Some(to.create_string(its_button));
        }
        phone_panel::OnPanel::ClosesChange => {
            args.variant = flat::InPanelOnPanelVariant::ClosesChange;
        }
    }
    flat::InPanelOnPanel::create(to, &args)
}

pub(crate) fn in_features_on_catalog<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnCatalog,
) -> WIPOffset<flat::InFeaturesOnCatalog<'a>> {
    let mut args = flat::InFeaturesOnCatalogArgs::default();
    match from {
        phone_all::OnCatalog::Looks(its_view) => {
            args.variant = flat::InFeaturesOnCatalogVariant::Looks;
            args.view = Some(in_catalog_view(to, its_view));
        }
        phone_all::OnCatalog::InSight {
            packages: its_packages,
        } => {
            args.variant = flat::InFeaturesOnCatalogVariant::InSight;
            args.packages = if its_packages.is_empty() {
                None
            } else {
                Some(vector(to, its_packages.iter(), |to, it| {
                    in_catalog_package_id(to, it)
                }))
            };
        }
        phone_all::OnCatalog::TryAgain => {
            args.variant = flat::InFeaturesOnCatalogVariant::TryAgain;
        }
        phone_all::OnCatalog::OpenPackage(its_package) => {
            args.variant = flat::InFeaturesOnCatalogVariant::OpenPackage;
            args.package_it = Some(in_catalog_package_id(to, its_package));
        }
        phone_all::OnCatalog::ClosePackage => {
            args.variant = flat::InFeaturesOnCatalogVariant::ClosePackage;
        }
        phone_all::OnCatalog::TapSwitch {
            seen: its_seen,
            on: its_on,
        } => {
            args.variant = flat::InFeaturesOnCatalogVariant::TapSwitch;
            args.seen = *(&its_seen.0);
            args.on = *its_on;
        }
        phone_all::OnCatalog::Review(its_asked) => {
            args.variant = flat::InFeaturesOnCatalogVariant::Review;
            args.asked = Some(in_install_asked(to, its_asked));
        }
        phone_all::OnCatalog::CloseSheet => {
            args.variant = flat::InFeaturesOnCatalogVariant::CloseSheet;
        }
        phone_all::OnCatalog::Yes(its_drawn) => {
            args.variant = flat::InFeaturesOnCatalogVariant::Yes;
            args.drawn = Some(in_features_drawn(to, its_drawn));
        }
        phone_all::OnCatalog::Choose {
            version: its_version,
            list: its_list,
            choice: its_choice,
            on: its_on,
        } => {
            args.variant = flat::InFeaturesOnCatalogVariant::Choose;
            args.version = *(&its_version.0);
            args.list = Some(to.create_string(its_list));
            args.choice = Some(to.create_string(its_choice));
            args.on = *its_on;
        }
        phone_all::OnCatalog::TickAccess {
            version: its_version,
            package: its_package,
            on: its_on,
        } => {
            args.variant = flat::InFeaturesOnCatalogVariant::TickAccess;
            args.version = *(&its_version.0);
            args.tick_access_package_it = Some(to.create_string(its_package));
            args.on = *its_on;
        }
        phone_all::OnCatalog::RowsWereRead(its_rows) => {
            args.variant = flat::InFeaturesOnCatalogVariant::RowsWereRead;
            args.rows = *(&its_rows.0);
        }
        phone_all::OnCatalog::ReadTicksAgain => {
            args.variant = flat::InFeaturesOnCatalogVariant::ReadTicksAgain;
        }
        phone_all::OnCatalog::CheckAgain => {
            args.variant = flat::InFeaturesOnCatalogVariant::CheckAgain;
        }
        phone_all::OnCatalog::OpenSource {
            version: its_version,
            package: its_package,
        } => {
            args.variant = flat::InFeaturesOnCatalogVariant::OpenSource;
            args.version = *(&its_version.0);
            args.open_source_package_it = Some(to.create_string(its_package));
        }
        phone_all::OnCatalog::OpenFiles {
            version: its_version,
            package: its_package,
        } => {
            args.variant = flat::InFeaturesOnCatalogVariant::OpenFiles;
            args.version = *(&its_version.0);
            args.open_files_package_it = Some(to.create_string(its_package));
        }
        phone_all::OnCatalog::ReadAgain => {
            args.variant = flat::InFeaturesOnCatalogVariant::ReadAgain;
        }
        phone_all::OnCatalog::CloseText => {
            args.variant = flat::InFeaturesOnCatalogVariant::CloseText;
        }
    }
    flat::InFeaturesOnCatalog::create(to, &args)
}

pub(crate) fn in_features_drawn<'a>(
    to: &mut To<'a>,
    from: &phone_all::Drawn,
) -> WIPOffset<flat::InFeaturesDrawn<'a>> {
    let phone_all::Drawn {
        version: its_version,
        choices: its_choices,
        review: its_review,
        digest: its_digest,
    } = from;
    let args = flat::InFeaturesDrawnArgs {
        version: *(&its_version.0),
        choices: *(&its_choices.0),
        review: Some(to.create_string(its_review)),
        digest: Some(to.create_string(its_digest)),
    };
    flat::InFeaturesDrawn::create(to, &args)
}

pub(crate) fn in_features_on_connections<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnConnections,
) -> WIPOffset<flat::InFeaturesOnConnections<'a>> {
    let mut args = flat::InFeaturesOnConnectionsArgs::default();
    match from {
        phone_all::OnConnections::Goes(its_connections_at) => {
            args.variant = flat::InFeaturesOnConnectionsVariant::Goes;
            args.connections_at = Some(in_features_connections_at(to, its_connections_at));
        }
        phone_all::OnConnections::Pull => {
            args.variant = flat::InFeaturesOnConnectionsVariant::Pull;
        }
        phone_all::OnConnections::Set {
            action: its_action,
            stamp: its_stamp,
            effect: its_effect,
        } => {
            args.variant = flat::InFeaturesOnConnectionsVariant::Set;
            args.action = Some(to.create_string(its_action));
            args.stamp = *(&its_stamp.0);
            args.effect = in_connections_effect(its_effect);
        }
        phone_all::OnConnections::RemoveRule {
            rule: its_rule,
            stamp: its_stamp,
        } => {
            args.variant = flat::InFeaturesOnConnectionsVariant::RemoveRule;
            args.rule = Some(to.create_string(its_rule));
            args.stamp = *(&its_stamp.0);
        }
        phone_all::OnConnections::AskForAccess(its_on) => {
            args.variant = flat::InFeaturesOnConnectionsVariant::AskForAccess;
            args.on = *its_on;
        }
        phone_all::OnConnections::OpenCard { card: its_card } => {
            args.variant = flat::InFeaturesOnConnectionsVariant::OpenCard;
            args.card = Some(to.create_string(its_card));
        }
        phone_all::OnConnections::StartRule => {
            args.variant = flat::InFeaturesOnConnectionsVariant::StartRule;
        }
        phone_all::OnConnections::Draft(its_edit) => {
            args.variant = flat::InFeaturesOnConnectionsVariant::Draft;
            args.edit = Some(in_connections_edit(to, its_edit));
        }
        phone_all::OnConnections::AddRule(its_stamp) => {
            args.variant = flat::InFeaturesOnConnectionsVariant::AddRule;
            args.stamp = *(&its_stamp.0);
        }
        phone_all::OnConnections::EndRule => {
            args.variant = flat::InFeaturesOnConnectionsVariant::EndRule;
        }
        phone_all::OnConnections::Signs(its_question) => {
            args.variant = flat::InFeaturesOnConnectionsVariant::Signs;
            args.question = *(&its_question.0);
        }
        phone_all::OnConnections::ClosesSheet(its_question) => {
            args.variant = flat::InFeaturesOnConnectionsVariant::ClosesSheet;
            args.question = *(&its_question.0);
        }
        phone_all::OnConnections::Choose(its_tool, its_on) => {
            args.variant = flat::InFeaturesOnConnectionsVariant::Choose;
            args.tool = Some(in_connections_tool_key(to, its_tool));
            args.on = *its_on;
        }
        phone_all::OnConnections::Approve(its_stamp) => {
            args.variant = flat::InFeaturesOnConnectionsVariant::Approve;
            args.stamp = *(&its_stamp.0);
        }
        phone_all::OnConnections::SwitchTool(its_tool, its_on) => {
            args.variant = flat::InFeaturesOnConnectionsVariant::SwitchTool;
            args.tool = Some(in_connections_tool_key(to, its_tool));
            args.on = *its_on;
        }
        phone_all::OnConnections::MoreUses(its_use) => {
            args.variant = flat::InFeaturesOnConnectionsVariant::MoreUses;
            args.use_it = its_use.as_ref().map(|it| *(&it.0));
        }
        phone_all::OnConnections::HistoryAnew => {
            args.variant = flat::InFeaturesOnConnectionsVariant::HistoryAnew;
        }
        phone_all::OnConnections::OpenUse(its_use) => {
            args.variant = flat::InFeaturesOnConnectionsVariant::OpenUse;
            args.open_use_use_it = *(&its_use.0);
        }
        phone_all::OnConnections::CloseUse => {
            args.variant = flat::InFeaturesOnConnectionsVariant::CloseUse;
        }
    }
    flat::InFeaturesOnConnections::create(to, &args)
}

pub(crate) fn in_connections_edit<'a>(
    to: &mut To<'a>,
    from: &phone_connections::Edit,
) -> WIPOffset<flat::InConnectionsEdit<'a>> {
    let mut args = flat::InConnectionsEditArgs::default();
    match from {
        phone_connections::Edit::Effect(its_rule_effect) => {
            args.variant = flat::InConnectionsEditVariant::Effect;
            args.rule_effect = in_connections_rule_effect(its_rule_effect);
        }
        phone_connections::Edit::AnyFonso => {
            args.variant = flat::InConnectionsEditVariant::AnyFonso;
        }
        phone_connections::Edit::Fonso { id: its_id } => {
            args.variant = flat::InConnectionsEditVariant::Fonso;
            args.id = Some(to.create_string(its_id));
        }
        phone_connections::Edit::Action { id: its_id } => {
            args.variant = flat::InConnectionsEditVariant::Action;
            args.id = Some(to.create_string(its_id));
        }
        phone_connections::Edit::Kind(its_target_kind) => {
            args.variant = flat::InConnectionsEditVariant::Kind;
            args.target_kind = in_connections_target_kind(its_target_kind);
        }
        phone_connections::Edit::Text(its_text) => {
            args.variant = flat::InConnectionsEditVariant::Text;
            args.text = Some(to.create_string(its_text));
        }
        phone_connections::Edit::WholeDomain(its_on) => {
            args.variant = flat::InConnectionsEditVariant::WholeDomain;
            args.on = *its_on;
        }
    }
    flat::InConnectionsEdit::create(to, &args)
}

pub(crate) fn in_features_on_recovery<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnRecovery,
) -> WIPOffset<flat::InFeaturesOnRecovery<'a>> {
    let mut args = flat::InFeaturesOnRecoveryArgs::default();
    match from {
        phone_all::OnRecovery::Touch(its_page, its_touch) => {
            args.variant = flat::InFeaturesOnRecoveryVariant::Touch;
            args.page = *(&its_page.0);
            args.touch = in_recovery_touch(its_touch);
        }
        phone_all::OnRecovery::Choose => {
            args.variant = flat::InFeaturesOnRecoveryVariant::Choose;
        }
        phone_all::OnRecovery::Back => {
            args.variant = flat::InFeaturesOnRecoveryVariant::Back;
        }
    }
    flat::InFeaturesOnRecovery::create(to, &args)
}

pub(crate) fn in_recovery_touch(from: &phone_recovery::Touch) -> flat::InRecoveryTouch {
    match from {
        phone_recovery::Touch::Make => flat::InRecoveryTouch::Make,
        phone_recovery::Touch::Decline => flat::InRecoveryTouch::Decline,
        phone_recovery::Touch::AnotherManager => flat::InRecoveryTouch::AnotherManager,
        phone_recovery::Touch::TryAgain => flat::InRecoveryTouch::TryAgain,
        phone_recovery::Touch::Save => flat::InRecoveryTouch::Save,
        phone_recovery::Touch::Close => flat::InRecoveryTouch::Close,
        phone_recovery::Touch::Leave => flat::InRecoveryTouch::Leave,
        phone_recovery::Touch::Stay => flat::InRecoveryTouch::Stay,
    }
}

pub(crate) fn in_threads_on_thread<'a>(
    to: &mut To<'a>,
    from: &phone_threads::OnThread,
) -> WIPOffset<flat::InThreadsOnThread<'a>> {
    let mut args = flat::InThreadsOnThreadArgs::default();
    match from {
        phone_threads::OnThread::Older => {
            args.variant = flat::InThreadsOnThreadVariant::Older;
        }
        phone_threads::OnThread::Newer => {
            args.variant = flat::InThreadsOnThreadVariant::Newer;
        }
        phone_threads::OnThread::AtEnd(its_on) => {
            args.variant = flat::InThreadsOnThreadVariant::AtEnd;
            args.on = *its_on;
        }
        phone_threads::OnThread::RetryOlder => {
            args.variant = flat::InThreadsOnThreadVariant::RetryOlder;
        }
        phone_threads::OnThread::Retry => {
            args.variant = flat::InThreadsOnThreadVariant::Retry;
        }
    }
    flat::InThreadsOnThread::create(to, &args)
}

pub(crate) fn in_features_on_artifacts<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnArtifacts,
) -> WIPOffset<flat::InFeaturesOnArtifacts<'a>> {
    let mut args = flat::InFeaturesOnArtifactsArgs::default();
    match from {
        phone_all::OnArtifacts::InFront(its_on) => {
            args.variant = flat::InFeaturesOnArtifactsVariant::InFront;
            args.on = *its_on;
        }
        phone_all::OnArtifacts::Older => {
            args.variant = flat::InFeaturesOnArtifactsVariant::Older;
        }
        phone_all::OnArtifacts::TryAgain => {
            args.variant = flat::InFeaturesOnArtifactsVariant::TryAgain;
        }
    }
    flat::InFeaturesOnArtifacts::create(to, &args)
}

pub(crate) fn in_members_did<'a>(
    to: &mut To<'a>,
    from: &phone_members::Did,
) -> WIPOffset<flat::InMembersDid<'a>> {
    let mut args = flat::InMembersDidArgs::default();
    match from {
        phone_members::Did::Title(its_words) => {
            args.variant = flat::InMembersDidVariant::Title;
            args.words = Some(to.create_string(its_words.as_str()));
        }
        phone_members::Did::Joins(its_joins) => {
            args.variant = flat::InMembersDidVariant::Joins;
            args.joins = in_members_joins(its_joins);
        }
        phone_members::Did::Choose(its_fonso) => {
            args.variant = flat::InMembersDidVariant::Choose;
            args.fonso = Some(to.create_string(its_fonso.as_str()));
        }
        phone_members::Did::On(its_computer) => {
            args.variant = flat::InMembersDidVariant::On;
            args.computer = Some(to.create_string(its_computer.as_str()));
        }
        phone_members::Did::Create => {
            args.variant = flat::InMembersDidVariant::Create;
        }
        phone_members::Did::Search(its_words) => {
            args.variant = flat::InMembersDidVariant::Search;
            args.words = Some(to.create_string(its_words.as_str()));
        }
        phone_members::Did::Look(its_look) => {
            args.variant = flat::InMembersDidVariant::Look;
            args.look = in_members_look(its_look);
        }
        phone_members::Did::Invite(its_fonso) => {
            args.variant = flat::InMembersDidVariant::Invite;
            args.fonso = Some(to.create_string(its_fonso.as_str()));
        }
        phone_members::Did::Remove(its_fonso) => {
            args.variant = flat::InMembersDidVariant::Remove;
            args.fonso = Some(to.create_string(its_fonso.as_str()));
        }
        phone_members::Did::Leave => {
            args.variant = flat::InMembersDidVariant::Leave;
        }
        phone_members::Did::End => {
            args.variant = flat::InMembersDidVariant::End;
        }
        phone_members::Did::Repair => {
            args.variant = flat::InMembersDidVariant::Repair;
        }
        phone_members::Did::Dismiss(its_send_id) => {
            args.variant = flat::InMembersDidVariant::Dismiss;
            args.send_id = Some(to.create_string(its_send_id));
        }
    }
    flat::InMembersDid::create(to, &args)
}

pub(crate) fn in_features_on_worker<'a>(
    to: &mut To<'a>,
    from: &phone_all::worker::OnWorker,
) -> WIPOffset<flat::InFeaturesOnWorker<'a>> {
    let mut args = flat::InFeaturesOnWorkerArgs::default();
    match from {
        phone_all::worker::OnWorker::Press {
            action: its_action,
            mark: its_mark,
        } => {
            args.variant = flat::InFeaturesOnWorkerVariant::Press;
            args.action = in_worker_action(its_action);
            args.mark = *its_mark;
        }
        phone_all::worker::OnWorker::Dismiss => {
            args.variant = flat::InFeaturesOnWorkerVariant::Dismiss;
        }
        phone_all::worker::OnWorker::Confirm {
            mark: its_mark,
            loss: its_loss,
        } => {
            args.variant = flat::InFeaturesOnWorkerVariant::Confirm;
            args.mark = *its_mark;
            args.loss = match its_loss {
                Some(it) => Some(in_worker_loss(to, it)),
                None => None,
            };
        }
    }
    flat::InFeaturesOnWorker::create(to, &args)
}

pub(crate) fn in_features_on_restore<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnRestore,
) -> WIPOffset<flat::InFeaturesOnRestore<'a>> {
    let mut args = flat::InFeaturesOnRestoreArgs::default();
    match from {
        phone_all::OnRestore::SetDone {
            run: its_run,
            id: its_id,
            done: its_done,
        } => {
            args.variant = flat::InFeaturesOnRestoreVariant::SetDone;
            args.run = Some(to.create_string(its_run));
            args.id = Some(to.create_string(its_id));
            args.done = *its_done;
        }
    }
    flat::InFeaturesOnRestore::create(to, &args)
}

pub(crate) fn in_features_on_computer_devices<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnComputerDevices,
) -> WIPOffset<flat::InFeaturesOnComputerDevices<'a>> {
    let mut args = flat::InFeaturesOnComputerDevicesArgs::default();
    match from {
        phone_all::OnComputerDevices::Save {
            handle: its_handle,
            name: its_name,
        } => {
            args.variant = flat::InFeaturesOnComputerDevicesVariant::Save;
            args.handle = *its_handle;
            args.name = Some(to.create_string(its_name));
        }
        phone_all::OnComputerDevices::Unpair { handle: its_handle } => {
            args.variant = flat::InFeaturesOnComputerDevicesVariant::Unpair;
            args.handle = *its_handle;
        }
        phone_all::OnComputerDevices::Confirm { handle: its_handle } => {
            args.variant = flat::InFeaturesOnComputerDevicesVariant::Confirm;
            args.handle = *its_handle;
        }
        phone_all::OnComputerDevices::Cancel { handle: its_handle } => {
            args.variant = flat::InFeaturesOnComputerDevicesVariant::Cancel;
            args.handle = *its_handle;
        }
        phone_all::OnComputerDevices::PairThem { handle: its_handle } => {
            args.variant = flat::InFeaturesOnComputerDevicesVariant::PairThem;
            args.handle = *its_handle;
        }
        phone_all::OnComputerDevices::Refresh => {
            args.variant = flat::InFeaturesOnComputerDevicesVariant::Refresh;
        }
        phone_all::OnComputerDevices::Visible {
            visible: its_visible,
        } => {
            args.variant = flat::InFeaturesOnComputerDevicesVariant::Visible;
            args.visible = *its_visible;
        }
        phone_all::OnComputerDevices::AskAgain => {
            args.variant = flat::InFeaturesOnComputerDevicesVariant::AskAgain;
        }
    }
    flat::InFeaturesOnComputerDevices::create(to, &args)
}

pub(crate) fn in_mail_on_mail<'a>(
    to: &mut To<'a>,
    from: &phone_mail::OnMail,
) -> WIPOffset<flat::InMailOnMail<'a>> {
    let mut args = flat::InMailOnMailArgs::default();
    match from {
        phone_mail::OnMail::Back => {
            args.variant = flat::InMailOnMailVariant::Back;
        }
        phone_mail::OnMail::Pressed(its_key) => {
            args.variant = flat::InMailOnMailVariant::Pressed;
            args.key = *its_key;
        }
        phone_mail::OnMail::Picked(its_key) => {
            args.variant = flat::InMailOnMailVariant::Picked;
            args.key = *its_key;
        }
        phone_mail::OnMail::Searched(its_text) => {
            args.variant = flat::InMailOnMailVariant::Searched;
            args.text = Some(to.create_string(its_text.as_str()));
        }
        phone_mail::OnMail::Touching(its_touches) => {
            args.variant = flat::InMailOnMailVariant::Touching;
            args.touches = *its_touches;
        }
        phone_mail::OnMail::AddRule(its_field) => {
            args.variant = flat::InMailOnMailVariant::AddRule;
            args.field = in_mailrules_field(its_field);
        }
        phone_mail::OnMail::RemoveRule(its_field) => {
            args.variant = flat::InMailOnMailVariant::RemoveRule;
            args.field = in_mailrules_field(its_field);
        }
        phone_mail::OnMail::TypedFrom(its_text) => {
            args.variant = flat::InMailOnMailVariant::TypedFrom;
            args.text = Some(to.create_string(its_text.as_str()));
        }
        phone_mail::OnMail::EndedFrom => {
            args.variant = flat::InMailOnMailVariant::EndedFrom;
        }
        phone_mail::OnMail::RemoveFrom(its_address) => {
            args.variant = flat::InMailOnMailVariant::RemoveFrom;
            args.address = Some(to.create_string(its_address.as_str()));
        }
        phone_mail::OnMail::TypedSubject(its_text) => {
            args.variant = flat::InMailOnMailVariant::TypedSubject;
            args.text = Some(to.create_string(its_text.as_str()));
        }
        phone_mail::OnMail::SawEnd(its_key) => {
            args.variant = flat::InMailOnMailVariant::SawEnd;
            args.key = *its_key;
        }
        phone_mail::OnMail::Handled(its_number) => {
            args.variant = flat::InMailOnMailVariant::Handled;
            args.number = *its_number;
        }
    }
    flat::InMailOnMail::create(to, &args)
}

pub(crate) fn in_features_on_all_computers<'a>(
    to: &mut To<'a>,
    from: &phone_all::OnAllComputers,
) -> WIPOffset<flat::InFeaturesOnAllComputers<'a>> {
    let mut args = flat::InFeaturesOnAllComputersArgs::default();
    match from {
        phone_all::OnAllComputers::Comes(its_at) => {
            args.variant = flat::InFeaturesOnAllComputersVariant::Comes;
            args.at = Some(in_computers_at(to, its_at));
        }
        phone_all::OnAllComputers::Leaves(its_at) => {
            args.variant = flat::InFeaturesOnAllComputersVariant::Leaves;
            args.at = Some(in_computers_at(to, its_at));
        }
        phone_all::OnAllComputers::Refresh => {
            args.variant = flat::InFeaturesOnAllComputersVariant::Refresh;
        }
        phone_all::OnAllComputers::Unfold {
            part: its_part,
            is_open: its_is_open,
        } => {
            args.variant = flat::InFeaturesOnAllComputersVariant::Unfold;
            args.part = Some(to.create_string(its_part));
            args.is_open = *its_is_open;
        }
    }
    flat::InFeaturesOnAllComputers::create(to, &args)
}

pub(crate) fn in_computers_at<'a>(
    to: &mut To<'a>,
    from: &phone_computers::At,
) -> WIPOffset<flat::InComputersAt<'a>> {
    let mut args = flat::InComputersAtArgs::default();
    match from {
        phone_computers::At::List => {
            args.variant = flat::InComputersAtVariant::List;
        }
        phone_computers::At::Computer(its_computer) => {
            args.variant = flat::InComputersAtVariant::Computer;
            args.computer = Some(to.create_string(its_computer.as_str()));
        }
        phone_computers::At::Parts(its_computer) => {
            args.variant = flat::InComputersAtVariant::Parts;
            args.computer = Some(to.create_string(its_computer.as_str()));
        }
        phone_computers::At::Updates => {
            args.variant = flat::InComputersAtVariant::Updates;
        }
    }
    flat::InComputersAt::create(to, &args)
}

pub(crate) fn answer<'a>(
    to: &mut To<'a>,
    from: &phone_core::Answer,
) -> WIPOffset<flat::Answer<'a>> {
    let mut args = flat::AnswerArgs::default();
    match from {
        phone_core::Answer::Key(its_key) => {
            args.variant = flat::AnswerVariant::Key;
            args.key = Some(to.create_vector(&its_key[..]));
        }
        phone_core::Answer::Failed => {
            args.variant = flat::AnswerVariant::Failed;
        }
        phone_core::Answer::Gone => {
            args.variant = flat::AnswerVariant::Gone;
        }
        phone_core::Answer::Checked(its_checked) => {
            args.variant = flat::AnswerVariant::Checked;
            args.checked = Some(in_approval_checked(to, its_checked));
        }
        phone_core::Answer::SignIn(its_answer) => {
            args.variant = flat::AnswerVariant::SignIn;
            args.answer = Some(in_join_android_answer(to, its_answer));
        }
        phone_core::Answer::Proof(its_answer) => {
            args.variant = flat::AnswerVariant::Proof;
            args.proof_answer = Some(proof_answer(to, its_answer));
        }
        phone_core::Answer::Deleted => {
            args.variant = flat::AnswerVariant::Deleted;
        }
        phone_core::Answer::Smaller(its_file) => {
            args.variant = flat::AnswerVariant::Smaller;
            args.file = match its_file {
                Some(it) => Some(in_files_file(to, it)),
                None => None,
            };
        }
        phone_core::Answer::ApprovalKey(its_key) => {
            args.variant = flat::AnswerVariant::ApprovalKey;
            args.approval_key_key = Some(approval_key_is(to, its_key));
        }
        phone_core::Answer::Signed(its_signature) => {
            args.variant = flat::AnswerVariant::Signed;
            args.signature = Some(to.create_vector(&its_signature[..]));
        }
        phone_core::Answer::Cancelled => {
            args.variant = flat::AnswerVariant::Cancelled;
        }
        phone_core::Answer::ForAFeature(its_end) => {
            args.variant = flat::AnswerVariant::ForAFeature;
            args.end = Some(android_end(to, its_end));
        }
    }
    flat::Answer::create(to, &args)
}

pub(crate) fn in_approval_checked<'a>(
    to: &mut To<'a>,
    from: &phone_approval::Checked,
) -> WIPOffset<flat::InApprovalChecked<'a>> {
    let mut args = flat::InApprovalCheckedArgs::default();
    match from {
        phone_approval::Checked::Verified => {
            args.variant = flat::InApprovalCheckedVariant::Verified;
        }
        phone_approval::Checked::Cancelled => {
            args.variant = flat::InApprovalCheckedVariant::Cancelled;
        }
        phone_approval::Checked::NotPossible(its_why) => {
            args.variant = flat::InApprovalCheckedVariant::NotPossible;
            args.why = in_approval_no_check(its_why);
        }
    }
    flat::InApprovalChecked::create(to, &args)
}

pub(crate) fn in_join_android_answer<'a>(
    to: &mut To<'a>,
    from: &phone_join::AndroidAnswer,
) -> WIPOffset<flat::InJoinAndroidAnswer<'a>> {
    let mut args = flat::InJoinAndroidAnswerArgs::default();
    match from {
        phone_join::AndroidAnswer::Passkey(its_json) => {
            args.variant = flat::InJoinAndroidAnswerVariant::Passkey;
            args.json = Some(to.create_string(its_json.expose()));
        }
        phone_join::AndroidAnswer::Google(its_token) => {
            args.variant = flat::InJoinAndroidAnswerVariant::Google;
            args.token = Some(to.create_string(its_token.expose()));
        }
        phone_join::AndroidAnswer::Cancelled => {
            args.variant = flat::InJoinAndroidAnswerVariant::Cancelled;
        }
        phone_join::AndroidAnswer::NotAvailable => {
            args.variant = flat::InJoinAndroidAnswerVariant::NotAvailable;
        }
    }
    flat::InJoinAndroidAnswer::create(to, &args)
}

pub(crate) fn proof_answer<'a>(
    to: &mut To<'a>,
    from: &phone_core::ProofAnswer,
) -> WIPOffset<flat::ProofAnswer<'a>> {
    let mut args = flat::ProofAnswerArgs::default();
    match from {
        phone_core::ProofAnswer::Signature(its_signature) => {
            args.variant = flat::ProofAnswerVariant::Signature;
            args.signature = Some(to.create_vector(&its_signature[..]));
        }
        phone_core::ProofAnswer::Chain(its_certificates) => {
            args.variant = flat::ProofAnswerVariant::Chain;
            args.certificates = if its_certificates.is_empty() {
                None
            } else {
                Some(vector(to, its_certificates.iter(), |to, it| blob(to, it)))
            };
        }
    }
    flat::ProofAnswer::create(to, &args)
}

pub(crate) fn approval_key_is<'a>(
    to: &mut To<'a>,
    from: &phone_core::ApprovalKeyIs,
) -> WIPOffset<flat::ApprovalKeyIs<'a>> {
    let mut args = flat::ApprovalKeyIsArgs::default();
    match from {
        phone_core::ApprovalKeyIs::There {
            key: its_key,
            chain: its_chain,
        } => {
            args.variant = flat::ApprovalKeyIsVariant::There;
            args.key = Some(to.create_vector(&its_key[..]));
            args.chain = if its_chain.is_empty() {
                None
            } else {
                Some(vector(to, its_chain.iter(), |to, it| blob(to, it)))
            };
        }
        phone_core::ApprovalKeyIs::Missing => {
            args.variant = flat::ApprovalKeyIsVariant::Missing;
        }
        phone_core::ApprovalKeyIs::NoScreenLock => {
            args.variant = flat::ApprovalKeyIsVariant::NoScreenLock;
        }
        phone_core::ApprovalKeyIs::NoFinger => {
            args.variant = flat::ApprovalKeyIsVariant::NoFinger;
        }
        phone_core::ApprovalKeyIs::NoSensor => {
            args.variant = flat::ApprovalKeyIsVariant::NoSensor;
        }
    }
    flat::ApprovalKeyIs::create(to, &args)
}

pub(crate) fn android_end<'a>(
    to: &mut To<'a>,
    from: &phone_feature::AndroidEnd,
) -> WIPOffset<flat::AndroidEnd<'a>> {
    let mut args = flat::AndroidEndArgs::default();
    match from {
        phone_feature::AndroidEnd::Passkey {
            credential: its_credential,
            gave: its_gave,
        } => {
            args.variant = flat::AndroidEndVariant::Passkey;
            args.credential = Some(to.create_vector(&its_credential[..]));
            args.gave = Some(passkey_gave(to, its_gave));
        }
        phone_feature::AndroidEnd::NoneThere => {
            args.variant = flat::AndroidEndVariant::NoneThere;
        }
        phone_feature::AndroidEnd::NotOnThisPhone => {
            args.variant = flat::AndroidEndVariant::NotOnThisPhone;
        }
        phone_feature::AndroidEnd::Saved => {
            args.variant = flat::AndroidEndVariant::Saved;
        }
        phone_feature::AndroidEnd::Opened(its_bytes) => {
            args.variant = flat::AndroidEndVariant::Opened;
            args.bytes = {
                let crossing = crate::shown::wiped(its_bytes);
                Some(to.create_vector(&(&(&crossing).0)[..]))
            };
        }
        phone_feature::AndroidEnd::Cancelled => {
            args.variant = flat::AndroidEndVariant::Cancelled;
        }
        phone_feature::AndroidEnd::Failed => {
            args.variant = flat::AndroidEndVariant::Failed;
        }
    }
    flat::AndroidEnd::create(to, &args)
}

pub(crate) fn passkey_gave<'a>(
    to: &mut To<'a>,
    from: &phone_feature::PasskeyGave,
) -> WIPOffset<flat::PasskeyGave<'a>> {
    let mut args = flat::PasskeyGaveArgs::default();
    match from {
        phone_feature::PasskeyGave::Value(its_bytes) => {
            args.variant = flat::PasskeyGaveVariant::Value;
            args.bytes = {
                let crossing = crate::shown::wiped(its_bytes);
                Some(to.create_vector(&(&(&crossing).0)[..]))
            };
        }
        phone_feature::PasskeyGave::Nothing => {
            args.variant = flat::PasskeyGaveVariant::Nothing;
        }
        phone_feature::PasskeyGave::CannotLock => {
            args.variant = flat::PasskeyGaveVariant::CannotLock;
        }
    }
    flat::PasskeyGave::create(to, &args)
}

pub(crate) fn layout<'a>(
    to: &mut To<'a>,
    from: &phone_core::Layout,
) -> WIPOffset<flat::Layout<'a>> {
    let mut args = flat::LayoutArgs::default();
    match from {
        phone_core::Layout::One => {
            args.variant = flat::LayoutVariant::One;
        }
        phone_core::Layout::Desk {
            at_chat: its_at_chat,
        } => {
            args.variant = flat::LayoutVariant::Desk;
            args.at_chat = *its_at_chat;
        }
    }
    flat::Layout::create(to, &args)
}

pub(crate) fn phone_speech<'a>(
    to: &mut To<'a>,
    from: &phone_core::PhoneSpeech,
) -> WIPOffset<flat::PhoneSpeech<'a>> {
    let phone_core::PhoneSpeech { check: its_check } = from;
    let args = flat::PhoneSpeechArgs {
        check: its_check.as_ref().map(|it| approval_check(it)),
    };
    flat::PhoneSpeech::create(to, &args)
}

pub(crate) fn approval_check(from: &phone_core::ApprovalCheck) -> flat::ApprovalCheck {
    match from {
        phone_core::ApprovalCheck::Fingerprint => flat::ApprovalCheck::Fingerprint,
        phone_core::ApprovalCheck::Face => flat::ApprovalCheck::Face,
        phone_core::ApprovalCheck::ScreenLock => flat::ApprovalCheck::ScreenLock,
    }
}

pub(crate) fn content_report<'a>(
    to: &mut To<'a>,
    from: &phone_core::ContentReport,
) -> WIPOffset<flat::ContentReport<'a>> {
    let phone_core::ContentReport {
        id: its_id,
        reason: its_reason,
        words: its_words,
        note: its_note,
    } = from;
    let args = flat::ContentReportArgs {
        id: Some(to.create_string(its_id)),
        reason: report_reason(its_reason),
        words: Some(to.create_string(its_words)),
        note: Some(to.create_string(its_note)),
    };
    flat::ContentReport::create(to, &args)
}

pub(crate) fn report_reason(from: &phone_core::ReportReason) -> flat::ReportReason {
    match from {
        phone_core::ReportReason::Sexual => flat::ReportReason::Sexual,
        phone_core::ReportReason::Hate => flat::ReportReason::Hate,
        phone_core::ReportReason::Violence => flat::ReportReason::Violence,
        phone_core::ReportReason::Illegal => flat::ReportReason::Illegal,
        phone_core::ReportReason::Deceptive => flat::ReportReason::Deceptive,
        phone_core::ReportReason::Other => flat::ReportReason::Other,
    }
}

pub(crate) fn signal<'a>(
    to: &mut To<'a>,
    from: &phone_core::Signal,
) -> WIPOffset<flat::Signal<'a>> {
    let mut args = flat::SignalArgs::default();
    match from {
        phone_core::Signal::Front(its_on_screen) => {
            args.variant = flat::SignalVariant::Front;
            args.on_screen = if its_on_screen.is_empty() {
                None
            } else {
                Some(vector(to, its_on_screen.iter(), |to, it| {
                    to.create_string(it)
                }))
            };
        }
        phone_core::Signal::Back => {
            args.variant = flat::SignalVariant::Back;
        }
        phone_core::Signal::Network(its_network) => {
            args.variant = flat::SignalVariant::Network;
            args.network = match its_network {
                Some(it) => Some(phone_network(to, it)),
                None => None,
            };
        }
        phone_core::Signal::Metered(its_is_metered) => {
            args.variant = flat::SignalVariant::Metered;
            args.is_metered = *its_is_metered;
        }
        phone_core::Signal::TimeChanged => {
            args.variant = flat::SignalVariant::TimeChanged;
        }
        phone_core::Signal::AppLanguage { code: its_code } => {
            args.variant = flat::SignalVariant::AppLanguage;
            args.code = Some(to.create_string(its_code));
        }
        phone_core::Signal::LocalNetwork(its_is_allowed) => {
            args.variant = flat::SignalVariant::LocalNetwork;
            args.is_allowed = *its_is_allowed;
        }
        phone_core::Signal::Alerts(its_how) => {
            args.variant = flat::SignalVariant::Alerts;
            args.how = Some(alerts_are(to, its_how));
        }
        phone_core::Signal::AccountAlert => {
            args.variant = flat::SignalVariant::AccountAlert;
        }
        phone_core::Signal::AdditionAlert => {
            args.variant = flat::SignalVariant::AdditionAlert;
        }
        phone_core::Signal::ReviewAlert(its_review) => {
            args.variant = flat::SignalVariant::ReviewAlert;
            args.review = Some(to.create_string(its_review.as_str()));
        }
        phone_core::Signal::WorkEnds => {
            args.variant = flat::SignalVariant::WorkEnds;
        }
        phone_core::Signal::LowMemory => {
            args.variant = flat::SignalVariant::LowMemory;
        }
        phone_core::Signal::Locked => {
            args.variant = flat::SignalVariant::Locked;
        }
        phone_core::Signal::Unlocked => {
            args.variant = flat::SignalVariant::Unlocked;
        }
        phone_core::Signal::Sizes(its_sizes) => {
            args.variant = flat::SignalVariant::Sizes;
            args.sizes = Some(sizes(to, its_sizes));
        }
        phone_core::Signal::PictureGone(its_file) => {
            args.variant = flat::SignalVariant::PictureGone;
            args.file = Some(to.create_string(its_file));
        }
        phone_core::Signal::DocumentGone(its_name) => {
            args.variant = flat::SignalVariant::DocumentGone;
            args.name = Some(to.create_string(its_name));
        }
        phone_core::Signal::Call(its_report) => {
            args.variant = flat::SignalVariant::Call;
            args.report = Some(call_report(to, its_report));
        }
    }
    flat::Signal::create(to, &args)
}

pub(crate) fn alerts_are<'a>(
    to: &mut To<'a>,
    from: &phone_core::AlertsAre,
) -> WIPOffset<flat::AlertsAre<'a>> {
    let mut args = flat::AlertsAreArgs::default();
    match from {
        phone_core::AlertsAre::Address(its_address) => {
            args.variant = flat::AlertsAreVariant::Address;
            args.address = Some(to.create_string((&its_address.0)));
        }
        phone_core::AlertsAre::NotAllowed => {
            args.variant = flat::AlertsAreVariant::NotAllowed;
        }
        phone_core::AlertsAre::NotAvailable => {
            args.variant = flat::AlertsAreVariant::NotAvailable;
        }
    }
    flat::AlertsAre::create(to, &args)
}

pub(crate) fn call_report<'a>(
    to: &mut To<'a>,
    from: &phone_core::CallReport,
) -> WIPOffset<flat::CallReport<'a>> {
    let mut args = flat::CallReportArgs::default();
    match from {
        phone_core::CallReport::Shown(its_on) => {
            args.variant = flat::CallReportVariant::Shown;
            args.on = *its_on;
        }
        phone_core::CallReport::Ready(its_call) => {
            args.variant = flat::CallReportVariant::Ready;
            args.call = Some(call_number(to, its_call));
        }
        phone_core::CallReport::NotReady(its_call, its_hindrance) => {
            args.variant = flat::CallReportVariant::NotReady;
            args.call = Some(call_number(to, its_call));
            args.hindrance = in_call_hindrance(its_hindrance);
        }
        phone_core::CallReport::Offer(its_call, its_sdp) => {
            args.variant = flat::CallReportVariant::Offer;
            args.call = Some(call_number(to, its_call));
            args.sdp = match its_sdp {
                Some(it) => Some(to.create_string((&it.0))),
                None => None,
            };
        }
        phone_core::CallReport::Active(its_call) => {
            args.variant = flat::CallReportVariant::Active;
            args.call = Some(call_number(to, its_call));
        }
        phone_core::CallReport::OnHold(its_call) => {
            args.variant = flat::CallReportVariant::OnHold;
            args.call = Some(call_number(to, its_call));
        }
        phone_core::CallReport::Lost(its_call) => {
            args.variant = flat::CallReportVariant::Lost;
            args.call = Some(call_number(to, its_call));
        }
        phone_core::CallReport::SoundFailed(its_call) => {
            args.variant = flat::CallReportVariant::SoundFailed;
            args.call = Some(call_number(to, its_call));
        }
        phone_core::CallReport::Provider(its_call, its_message) => {
            args.variant = flat::CallReportVariant::Provider;
            args.call = Some(call_number(to, its_call));
            args.message = Some(to.create_vector(&(&its_message.0)[..]));
        }
        phone_core::CallReport::Closed(its_close) => {
            args.variant = flat::CallReportVariant::Closed;
            args.close = *(&its_close.0);
        }
        phone_core::CallReport::Told(its_say) => {
            args.variant = flat::CallReportVariant::Told;
            args.say = *(&its_say.0);
        }
        phone_core::CallReport::Heard(its_call, its_side) => {
            args.variant = flat::CallReportVariant::Heard;
            args.call = Some(call_number(to, its_call));
            args.side = in_call_side(its_side);
        }
        phone_core::CallReport::CameraOn(its_camera) => {
            args.variant = flat::CallReportVariant::CameraOn;
            args.camera = *(&its_camera.0);
        }
        phone_core::CallReport::CameraOff(its_camera, its_why) => {
            args.variant = flat::CallReportVariant::CameraOff;
            args.camera = *(&its_camera.0);
            args.why = in_call_camera_trouble(its_why);
        }
        phone_core::CallReport::Mute(its_call, its_on) => {
            args.variant = flat::CallReportVariant::Mute;
            args.call = Some(call_number(to, its_call));
            args.on = *its_on;
        }
        phone_core::CallReport::HangUp(its_call) => {
            args.variant = flat::CallReportVariant::HangUp;
            args.call = Some(call_number(to, its_call));
        }
    }
    flat::CallReport::create(to, &args)
}

pub(crate) fn in_call_hindrance(from: &phone_call::Hindrance) -> flat::InCallHindrance {
    match from {
        phone_call::Hindrance::Microphone => flat::InCallHindrance::Microphone,
        phone_call::Hindrance::System => flat::InCallHindrance::System,
    }
}

pub(crate) fn arrived<'a>(to: &mut To<'a>, from: &crate::Arrived) -> WIPOffset<flat::Arrived<'a>> {
    let crate::Arrived {
        what: its_what,
        on_screen: its_on_screen,
        language: its_language,
    } = from;
    let args = flat::ArrivedArgs {
        what: Some(came(to, its_what)),
        on_screen: if its_on_screen.is_empty() {
            None
        } else {
            Some(vector(to, its_on_screen.iter(), |to, it| {
                to.create_string(it)
            }))
        },
        language: Some(to.create_string(its_language)),
    };
    flat::Arrived::create(to, &args)
}

pub(crate) fn came<'a>(to: &mut To<'a>, from: &crate::Came) -> WIPOffset<flat::Came<'a>> {
    let mut args = flat::CameArgs::default();
    match from {
        crate::Came::Message(its_fields) => {
            args.variant = flat::CameVariant::Message;
            args.fields = if its_fields.is_empty() {
                None
            } else {
                Some(vector(to, its_fields.iter(), |to, it| {
                    pair_of_text_and_text(to, (&it.0), (&it.1))
                }))
            };
        }
        crate::Came::Dropped => {
            args.variant = flat::CameVariant::Dropped;
        }
    }
    flat::Came::create(to, &args)
}

fn pair_of_text_and_in_changes_form_answer<'a>(
    to: &mut To<'a>,
    first: &str,
    second: &phone_changes::FormAnswer,
) -> WIPOffset<flat::PairOfTextAndInChangesFormAnswer<'a>> {
    let args = flat::PairOfTextAndInChangesFormAnswerArgs {
        first: Some(to.create_string(first)),
        second: Some(in_changes_form_answer(to, second)),
    };
    flat::PairOfTextAndInChangesFormAnswer::create(to, &args)
}

fn pair_of_text_and_text<'a>(
    to: &mut To<'a>,
    first: &str,
    second: &str,
) -> WIPOffset<flat::PairOfTextAndText<'a>> {
    let args = flat::PairOfTextAndTextArgs {
        first: Some(to.create_string(first)),
        second: Some(to.create_string(second)),
    };
    flat::PairOfTextAndText::create(to, &args)
}
