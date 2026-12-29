//! The parts of a notification, with names and text cleaned before they reach Android's wording.

use phone_merge::FonsoId;
use serde_json::Value;

use crate::clean::{self, LINE, NAME, cut, line, lines, words};
use crate::inside::{Kind, sender_fonso, whole};
use crate::markdown::without_marks;
use crate::open::Text;
use crate::{AlertText, ApprovalKind, Asker, Fixed, Group};

/// The most characters of the line that says who asks, counted as the computer counts them.
const SUBJECT: usize = 200;
/// The most characters of a Fonso's message.
const EXCERPT: usize = 200;

/// The text and the group for something that can't be opened. All that is known is what stands outside.
pub(crate) fn from_outside(kind: Option<&str>) -> (Fixed, Group) {
    match kind {
        Some("delivery") => (Fixed::Decision, Group::Asks),
        Some("thread_update") => (Fixed::Update, Group::Asks),
        Some("confirmation_waiting") => (Fixed::Confirmation, Group::Approvals),
        Some("room_mention") => (Fixed::Mention, Group::Notices),
        Some("notice_summary") => (Fixed::Notices, Group::Notices),
        _ => (Fixed::Notice, Group::Notices),
    }
}

/// The text without anything private and the group for something that was opened.
pub(crate) fn from_inside(kind: Kind) -> (Fixed, Group) {
    match kind {
        Kind::Question => (Fixed::Decision, Group::Asks),
        Kind::Clarification => (Fixed::Update, Group::Asks),
        Kind::Approval => (Fixed::Decision, Group::Approvals),
        Kind::Confirmation => (Fixed::Confirmation, Group::Approvals),
        Kind::RoomMention => (Fixed::Mention, Group::Notices),
        Kind::NoticeSummary => (Fixed::Notices, Group::Notices),
        Kind::Notice | Kind::ReviewReply | Kind::Message | Kind::Withdrawal | Kind::Unknown => {
            (Fixed::Notice, Group::Notices)
        }
    }
}

/// What a notification says when the phone shows everything.
pub(crate) struct Words {
    pub title: AlertText,
    pub text: AlertText,
    pub fonso: Option<FonsoId>,
}

/// Makes the words from a sealed text. Where a part of it is missing, the fixed words stand in.
pub(crate) fn words_for(
    kind: Kind,
    text: &Text,
    language: phone_causes::Language,
    on: Option<(&str, &str)>,
) -> Words {
    let written = |text: Option<String>| text.map(AlertText::written);
    let title = match kind {
        Kind::Notice | Kind::Message => written(sender_name(text)),
        Kind::RoomMention => room_title(text).map(Into::into),
        Kind::NoticeSummary | Kind::Confirmation | Kind::Unknown | Kind::Withdrawal => None,
        Kind::Approval if card_kind(text) == Some("sandbox_escape") => {
            written(asker(text).as_deref().and_then(|name| line(name, NAME)))
        }
        _ => written(name(text)),
    };
    let said = match kind {
        Kind::Question => question(text),
        Kind::Clarification => clarification(text).map(Into::into),
        Kind::Approval => approval(text).map(Into::into),
        Kind::ReviewReply => review_reply(text).map(Into::into),
        Kind::RoomMention => written(member(text, "excerpt").and_then(|it| line(it, LINE))),
        // Without its sender, nobody could tell whose words these are.
        Kind::Notice => title.as_ref().and_then(|_| notice(text, language, on)),
        Kind::NoticeSummary => summary(text).map(Into::into),
        Kind::Message => written(message(text)),
        Kind::Unknown => Some(Fixed::Something.into()),
        Kind::Confirmation | Kind::Withdrawal => None,
    };
    let is_whole = said.is_some() || kind != Kind::Notice;
    let said = said.unwrap_or_else(|| from_inside(kind).0.into());
    let fonso = match kind {
        Kind::Notice | Kind::Message => sender_fonso(text),
        Kind::Confirmation | Kind::NoticeSummary | Kind::Unknown | Kind::Withdrawal => None,
        _ => member(text, "agentId"),
    };
    Words {
        title: title
            .filter(|_| is_whole)
            .unwrap_or_else(|| Fixed::App.into()),
        text: said,
        // A longer one is no id of a Fonso. Cut, it could be the id of another one.
        fonso: fonso
            .filter(|id| (1..=64).contains(&id.len()))
            .map(FonsoId::from),
    }
}

fn member<'a>(text: &'a Text, name: &str) -> Option<&'a str> {
    text.get(name)?.as_str()
}

fn name(text: &Text) -> Option<String> {
    line(member(text, "agentName")?, NAME)
}

fn sender_name(text: &Text) -> Option<String> {
    line(text.get("sender")?.get("name")?.as_str()?, NAME)
}

fn room_title(text: &Text) -> Option<Fixed> {
    let room = line(member(text, "roomTitle")?, NAME)?;
    Some(Fixed::InRoom {
        name: name(text)?,
        room,
    })
}

fn is_form(text: &Text) -> bool {
    member(text, "answerKind") == Some("form")
}

