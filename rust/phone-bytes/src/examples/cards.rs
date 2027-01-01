//! Recorded cards as the pages that a phone makes of them, with the real rules. The tests of the screens draw every card that a computer has ever
//! been recorded with, so a new kind of card can't come without a look.

use std::sync::Arc;

use phone_approval::phone_signed::{Pairing, Place, PublicKey, Session};
use phone_approval::{
    Action, Age, Approval, Came, Draws, Event, Millis, Names, Now, Opening, Reading, SecondKey,
    Signer, Signing, SigningHere, TextEnd, VaultName,
};
use phone_core::{Batch, Content, Given, Next, View};
use phone_wire::Json;
use serde_json::{Value, json};

use super::Example;
use crate::phone::Down;

/// A public key for a phone that may sign. Any point of the curve P-256 will do, because nothing is signed here: it's the curve's base point.
const KEY: [u8; 65] = [
    0x04, 0x6B, 0x17, 0xD1, 0xF2, 0xE1, 0x2C, 0x42, 0x47, 0xF8, 0xBC, 0xE6, 0xE5, 0x63, 0xA4, 0x40,
    0xF2, 0x77, 0x03, 0x7D, 0x81, 0x2D, 0xEB, 0x33, 0xA0, 0xF4, 0xA1, 0x39, 0x45, 0xD8, 0x98, 0xC2,
    0x96, 0x4F, 0xE3, 0x42, 0xE2, 0xFE, 0x1A, 0x7F, 0x9B, 0x8E, 0xE7, 0xEB, 0x4A, 0x7C, 0x0F, 0x9E,
    0x16, 0x2B, 0xCE, 0x33, 0x57, 0x6B, 0x31, 0x5E, 0xCE, 0xCB, 0xB6, 0x40, 0x68, 0x37, 0xBF, 0x51,
    0xF5,
];

/// How a recorded card is opened.
#[derive(Debug)]
pub struct Recorded<'a> {
    /// The card, as JSON.
    pub card: &'a [u8],
    /// The vault of the computer that it comes from.
    pub vault: &'a str,
    /// The time of day at which it's read, by the phone's clock and the computer's.
    pub real: Millis,
    /// The same moment on the steady clock.
    pub steady: Millis,
    /// What the client draws and the selections to replay. Never submits an answer.
    pub picks: &'a [u8],
    /// The phone's language tag, or empty for English.
    pub language: &'a str,
}

