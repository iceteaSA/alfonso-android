//! Makes the pre-existing English recording comparisons independent of Android's resource loader.

use card_words::filed;
use phone_alerts::{AlertText, ApprovalKind, Asker, Fixed};

pub fn public_english(text: &AlertText) -> &'static str {
    match text {
        AlertText::Fixed(Fixed::Security) => "A security action is waiting for review",
        AlertText::Fixed(Fixed::ComputerAdded) => "A computer was added to your account",
        AlertText::Fixed(Fixed::Decision) => "A decision needs you",
        AlertText::Fixed(Fixed::Update) => "An ask has an update",
        AlertText::Fixed(Fixed::Mention) => "You were mentioned in a room",
        AlertText::Fixed(Fixed::Notice) => "You have a new notice",
        AlertText::Fixed(Fixed::Notices) => "You have new notices",
        AlertText::Fixed(Fixed::Confirmation) => "A confirmation is waiting",
        _ => panic!("a lock screen only gets the public kind of alert"),
    }
}

pub fn english(text: &AlertText) -> String {
    let AlertText::Fixed(fixed) = text else {
        return match text {
            AlertText::Written { text } => text.clone(),
            AlertText::Read {
                text,
                written_title,
                written_body,
            } => {
                let title = text
                    .title
                    .as_ref()
                    .map(filed::plain)
                    .unwrap_or_else(|| written_title.clone());
                let body = text
                    .body
                    .as_ref()
                    .map(filed::plain)
                    .or_else(|| written_body.clone());
                body.map_or_else(|| title.clone(), |body| format!("{title}\n{body}"))
            }
            AlertText::Fixed(_) => unreachable!(),
        };
    };
    match fixed {
        Fixed::App => "Alfonso".into(),
        Fixed::Security => "A security action is waiting for review".into(),
        Fixed::ComputerAdded => "A computer was added to your account".into(),
        Fixed::Decision => "A decision needs you".into(),
        Fixed::Update => "An ask has an update".into(),
        Fixed::Mention => "You were mentioned in a room".into(),
        Fixed::Notice => "You have a new notice".into(),
        Fixed::Notices => "You have new notices".into(),
        Fixed::Confirmation => "A confirmation is waiting".into(),
        Fixed::Something => "Something new in Alfonso".into(),
        Fixed::InRoom { name, room } => format!("{name} in {room}"),
        Fixed::AForm {
            title,
            questions,
            is_later,
        } => {
            let new = if *is_later { "new " } else { "" };
            let plural = if *questions == 1 { "" } else { "s" };
            format!("{title} · {questions} {new}question{plural}")
        }
        Fixed::OnQuestion { question, excerpt } => format!("On “{question}”: {excerpt}"),
        Fixed::Repository { name: Some(name) } => format!("Approve a repository for {name}"),
        Fixed::Repository { name: None } => "Approve a repository".into(),
        Fixed::Settings => "Approve a settings change".into(),
        Fixed::EscapeBy { asker } => {
            let who = match asker {
                Asker::Worker { of: Some(name) } => format!("A worker of {name}"),
                Asker::Worker { of: None } => "A worker".into(),
                Asker::Fonso { name } => name.as_deref().unwrap_or("A Fonso").to_owned(),
            };
            format!("{who} asks to run a command outside its sandbox")
        }
        Fixed::Approve { kind, subject } => {
            let first = match kind {
                ApprovalKind::Secret => "Approve secret use",
                ApprovalKind::Automation => "Approve an automation install",
                ApprovalKind::View => "Approve a view",
                ApprovalKind::OnThisPhone => "Approve on this phone",
                ApprovalKind::Other => "Approval needed",
            };
            subject
                .as_ref()
                .map_or_else(|| first.into(), |subject| format!("{first}\n{subject}"))
        }
        Fixed::Replied { file, notes: 1 } => format!("Replied to your note on {file}"),
        Fixed::Replied { file, notes } => format!("Replied to {notes} notes on {file}"),
        Fixed::NoticesFrom {
            count,
            names,
            has_more,
        } => {
            let from = match (names.as_slice(), has_more) {
                ([], _) => String::new(),
                ([one], _) => format!(" from {one}"),
                ([one, two, ..], false) => format!(" from {one} and {two}"),
                ([one, two, ..], true) => format!(" from {one}, {two} and others"),
            };
            let plural = if *count == 1 { "" } else { "s" };
            format!("{count} notice{plural}{from}.")
        }
        Fixed::UnsentTo { name } => format!(
            "Your message to {} couldn't be sent",
            name.as_deref().unwrap_or("Alfonso")
        ),
    }
}