fn question(text: &Text) -> Option<AlertText> {
    if !is_form(text) {
        return line(member(text, "question")?, LINE).map(AlertText::written);
    }
    let title = line(member(text, "title")?, LINE)?;
    let count = whole(text.get("questionCount")?)?;
    let is_later = text.get("round").and_then(whole).is_some_and(|it| it > 1);
    Some(
        Fixed::AForm {
            title,
            questions: count,
            is_later,
        }
        .into(),
    )
}

fn clarification(text: &Text) -> Option<Fixed> {
    let question = line(member(text, "question")?, usize::MAX)?;
    let excerpt = line(member(text, "excerpt")?, LINE)?;
    let question = if cut(&question, LINE) == question {
        question
    } else {
        format!("{}…", cut(&question, LINE - 1))
    };
    Some(Fixed::OnQuestion { question, excerpt })
}

fn card_kind(text: &Text) -> Option<&str> {
    member(text, "cardKind")
}

/// What kind of thing is asked, and for some kinds who asks.
///
/// A locked phone shows this to everybody. So for three kinds the second line is left out, whatever it says: a settings
/// change, a command that wants out of its sandbox and a repository are named only on the page of the approval.
fn approval(text: &Text) -> Option<Fixed> {
    let kind = match card_kind(text)? {
        "manifest_binding" => return Some(Fixed::Repository { name: asker(text) }),
        "config_plan" => return Some(Fixed::Settings),
        "sandbox_escape" => {
            let is_worker = text.get("viaWorker") == Some(&Value::Bool(true));
            let asker = if is_worker {
                Asker::Worker { of: asker(text) }
            } else {
                Asker::Fonso { name: asker(text) }
            };
            return Some(Fixed::EscapeBy { asker });
        }
        "secret_use" => ApprovalKind::Secret,
        "flow_install" => ApprovalKind::Automation,
        "rich_ui" => ApprovalKind::View,
        "consent" => ApprovalKind::OnThisPhone,
        _ => ApprovalKind::Other,
    };
    Some(Fixed::Approve {
        kind,
        subject: subject(text),
    })
}

/// The Fonso's name where it stands in the middle of a sentence. Next to a command that wants out of its sandbox, it may
/// have nothing in it that can't be seen.
fn asker(text: &Text) -> Option<String> {
    let name = member(text, "agentName")?;
    if card_kind(text) == Some("sandbox_escape") {
        let visible: String = name.chars().filter(|c| !clean::is_format(*c)).collect();
        line(&words(&visible), NAME)
    } else {
        line(&words(name), NAME)
    }
}

fn subject(text: &Text) -> Option<String> {
    let spaced: String = member(text, "subject")?
        .chars()
        .map(|c| {
            if c.is_control() || clean::is_line_break(c) {
                ' '
            } else {
                c
            }
        })
        .collect();
    let subject = line(&spaced, usize::MAX)?;
    if subject.chars().count() <= SUBJECT {
        return Some(subject);
    }
    let kept: String = subject.chars().take(SUBJECT - 1).collect();
    Some(format!("{kept}…"))
}

fn review_reply(text: &Text) -> Option<Fixed> {
    let file = line(member(text, "fileName")?, LINE)?;
    Some(Fixed::Replied {
        file,
        notes: whole(text.get("repliedNotes")?)?,
    })
}

/// The computer has cut both already, so that they fit into an alert.
fn notice(
    text: &Text,
    language: phone_causes::Language,
    on: Option<(&str, &str)>,
) -> Option<AlertText> {
    use phone_causes::filed;

    let title = line(member(text, "title")?, usize::MAX)?;
    let body = member(text, "body").and_then(lines);
    if let Some(phrases) = text.get("words") {
        let sender = text.get("sender");
        let get = |key| {
            sender
                .and_then(|sender| sender.get(key))
                .and_then(Value::as_str)
        };
        let service = phone_wire::services::PREFRONTAL;
        let filed_by = filed::notice_module(get("kind").unwrap_or_default(), get("id"), service);
        let (id, name) = on.unwrap_or_default();
        let filed = serde_json::json!({"title": &title, "body": &body, "words": phrases});
        if let Some(read) = filed::notice(&filed, filed_by, name, id, language) {
            return Some(AlertText::Read {
                text: read,
                written_title: title,
                written_body: body,
            });
        }
    }
    Some(AlertText::written(match body {
        Some(body) => format!("{title}\n{body}"),
        None => title,
    }))
}

fn summary(text: &Text) -> Option<Fixed> {
    let count = whole(text.get("count")?)?;
    let names = text.get("senderNames").and_then(Value::as_array);
    let mut names: Vec<String> = (names.into_iter().flatten())
        .filter_map(|name| line(name.as_str()?, NAME))
        .take(3)
        .collect();
    // The list of names may have been cut, so with three of them there may be more.
    let has_more = names.len() == 3;
    names.truncate(2);
    Some(Fixed::NoticesFrom {
        count,
        names,
        has_more,
    })
}

fn message(text: &Text) -> Option<String> {
    let excerpt = line(member(text, "excerpt")?, usize::MAX)?;
    line(&without_marks(&excerpt), EXCERPT)
}