/// The page of this card once it was read, on a phone that may sign. `None` if it's no JSON or has no id.
///
/// If the card has a text to read, it's opened. The card says how many bytes the text has, and `text` makes one of that length.
pub fn open(recorded: &Recorded<'_>, text: impl Fn(usize) -> String) -> Option<Example> {
    type Selections = (
        Vec<(String, String, bool)>,
        Option<String>,
        bool,
        Option<String>,
        bool,
    );
    let (picks, length, folder_choice, folder, key_waiting): Selections =
        serde_json::from_slice(recorded.picks).ok()?;
    let card: Value = serde_json::from_slice(recorded.card).ok()?;
    let id = card["elicitationId"].as_str()?.to_owned();
    // The last thing that happens is at the moment that the caller has named.
    let mut now = Now {
        steady: recorded.steady - 1_000,
        real: recorded.real - 1_000,
    };
    let age = Age {
        asked: now.steady,
        clock_ahead: None,
    };
    let mut approval = Approval::with_draws(
        now,
        Draws {
            folder_choice,
            ..Draws::default()
        },
    );
    let names = Names {
        computer: "studio".to_owned(),
        computers: Place {
            this_vault: Some(recorded.vault.to_owned()),
            ..Place::default()
        },
        vaults: vec![VaultName {
            id: recorded.vault.to_owned(),
            name: "studio".to_owned(),
        }],
    };
    let computer = "computer-studio".to_owned();
    let opened = phone_core::ApprovalKey {
        computer: computer.as_str().into(),
        id: id.as_str().into(),
    };
    let raw = serde_json::value::to_raw_value(&card).ok()?;
    let opening = Opening {
        computer: computer.clone(),
        id,
        card: Some(Came {
            computer: computer.clone(),
            card: Json::from(raw),
            age,
        }),
        names,
        own_device: None,
    };
    let first = approval.handle(Event::Open(opening), now);
    let reading = first.iter().find_map(|action| match action {
        Action::Read(number, _) => Some(*number),
        _ => None,
    })?;
    let body = json!({ "result": card }).to_string().into_bytes();
    // A text can be opened as soon as the card is there, and again when it was read.
    let read = approval.handle(Event::Read(reading, Reading::Answered(body, age)), now);
    let mut actions: Vec<Action> = first.into_iter().chain(read).collect();
    if let Some(about) = approval.signs_for() {
        let pairing = Pairing::new(&"1".repeat(32))?;
        let session = Session::new(&"01".repeat(32), pairing.clone(), "pairing:1")?;
        let signer = Signer {
            key: PublicKey::new(&KEY)?,
            pairing: Some(pairing),
            session: Some(session),
        };
        let signing = Signing {
            about,
            here: SigningHere::Ready(Box::new(signer)),
            clock: Some(now.real - now.steady),
            second: SecondKey::Not,
        };
        actions.extend(approval.handle(Event::Signing(signing), now));
    }
    let opens = actions.iter().rev().find_map(|action| match action {
        Action::OpenText(number, _) => Some(*number),
        _ => None,
    });
    let mut shown = None;
    if let Some(number) = opens {
        let marker = &card["transientPreview"];
        let size = usize::try_from(marker["bytes"].as_u64()?).ok()?;
        let text =
            json!({"label": marker["label"], "text": text(size), "challenge": "a-challenge"});
        let end = TextEnd::Answered(json!({ "result": text }).to_string().into_bytes());
        let given = approval.handle(Event::TextCame(number, end), now);
        shown = given.into_iter().find_map(|action| match action {
            Action::ShowText(text) => Some(Arc::from(text)),
            _ => None,
        });
    }
    now.steady += 1_000;
    now.real += 1_000;
    approval.handle(Event::Tick, now);
    for (section, thing, on) in picks {
        let version = approval.page()?.version;
        approval.handle(
            Event::Pick {
                version,
                section,
                thing,
                on,
            },
            now,
        );
    }
    if let Some(length) = length {
        let version = approval.page()?.version;
        approval.handle(Event::Length { version, length }, now);
        now.steady += 1_000;
        now.real += 1_000;
        approval.handle(Event::Tick, now);
    }
    if let Some(option) = folder {
        let version = approval.page()?.version;
        approval.handle(Event::ChooseFolder { version, option }, now);
    }
    if key_waiting {
        approval.handle(
            Event::Standing {
                computer,
                standing: approval_standing::Standing::Waits,
            },
            now,
        );
    }
    let page = approval.page()?;
    let language = phone_causes::app_language(recorded.language);
    // Keep the original service text in the English pictures. Translated pictures also need the structured words filed beside that text.
    let reading = if language == phone_causes::Language::English {
        phone_approval::PageReading::without_served(page.clone())
    } else {
        approval.reading()?
    };
    let words = approval_words::page(
        &reading,
        &approval_words::App {
            language,
            check: approval_words::CheckBy::Icon,
            device: approval_words::Device::AndroidPhone,
            computer: &|_| None,
            fonso: &|id| (id == "example-agent").then(|| "Mara".to_owned()),
            project: &|id| (id == "example-project").then(|| "Harbour".to_owned()),
            workspace: &|_| None,
            provider: &|_| None,
            saved: &|_| None,
        },
    );
    let content = Content::Approval {
        number: 1,
        opened,
        page: page.into(),
        words: Box::new(words),
        vault_hold: None,
        face: phone_core::Face::default(),
        text: shown,
        computer_refuses_phone: false,
    };
    let batch = Batch {
        view: View::Approval,
        revision: 1,
        content,
    };
    let next = Next {
        given: Given::Batch(batch),
        loop_ran: 1,
    };
    let down = Down::new(next, 0);
    Some(Example {
        bytes: crate::down(&down),
        text: String::new(),
        record: String::new(),
    })
}
